use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde_json::{Value, json};

use crate::ast::{call_name, find_calls, has_key, ident, member_name, prop, str_value, unwrap};
use crate::react;
use crate::route::{Kind, Route};
use crate::source::{SourceFile, resolve_module};
use crate::tsconfig::Cache;

/// Angular guard keys, plus Vue Router's `beforeEnter`.
const GUARD_KEYS: [&str; 5] = [
    "canActivate",
    "canMatch",
    "canActivateChild",
    "canLoad",
    "beforeEnter",
];

/// Names followed for one constant before giving up (stops circular imports).
const MAX_HOPS: u8 = 32;

const NOT_FOLLOWED: &str = "this code is not followed, routes may be missing";

/// A route object plus the file it was written in.
struct Found {
    node: Value,
    file: PathBuf,
    extra_guards: Vec<String>,
}

/// Where a route sits in the tree while walking.
#[derive(Clone)]
struct Scope {
    prefix: String,
    guards: Vec<String>,
    lazy: bool,
}

pub struct Resolver {
    root: PathBuf,
    files: HashMap<PathBuf, Rc<SourceFile>>,
    aliases: Cache,
    /// Names and route objects being followed now; meeting one again means a circle.
    active: Vec<(PathBuf, String)>,
    routes: Vec<Route>,
    /// Places where routes may be missing, as `file:line: reason`.
    pub warnings: Vec<String>,
}

impl Resolver {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            files: HashMap::new(),
            aliases: Cache::new(),
            active: Vec::new(),
            routes: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// The parsed file. One that cannot be read counts as empty and gives a warning.
    pub fn file(&mut self, path: &Path) -> Rc<SourceFile> {
        if let Some(known) = self.files.get(path) {
            return known.clone();
        }
        let (loaded, error) = match SourceFile::load(path) {
            Ok(loaded) => (Rc::new(loaded), None),
            Err(e) => (Rc::default(), Some(e)),
        };
        self.files.insert(path.to_path_buf(), loaded.clone());
        if let Some(e) = error {
            self.warn(path, &Value::Null, &format!("file skipped, {e:#}"));
        }
        loaded
    }

    /// Note that routes may be missing at `node` in `file`.
    pub fn warn(&mut self, file: &Path, node: &Value, message: &str) {
        let warning = format!("{}: {message}", self.source_of(node, file));
        if !self.warnings.contains(&warning) {
            self.warnings.push(warning);
        }
    }

    /// Rows of the table passed to a root call such as `provideRouter(table)`.
    pub fn walk_call(&mut self, call: &Value, file: &Path) -> Vec<Route> {
        let arg = &call["arguments"][0];
        // Vue: createRouter({ routes: [...] }); Angular passes the array itself.
        let table = match call_name(call) {
            Some("createRouter") => prop(arg, "routes").unwrap_or(arg),
            _ => arg,
        };
        let warned = self.warnings.len();
        let rows = self.walk_root(table, file);
        if rows.is_empty() && !is_router_call(call) {
            self.warnings.truncate(warned);
        }
        rows
    }

    /// Rows of the route table `expr` found in `file`.
    pub fn walk_root(&mut self, expr: &Value, file: &Path) -> Vec<Route> {
        let scope = Scope {
            prefix: String::new(),
            guards: Vec::new(),
            lazy: false,
        };
        self.walk(expr, file, &scope);
        std::mem::take(&mut self.routes)
    }

    fn walk(&mut self, expr: &Value, file: &Path, scope: &Scope) {
        let found = self.routes_of(expr, file);
        self.visit_all(found, scope);
    }

    fn visit_all(&mut self, found: Vec<Found>, scope: &Scope) {
        for found in found {
            let mut inner = scope.clone();
            inner.guards.extend(found.extra_guards);
            let key = (found.file, format!("offset {}", found.node["start"]));
            if self.enter(&key, &found.node) {
                self.visit(&found.node, &key.0, &inner);
                self.active.pop();
            }
        }
    }

    /// Start following `key`; `false`, with a warning, when that is already going on.
    fn enter(&mut self, key: &(PathBuf, String), node: &Value) -> bool {
        if self.active.contains(key) {
            self.warn(&key.0, node, "circular routes are not followed");
            return false;
        }
        self.active.push(key.clone());
        true
    }

    /// Expand an expression into the route objects it stands for.
    fn routes_of(&mut self, expr: &Value, file: &Path) -> Vec<Found> {
        let expr = unwrap(expr);
        match expr["type"].as_str().unwrap_or("") {
            "ArrayExpression" => self.routes_of_array(expr, file),
            "Identifier" => self.routes_of_name(expr, file),
            "CallExpression" if member_name(&expr["callee"]) == Some("map") => {
                self.routes_of_map(expr, file)
            }
            "CallExpression" if call_name(expr) == Some("createRoutesFromElements") => {
                self.routes_of(&expr["arguments"][0], file)
            }
            "ConditionalExpression" => {
                let mut found = self.routes_of(&expr["consequent"], file);
                found.extend(self.routes_of(&expr["alternate"], file));
                found
            }
            "JSXElement" | "JSXFragment" => {
                let (routes, unknown): (Vec<_>, Vec<_>) = react::route_objects(expr)
                    .into_iter()
                    .partition(|n| n["type"] == "ObjectExpression");
                for node in unknown {
                    self.warn(file, &node, NOT_FOLLOWED);
                }
                found_in(routes, file)
            }
            _ => {
                self.warn(file, expr, NOT_FOLLOWED);
                Vec::new()
            }
        }
    }

    fn routes_of_array(&mut self, expr: &Value, file: &Path) -> Vec<Found> {
        let mut out = Vec::new();
        for el in expr["elements"].as_array().into_iter().flatten() {
            let el = unwrap(el);
            match el["type"].as_str().unwrap_or("") {
                "ObjectExpression" => out.extend(found_in(vec![el.clone()], file)),
                "SpreadElement" => out.extend(self.routes_of(&el["argument"], file)),
                _ => out.extend(self.routes_of(el, file)),
            }
        }
        out
    }

    /// `routes.map((r) => ({ ...r, canActivate: [guard] }))`. A mapping that can change
    /// the paths adds a spread to each route, which makes its path `?`.
    fn routes_of_map(&mut self, call: &Value, file: &Path) -> Vec<Found> {
        let mut found = self.routes_of(&call["callee"]["object"], file);
        let body = map_body(call);
        let added = guards_in(body);
        let keeps_path = body["properties"].as_array().is_some_and(|list| {
            let spreads = list.iter().filter(|p| p["type"] == "SpreadElement").count();
            spreads == 1 && !list.iter().any(|p| has_key(p, "path"))
        });
        for f in &mut found {
            f.extra_guards.extend(added.iter().cloned());
            if let (false, Some(list)) = (keeps_path, f.node["properties"].as_array_mut()) {
                list.push(json!({"type": "SpreadElement"}));
            }
        }
        found
    }

    /// Follow a name to its declaration, in this file or through an import.
    fn routes_of_name(&mut self, node: &Value, file: &Path) -> Vec<Found> {
        let name = ident(node).unwrap_or("");
        let key = (file.to_path_buf(), name.to_string());
        if !self.enter(&key, node) {
            return Vec::new();
        }
        let src = self.file(file);
        let found = if let Some(init) = src.decls.get(name) {
            self.routes_of(init, file)
        } else if let Some((target, exported)) = self.import_target(name, file) {
            self.routes_of_export(&target, &exported)
        } else {
            self.warn(file, node, &format!("cannot follow `{name}`"));
            Vec::new()
        };
        self.active.pop();
        found
    }

    /// File and exported name behind an imported name.
    fn import_target(&mut self, name: &str, file: &Path) -> Option<(PathBuf, String)> {
        let src = self.file(file);
        let (spec, exported) = src.imports.get(name)?;
        let target = resolve_module(dir_of(file), spec, &mut self.aliases)?;
        Some((target, exported.clone()))
    }

    /// Text of an expression that is constant in the source: a string, a constant's
    /// name, or a member of a constant object. `None` when it is only known at run time.
    fn static_str(&mut self, expr: &Value, file: &Path) -> Option<String> {
        self.member_str(expr, &[], file, MAX_HOPS)
    }

    /// Text at `expr.a.b`, where `keys` is `["b", "a"]`. The keys are carried along, so that
    /// a large constant object is read in place and never copied.
    fn member_str(&mut self, expr: &Value, keys: &[&str], file: &Path, hops: u8) -> Option<String> {
        let expr = unwrap(expr);
        let hops = hops.checked_sub(1)?;
        if let Some(name) = ident(expr) {
            let src = self.file(file);
            if let Some(init) = src.decls.get(name) {
                return self.member_str(init, keys, file, hops);
            }
            let (target, exported) = self.import_target(name, file)?;
            let there = json!({"type": "Identifier", "name": exported});
            return self.member_str(&there, keys, &target, hops);
        }
        if expr["type"] == "MemberExpression" {
            let keys = [keys, &[member_name(expr)?]].concat();
            return self.member_str(&expr["object"], &keys, file, hops);
        }
        if let Some((key, rest)) = keys.split_last() {
            return self.member_str(prop(expr, key)?, rest, file, hops);
        }
        let template = (expr["type"] == "TemplateLiteral" && expr["quasis"][1].is_null())
            .then(|| expr["quasis"][0]["value"]["cooked"].as_str())
            .flatten();
        str_value(expr).or(template).map(str::to_string)
    }

    /// Routes exported as `name` from `file`, or its `RouterModule.forChild(...)` table.
    fn routes_of_export(&mut self, file: &Path, name: &str) -> Vec<Found> {
        let src = self.file(file);
        // `export default AdminModule` stands for the name it exports.
        let node = match src.decls.get(name) {
            Some(value) if name == "default" && ident(value).is_some() => value.clone(),
            _ => json!({"type": "Identifier", "name": name}),
        };
        let name = ident(&node).unwrap_or(name);
        if src.decls.contains_key(name) || src.imports.contains_key(name) {
            return self.routes_of_name(&node, file);
        }
        let calls = find_calls(&src.ast, &["forChild"]);
        for call in &calls {
            let warned = self.warnings.len();
            let found = self.routes_of(&call["arguments"][0], file);
            if !found.is_empty() {
                return found;
            }
            if !is_router_call(call) {
                self.warnings.truncate(warned);
            }
        }
        if !calls.iter().any(|call| is_router_call(call)) {
            let message =
                format!("no routes found for `{name}` (`export ... from` is not followed)");
            self.warn(file, &node, &message);
        }
        Vec::new()
    }

    fn visit(&mut self, node: &Value, file: &Path, scope: &Scope) {
        let path = self.path_of(node, file);
        if path == "**" {
            return;
        }
        let mut inner = scope.clone();
        inner.prefix = join(&scope.prefix, &path);
        inner.guards.extend(guards_in(node));
        let source = self.source_of(node, file);
        if let Some((kind, target)) = self.page_of(node, file, inner.lazy) {
            self.routes.push(row_for(kind, target, &inner, source));
        }
        if let Some(children) = prop(node, "children") {
            self.walk(children, file, &inner);
        }
        if let Some(loader) = prop(node, "loadChildren") {
            self.walk_lazy(loader, file, inner);
        }
    }

    /// The path written on a route object. `?` marks one only known at run time, so it is
    /// never mistaken for the parent's path.
    fn path_of(&mut self, node: &Value, file: &Path) -> String {
        let list = node["properties"].as_array().map_or(&[][..], Vec::as_slice);
        let is_spread = |p: &&Value| p["type"] == "SpreadElement";
        if list.iter().any(|p| is_spread(&p)) {
            let message =
                "a spread in a route is not read: its path, page or guards may be missing";
            self.warn(file, node, message);
        }
        // The last one wins: a spread after `path` can replace it.
        let last = list.iter().rfind(|p| is_spread(p) || has_key(p, "path"));
        match last {
            Some(p) => self.static_str(&p["value"], file).unwrap_or("?".into()),
            None if prop(node, "matcher").is_some() => "?".to_string(),
            None => String::new(),
        }
    }

    fn walk_lazy(&mut self, loader: &Value, file: &Path, mut scope: Scope) {
        let Some(import) = lazy_import(loader) else {
            return self.warn(file, loader, NOT_FOLLOWED);
        };
        let Some(target) = resolve_module(dir_of(file), &import.spec, &mut self.aliases) else {
            return self.warn(file, loader, &format!("cannot find `{}`", import.spec));
        };
        scope.lazy = true;
        let name = import.member.as_deref().unwrap_or("default");
        let found = self.routes_of_export(&target, name);
        self.visit_all(found, &scope);
    }

    fn source_of(&mut self, node: &Value, file: &Path) -> String {
        let line = self.file(file).line_of(node);
        // A file reached through an alias can sit outside the project: `../../libs/x.ts`.
        let rel = self.root.ancestors().enumerate().find_map(|(up, dir)| {
            let rest = file.strip_prefix(dir).ok()?;
            Some("../".repeat(up) + &crate::route::slash_path(rest))
        });
        let shown = rel.unwrap_or_else(|| crate::route::slash_path(file));
        format!("{shown}:{line}")
    }

    /// Kind and target of the page a route object opens; `None` when it only groups children.
    fn page_of(&mut self, node: &Value, file: &Path, lazy: bool) -> Option<(Kind, String)> {
        let redirect = prop(node, "redirectTo").or_else(|| prop(node, "redirect"));
        if let Some(to) = redirect.or_else(|| react::redirect_target(node)) {
            let to = self.static_str(to, file).unwrap_or("?".into());
            return Some((Kind::Redirect, to));
        }
        if let Some(loader) = prop(node, "loadComponent").or_else(|| prop(node, "lazy")) {
            return Some((Kind::Lazy, lazy_label(loader)));
        }
        let component = prop(node, "component").or_else(|| prop(node, "Component"));
        let name = if let Some(c) = component.map(unwrap) {
            if c["type"] == "ArrowFunctionExpression" || lazy_import(c).is_some() {
                return Some((Kind::Lazy, lazy_label(c)));
            }
            ident(c)
        } else {
            react::element_name(react::page_element(prop(node, "element")?))
        };
        let src = self.file(file);
        let declared = name.and_then(|n| src.decls.get(n));
        let lazy = lazy || declared.and_then(lazy_import).is_some();
        let kind = if lazy { Kind::Lazy } else { Kind::Eager };
        Some((kind, name.unwrap_or("?").to_string()))
    }
}

fn row_for(kind: Kind, target: String, scope: &Scope, source: String) -> Route {
    let path = if scope.prefix.is_empty() {
        "/".to_string()
    } else {
        scope.prefix.clone()
    };
    let mut guards = scope.guards.clone();
    dedupe(&mut guards);
    Route {
        path,
        kind,
        target,
        guards,
        source,
    }
}

fn found_in(nodes: Vec<Value>, file: &Path) -> Vec<Found> {
    let found = |node| Found {
        node,
        file: file.to_path_buf(),
        extra_guards: Vec::new(),
    };
    nodes.into_iter().map(found).collect()
}

fn dir_of(file: &Path) -> &Path {
    file.parent().unwrap_or(Path::new("."))
}

fn join(prefix: &str, path: &str) -> String {
    if let Some(abs) = path.strip_prefix('/') {
        return if abs.is_empty() {
            String::new()
        } else {
            format!("/{}", abs.trim_end_matches('/'))
        };
    }
    if path.is_empty() {
        return prefix.to_string();
    }
    // React Router: a child's path takes the place of its parent's trailing `*`.
    let prefix = prefix.strip_suffix("/*").unwrap_or(prefix);
    format!("{prefix}/{path}")
}

/// Guard names on one route object.
fn guards_in(node: &Value) -> Vec<String> {
    GUARD_KEYS
        .iter()
        .filter_map(|k| prop(node, k))
        .flat_map(guard_names)
        .collect()
}

/// Names in a guard value: `[a, b]`, a single `a` (Vue), `x || [a]` or `c ? [a] : [b]`.
/// `route.canActivate` refers to guards already on the route, so it adds nothing.
fn guard_names(expr: &Value) -> Vec<String> {
    let expr = unwrap(expr);
    match expr["type"].as_str().unwrap_or("") {
        "ArrayExpression" => expr["elements"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(guard_names)
            .collect(),
        "LogicalExpression" => [&expr["left"], &expr["right"]]
            .into_iter()
            .flat_map(guard_names)
            .collect(),
        "ConditionalExpression" => [&expr["consequent"], &expr["alternate"]]
            .into_iter()
            .flat_map(guard_names)
            .collect(),
        "MemberExpression" => Vec::new(),
        _ => vec![
            ident(expr)
                .or_else(|| call_name(expr))
                .unwrap_or("<expr>")
                .to_string(),
        ],
    }
}

/// The object returned by the arrow in `routes.map((r) => ({ ... }))`.
fn map_body(call: &Value) -> &Value {
    let arrow = &call["arguments"][0];
    unwrap(&arrow["body"])
}

/// Other libraries have a `forRoot` and `forChild` too, for example `StoreModule.forRoot(...)`.
/// When such a call holds no routes, nothing is missing.
fn is_router_call(call: &Value) -> bool {
    let shared_name = matches!(call_name(call), Some("forRoot" | "forChild"));
    let object = ident(&call["callee"]["object"]).unwrap_or("");
    !shared_name || object.ends_with("RouterModule")
}

/// The module behind a lazy page, and the export taken from it (`None` = default).
struct LazyImport {
    spec: String,
    member: Option<String>,
}

/// `() => import('./x')`, optionally with `.then((m) => m.Name)`, also inside
/// `lazy(...)`, `defineAsyncComponent(...)` or its `{ loader }` form.
fn lazy_import(loader: &Value) -> Option<LazyImport> {
    let loader = unwrap(loader);
    if matches!(call_name(loader), Some("lazy" | "defineAsyncComponent")) {
        let arg = unwrap(&loader["arguments"][0]);
        return lazy_import(prop(arg, "loader").unwrap_or(arg));
    }
    let body = unwrap(&loader["body"]);
    let then = member_name(&body["callee"]) == Some("then");
    let import = if then {
        unwrap(&body["callee"]["object"])
    } else {
        body
    };
    if import["type"] != "ImportExpression" {
        return None;
    }
    let member = then.then(|| member_name(unwrap(&body["arguments"][0]["body"])));
    Some(LazyImport {
        spec: str_value(&import["source"])?.to_string(),
        member: member.flatten().map(str::to_string),
    })
}

/// Name shown for a lazy page: the export, else the file name.
fn lazy_label(loader: &Value) -> String {
    let Some(import) = lazy_import(loader) else {
        return "?".to_string();
    };
    let stem = Path::new(&import.spec).file_stem().and_then(|s| s.to_str());
    let label = import.member.as_deref().or(stem);
    label.unwrap_or("default").to_string()
}

/// Drop repeated guard names, keeping the first (outermost) one.
fn dedupe(names: &mut Vec<String>) {
    let mut seen = std::collections::HashSet::new();
    names.retain(|n| seen.insert(n.clone()));
}
