use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde_json::Value;

use crate::ast::{call_name, ident, member_name, prop, str_value, unwrap};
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
            _ => Ok(Vec::new()),
        }
    }

    fn routes_of_array(&mut self, expr: &Value, file: &Path) -> Result<Vec<Found>> {
        let mut out = Vec::new();
        for el in expr["elements"].as_array().cloned().unwrap_or_default() {
            let el = unwrap(&el);
            match el["type"].as_str().unwrap_or("") {
                "ObjectExpression" => out.push(Found {
                    node: el.clone(),
                    file: file.to_path_buf(),
                    extra_guards: Vec::new(),
                }),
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
        let Some((target, exported)) = src.imports.get(name).cloned() else {
            return Ok(Vec::new());
        };
        self.routes_of_export(&target, &exported)
    }

    /// Routes exported as `name` from `file`, or its `RouterModule.forChild(...)` table.
    fn routes_of_export(&mut self, file: &Path, name: &str) -> Result<Vec<Found>> {
        let src = self.file(file)?;
        if src.decls.contains_key(name) || src.imports.contains_key(name) {
            return self.routes_of_name(name, file);
        }
        let child = crate::ast::find_call_arg(&src.ast, &["forChild"]);
        match child {
            Some(arg) => self.routes_of(&arg, file),
            None => Ok(Vec::new()),
        }
    }

    fn visit(&mut self, node: &Value, file: &Path, scope: &Scope) -> Result<()> {
        let path = prop(node, "path").and_then(str_value).unwrap_or("");
        if path == "**" {
            return Ok(());
        }
        let mut inner = scope.clone();
        inner.prefix = join(&scope.prefix, path);
        inner.guards.extend(guards_in(node));
        let source = self.source_of(node, file)?;
        if let Some(row) = row_for(node, &inner, source) {
            self.routes.push(row);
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
        let Some((spec, member)) = lazy_target(loader) else {
            return Ok(());
        };
        let dir = file.parent().unwrap_or(Path::new("."));
        let Some(target) = resolve_module(dir, &spec) else {
            return Ok(());
        };
        let mut inner = scope.clone();
        inner.lazy = true;
        for found in self.routes_of_export(&target, &member)? {
            let mut s = inner.clone();
            s.guards.extend(found.extra_guards.iter().cloned());
            self.visit(&found.node, &found.file, &s)?;
        }
        Ok(())
    }

    fn source_of(&mut self, node: &Value, file: &Path) -> Result<String> {
        let line = self.file(file)?.line_of(node);
        let rel = file.strip_prefix(&self.root).unwrap_or(file);
        Ok(format!("{}:{line}", crate::route::slash_path(rel)))
    }
}

fn row_for(node: &Value, scope: &Scope, source: String) -> Option<Route> {
    let redirect = prop(node, "redirectTo").or_else(|| prop(node, "redirect"));
    let (kind, target) = if let Some(to) = redirect {
        (Kind::Redirect, str_value(to).unwrap_or("?").to_string())
    } else if let Some(c) =
        prop(node, "component").filter(|c| unwrap(c)["type"] == "ArrowFunctionExpression")
    {
        (Kind::Lazy, lazy_target(c).map_or("?".into(), |(_, m)| m))
    } else if let Some(c) = prop(node, "component") {
        let kind = if scope.lazy { Kind::Lazy } else { Kind::Eager };
        (kind, ident(unwrap(c)).unwrap_or("?").to_string())
    } else {
        let loader = prop(node, "loadComponent")?;
        (
            Kind::Lazy,
            lazy_target(loader).map_or("?".into(), |(_, m)| m),
        )
    };
    let path = if scope.prefix.is_empty() {
        "/".to_string()
    } else {
        scope.prefix.clone()
    };
    let mut guards = scope.guards.clone();
    dedupe(&mut guards);
    Some(Route {
        path,
        kind,
        target,
        guards,
        source,
    })
}

fn join(prefix: &str, path: &str) -> String {
    if let Some(abs) = path.strip_prefix('/') {
        return if abs.is_empty() {
            String::new()
        } else {
            format!("/{}", abs.trim_end_matches('/'))
        };
    }
    match (prefix.is_empty(), path.is_empty()) {
        (_, true) => prefix.to_string(),
        (true, false) => format!("/{path}"),
        (false, false) => format!("{prefix}/{path}"),
    }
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

/// `() => import('./x').then((m) => m.Name)` -> ("./x", "Name").
fn lazy_target(loader: &Value) -> Option<(String, String)> {
    let body = unwrap(&unwrap(loader)["body"]);
    let callee = &body["callee"];
    let import = unwrap(&callee["object"]);
    if member_name(callee) != Some("then") || import["type"] != "ImportExpression" {
        let spec = str_value(&body["source"])?.to_string();
        let name = std::path::Path::new(&spec)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("default")
            .to_string();
        return Some((spec, name));
    }
    let spec = str_value(&import["source"])?.to_string();
    let then_body = unwrap(&body["arguments"][0]["body"]);
    let member = member_name(then_body).unwrap_or("default").to_string();
    Some((spec, member))
}

/// Drop repeated guard names, keeping the first (outermost) one.
fn dedupe(names: &mut Vec<String>) {
    let mut seen = std::collections::HashSet::new();
    names.retain(|n| seen.insert(n.clone()));
}
