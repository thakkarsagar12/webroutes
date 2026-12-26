//! Framework detection from `package.json`, and the file-based scanners.
mod astro;
mod files;
mod next;
mod nuxt;
mod sveltekit;

use std::path::Path;

use crate::route::Route;

/// Routes from every file-based framework listed in `package.json`.
/// `None` when the project uses none of them.
pub fn scan_file_based(root: &Path, warnings: &mut Vec<String>) -> Option<Vec<Route>> {
    let deps = dependencies(root);
    let has = |name: &str| deps.iter().any(|d| d == name);
    let mut rows = Vec::new();
    let mut found = false;
    if has("next") {
        rows.extend(next::scan(root, warnings));
        found = true;
    }
    if has("nuxt") {
        rows.extend(nuxt::scan(root));
        found = true;
    }
    if has("@sveltejs/kit") {
        rows.extend(sveltekit::scan(root));
        found = true;
    }
    if has("astro") {
        rows.extend(astro::scan(root));
        found = true;
    }
    found.then_some(rows)
}

fn dependencies(root: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(root.join("package.json")) else {
        return Vec::new();
    };
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    ["dependencies", "devDependencies"]
        .iter()
        .filter_map(|k| json[k].as_object())
        .flat_map(|m| m.keys().cloned())
        .collect()
}
