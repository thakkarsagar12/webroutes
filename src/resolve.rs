use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde_json::{Value, json};

use crate::ast::{call_name, ident, member_name, prop, str_value, unwrap};
use crate::react;
use crate::route::{Kind, Route};
use crate::source::{SourceFile, resolve_module};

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
    files: HashMap<PathBuf, SourceFile>,
    pub routes: Vec<Route>,
}

impl Resolver {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            files: HashMap::new(),
            routes: Vec::new(),
        }
    }

    fn file(&mut self, path: &Path) -> Result<&SourceFile> {
        if !self.files.contains_key(path) {
            let loaded = SourceFile::load(path)?;
            self.files.insert(path.to_path_buf(), loaded);
        }
        Ok(&self.files[path])
    }

    /// Walk the route array `expr` found in `file`.
    pub fn walk_root(&mut self, expr: &Value, file: &Path) -> Result<()> {
        let scope = Scope {
            prefix: String::new(),
            guards: Vec::new(),
            lazy: false,
        };
        self.walk(expr, file, &scope)
    }

    fn walk(&mut self, expr: &Value, file: &Path, scope: &Scope) -> Result<()> {
        for found in self.routes_of(expr, file)? {
            let mut inner = scope.clone();
            inner.guards.extend(found.extra_guards.iter().cloned());
            self.visit(&found.node, &found.file, &inner)?;
        }
        Ok(())
    }

    /// Expand an expression into the route objects it stands for.
    fn routes_of(&mut self, expr: &Value, file: &Path) -> Result<Vec<Found>> {
        let expr = unwrap(expr);
        match expr["type"].as_str().unwrap_or("") {
            "ArrayExpression" => self.routes_of_array(expr, file),
            "Identifier" => self.routes_of_name(ident(expr).unwrap_or(""), file),
            "CallExpression" if member_name(&expr["callee"]) == Some("map") => {
                let mut found = self.routes_of(&expr["callee"]["object"], file)?;
                let added = guards_in(&map_body(expr));
                found
                    .iter_mut()
                    .for_each(|f| f.extra_guards.extend(added.iter().cloned()));
                Ok(found)
            }
            "CallExpression" if call_name(expr) == Some("createRoutesFromElements") => {
                self.routes_of(&expr["arguments"][0], file)
            }
            "ConditionalExpression" => {
                let mut found = self.routes_of(&expr["consequent"], file)?;
                found.extend(self.routes_of(&expr["alternate"], file)?);
                Ok(found)
            }
            "JSXElement" | "JSXFragment" => Ok(found_in(react::route_objects(expr), file)),
            _ => Ok(Vec::new()),
        }
    }

    fn routes_of_array(&mut self, expr: &Value, file: &Path) -> Result<Vec<Found>> {
        let mut out = Vec::new();
        for el in expr["elements"].as_array().cloned().unwrap_or_default() {
            let el = unwrap(&el);
            match el["type"].as_str().unwrap_or("") {
                "ObjectExpression" => out.extend(found_in(vec![el.clone()], file)),
                "SpreadElement" => out.extend(self.routes_of(&el["argument"], file)?),
                _ => out.extend(self.routes_of(el, file)?),
            }
        }
        Ok(out)
    }

    /// Follow a name to its declaration, in this file or through an import.
    fn routes_of_name(&mut self, name: &str, file: &Path) -> Result<Vec<Found>> {
        let src = self.file(file)?;
        if let Some(init) = src.decls.get(name).cloned() {
            return self.routes_of(&init, file);
        }
        match self.import_target(name, file)? {
            Some((target, exported)) => self.routes_of_export(&target, &exported),
            None => Ok(Vec::new()),
        }
    }

    /// File and exported name behind an imported name.
    fn import_target(&mut self, name: &str, file: &Path) -> Result<Option<(PathBuf, String)>> {
        let Some((spec, exported)) = self.file(file)?.imports.get(name).cloned() else {
            return Ok(None);
        };
        Ok(resolve_module(dir_of(file), &spec).map(|target| (target, exported)))
    }

    /// Text of an expression that is constant in the source: a string, a constant's
    /// name, or a member of a constant object. `None` when it is only known at run time.
    fn static_str(&mut self, expr: &Value, file: &Path) -> Result<Option<String>> {
        let Some((value, _)) = self.value_of(expr, file, MAX_HOPS)? else {
            return Ok(None);
        };
        let template = (value["type"] == "TemplateLiteral" && value["quasis"][1].is_null())
            .then(|| value["quasis"][0]["value"]["cooked"].as_str())
            .flatten();
        Ok(str_value(&value).or(template).map(str::to_string))
    }

    /// Follow names and `a.b` members to the expression they stand for.
    fn value_of(
        &mut self,
        expr: &Value,
        file: &Path,
        hops: u8,
    ) -> Result<Option<(Value, PathBuf)>> {
        let expr = unwrap(expr);
        if hops == 0 {
            return Ok(None);
        }
        if let Some(name) = ident(expr) {
            if let Some(init) = self.file(file)?.decls.get(name).cloned() {
                return self.value_of(&init, file, hops - 1);
            }
            let Some((target, exported)) = self.import_target(name, file)? else {
                return Ok(None);
            };
            let there = json!({"type": "Identifier", "name": exported});
            return self.value_of(&there, &target, hops - 1);
        }
        if expr["type"] != "MemberExpression" {
            return Ok(Some((expr.clone(), file.to_path_buf())));
        }
        let Some((object, home)) = self.value_of(&expr["object"], file, hops - 1)? else {
            return Ok(None);
        };
        match member_name(expr).and_then(|key| prop(&object, key)) {
            Some(value) => self.value_of(value, &home, hops - 1),
            None => Ok(None),
        }
    }

    /// Routes exported as `name` from `file`, or its `RouterModule.forChild(...)` table.
    fn routes_of_export(&mut self, file: &Path, name: &str) -> Result<Vec<Found>> {
        let src = self.file(file)?;
        if src.decls.contains_key(name) || src.imports.contains_key(name) {
            return self.routes_of_name(name, file);
        }
        for (_, arg) in crate::ast::find_calls(&src.ast, &["forChild"]) {
            let found = self.routes_of(&arg, file)?;
            if !found.is_empty() {
                return Ok(found);
            }
        }
        Ok(Vec::new())
    }

    fn visit(&mut self, node: &Value, file: &Path, scope: &Scope) -> Result<()> {
        // `?` marks a path only known at run time, so it is never mistaken for the parent's.
        let path = match prop(node, "path") {
            Some(p) => self.static_str(p, file)?.unwrap_or("?".into()),
            None if prop(node, "matcher").is_some() => "?".to_string(),
            None => String::new(),
        };
        if path == "**" {
            return Ok(());
        }
        let mut inner = scope.clone();
        inner.prefix = join(&scope.prefix, &path);
        inner.guards.extend(guards_in(node));
        let source = self.source_of(node, file)?;
        if let Some((kind, target)) = self.page_of(node, file, inner.lazy)? {
            self.routes.push(row_for(kind, target, &inner, source));
        }
        if let Some(children) = prop(node, "children") {
            self.walk(children, file, &inner)?;
        }
        if let Some(loader) = prop(node, "loadChildren") {
            self.walk_lazy(loader, file, &inner)?;
        }
        Ok(())
    }

    fn walk_lazy(&mut self, loader: &Value, file: &Path, scope: &Scope) -> Result<()> {
        let Some(import) = lazy_import(loader) else {
            return Ok(());
        };
        let Some(target) = resolve_module(dir_of(file), &import.spec) else {
            return Ok(());
        };
        let mut inner = scope.clone();
        inner.lazy = true;
        for found in
            self.routes_of_export(&target, import.member.as_deref().unwrap_or("default"))?
        {
            let mut s = inner.clone();
            s.guards.extend(found.extra_guards.iter().cloned());
            self.visit(&found.node, &found.file, &s)?;
        }
        Ok(())
    }

    fn source_of(&mut self, node: &Value, file: &Path) -> Result<String> {
        let line = self.file(file)?.line_of(node);
        // A file reached through an alias can sit outside the project: `../../libs/x.ts`.
        let rel = self.root.ancestors().enumerate().find_map(|(up, dir)| {
            let rest = file.strip_prefix(dir).ok()?;
            Some("../".repeat(up) + &crate::route::slash_path(rest))
        });
        let shown = rel.unwrap_or_else(|| crate::route::slash_path(file));
        Ok(format!("{shown}:{line}"))
    }

    /// Kind and target of the page a route object opens; `None` when it only groups children.
    fn page_of(&mut self, node: &Value, file: &Path, lazy: bool) -> Result<Option<(Kind, String)>> {
        let redirect = prop(node, "redirectTo").or_else(|| prop(node, "redirect"));
        if let Some(to) = redirect.or_else(|| react::redirect_target(node)) {
            let to = self.static_str(to, file)?.unwrap_or("?".into());
            return Ok(Some((Kind::Redirect, to)));
        }
        if let Some(loader) = prop(node, "loadComponent").or_else(|| prop(node, "lazy")) {
            return Ok(Some((Kind::Lazy, lazy_label(loader))));
        }
        let component = prop(node, "component").or_else(|| prop(node, "Component"));
        let name = if let Some(c) = component.map(unwrap) {
            if c["type"] == "ArrowFunctionExpression" || lazy_import(c).is_some() {
                return Ok(Some((Kind::Lazy, lazy_label(c))));
            }
            ident(c)
        } else if let Some(element) = prop(node, "element") {
            react::element_name(react::page_element(element))
        } else {
            return Ok(None);
        };
        let declared = name.and_then(|n| self.file(file).ok()?.decls.get(n));
        let lazy = lazy || declared.and_then(lazy_import).is_some();
        let kind = if lazy { Kind::Lazy } else { Kind::Eager };
        Ok(Some((kind, name.unwrap_or("?").to_string())))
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
fn map_body(call: &Value) -> Value {
    let arrow = &call["arguments"][0];
    unwrap(&arrow["body"]).clone()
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
