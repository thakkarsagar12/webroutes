//! List every route of a web app from its source code: Angular, Vue Router,
//! React Router, Next.js, Nuxt, SvelteKit and Astro.
mod ast;
mod frameworks;
pub mod mcp;
mod react;
mod resolve;
mod route;
mod source;
mod tsconfig;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde_json::Value;

pub use route::{Kind, Route};

const ROOT_CALLS: [&str; 5] = [
    "provideRouter",
    "forRoot",
    "createRouter",
    "createBrowserRouter",
    "createHashRouter",
];
const SKIP_DIRS: [&str; 5] = ["node_modules", "dist", ".angular", ".git", "e2e"];

/// Scan the project at `root`. File-based frameworks are found through
/// `package.json`; otherwise root route tables in code are followed.
/// Use [`scan_with_warnings`] to know what could not be followed.
pub fn scan_project(root: &Path) -> Result<Vec<Route>> {
    Ok(scan_with_warnings(root)?.0)
}

/// Like [`scan_project`], plus one message for each place where routes may be missing:
/// a file that cannot be read, or code that cannot be followed.
pub fn scan_with_warnings(root: &Path) -> Result<(Vec<Route>, Vec<String>)> {
    if !root.is_dir() {
        anyhow::bail!("not a folder: {}", root.display());
    }
    let mut warnings = Vec::new();
    if let Some(rows) = frameworks::scan_file_based(root, &mut warnings) {
        return Ok((rows, warnings));
    }
    // Absolute, so that `..` in imports and tsconfig aliases can leave the project folder.
    let root = source::normalize(&std::path::absolute(root)?);
    let mut resolver = resolve::Resolver::new(&root);
    let mut files = source_files(&root);
    files.retain(|f| may_hold_routes(f));
    // TypeScript first, so that compiled JavaScript copies are known when they are read.
    files.sort_by_key(|f| is_javascript(f));
    let mut tables: Vec<(PathBuf, Vec<Route>)> = Vec::new();
    for file in files {
        for table in tables_in(&mut resolver, &file) {
            let mut typescript = tables.iter().filter(|(f, _)| !is_javascript(f));
            match typescript.find(|(_, t)| is_javascript(&file) && same_routes(t, &table)) {
                Some((_, original)) => {
                    let message = format!("compiled copy of {}, not listed", original[0].source);
                    resolver.warn(&file, &Value::Null, &message);
                }
                None => tables.push((file.clone(), table)),
            }
        }
    }
    tables.sort_by(|a, b| a.0.cmp(&b.0));
    // Two routers can share one table; a repeated row says nothing new.
    let mut seen = HashSet::new();
    let mut routes: Vec<Route> = tables.into_iter().flat_map(|(_, t)| t).collect();
    routes.retain(|r| seen.insert(r.clone()));
    Ok((routes, resolver.warnings))
}

/// A cheap text check before parsing. A file that cannot be read passes, so that it gets a warning.
fn may_hold_routes(file: &Path) -> bool {
    std::fs::read(file).map_or(true, |bytes| {
        let text = String::from_utf8_lossy(&bytes);
        let markers = ["<Routes", "useRoutes"];
        markers.iter().chain(&ROOT_CALLS).any(|m| text.contains(m))
    })
}

/// The rows of every root route table in `file`, one list per table that has rows.
fn tables_in(resolver: &mut resolve::Resolver, file: &Path) -> Vec<Vec<Route>> {
    let src = resolver.file(file);
    let mut tables = Vec::new();
    for call in ast::find_calls(&src.ast, &ROOT_CALLS) {
        tables.push(resolver.walk_call(call, file));
    }
    for element in react::routes_elements(&src.ast) {
        tables.push(resolver.walk_root(element, file));
    }
    for call in ast::find_calls(&src.ast, &["useRoutes"]) {
        resolver.warn(file, call, "routes in `useRoutes(...)` are not listed");
    }
    tables.retain(|t| !t.is_empty());
    tables
}

/// Same rows, written in different files.
fn same_routes(a: &[Route], b: &[Route]) -> bool {
    let row = |r: &Route| (r.path.clone(), r.kind, r.target.clone(), r.guards.clone());
    a.iter().map(row).eq(b.iter().map(row))
}

fn is_javascript(file: &Path) -> bool {
    file.extension().is_some_and(|e| e == "js" || e == "jsx")
}

/// Every non-test source file under `root`, sorted for stable output.
fn source_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                // A `build` folder with an index.html is compiled output, not source.
                let built = name == "build" && path.join("index.html").is_file();
                if !built && !SKIP_DIRS.contains(&name.as_str()) {
                    stack.push(path);
                }
            } else if is_source(&name) {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn is_source(name: &str) -> bool {
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    let not_app = [".spec", ".test", ".stories", ".d"];
    source::EXTENSIONS.contains(&ext) && !not_app.iter().any(|s| stem.ends_with(s))
}
