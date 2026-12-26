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

use std::path::{Path, PathBuf};

use anyhow::Result;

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
pub fn scan_project(root: &Path) -> Result<Vec<Route>> {
    if !root.is_dir() {
        anyhow::bail!("not a folder: {}", root.display());
    }
    if let Some(rows) = frameworks::scan_file_based(root)? {
        return Ok(rows);
    }
    // Absolute, so that `..` in imports and tsconfig aliases can leave the project folder.
    let root = source::normalize(&std::path::absolute(root)?);
    let mut resolver = resolve::Resolver::new(&root);
    for file in source_files(&root) {
        let text = std::fs::read_to_string(&file)?;
        if !text.contains("<Routes") && !ROOT_CALLS.iter().any(|c| text.contains(c)) {
            continue;
        }
        let src = source::SourceFile::load(&file)?;
        // Other libraries have a `forRoot` too, and a file can create the same table for
        // two router types, so the first call that holds routes is the one.
        for (name, arg) in ast::find_calls(&src.ast, &ROOT_CALLS) {
            // Vue: createRouter({ routes: [...] }); Angular passes the array itself.
            let table = if name == "createRouter" {
                ast::prop(&arg, "routes").cloned().unwrap_or_default()
            } else {
                arg
            };
            let before = resolver.routes.len();
            resolver.walk_root(&table, &file)?;
            if resolver.routes.len() > before {
                break;
            }
        }
        for table in react::routes_elements(&src.ast) {
            resolver.walk_root(table, &file)?;
        }
    }
    Ok(resolver.routes)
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
