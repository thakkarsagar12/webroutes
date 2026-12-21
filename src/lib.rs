//! List every route of a web app from its source code: Angular, Vue Router,
//! Next.js, Nuxt, SvelteKit and Astro.
mod ast;
mod frameworks;
pub mod mcp;
mod resolve;
mod route;
mod source;

use std::path::{Path, PathBuf};

use anyhow::Result;

pub use route::{Kind, Route};

const ROOT_CALLS: [&str; 3] = ["provideRouter", "forRoot", "createRouter"];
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
    let mut resolver = resolve::Resolver::new(root);
    for file in ts_files(root) {
        let text = std::fs::read_to_string(&file)?;
        if !ROOT_CALLS.iter().any(|c| text.contains(c)) {
            continue;
        }
        let src = source::SourceFile::load(&file)?;
        if let Some((name, arg)) = ast::find_call(&src.ast, &ROOT_CALLS) {
            // Vue: createRouter({ routes: [...] }); Angular passes the array itself.
            let table = if name == "createRouter" {
                ast::prop(&arg, "routes").cloned().unwrap_or_default()
            } else {
                arg
            };
            resolver.walk_root(&table, &file)?;
        }
    }
    Ok(resolver.routes)
}

/// Every non-test `.ts` file under `root`, sorted for stable output.
fn ts_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() && !SKIP_DIRS.contains(&name.as_str()) {
                stack.push(path);
            } else if name.ends_with(".ts")
                && !name.ends_with(".spec.ts")
                && !name.ends_with(".d.ts")
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}
