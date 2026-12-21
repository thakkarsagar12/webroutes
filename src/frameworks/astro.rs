//! Astro: `src/pages` pages and endpoints, optional `src/middleware`.
use std::path::Path;

use super::files::{dirs_below, ext, files_under, first_file, row, sorted, stem, url_of};
use crate::route::{Kind, Route};

pub fn scan(root: &Path) -> Vec<Route> {
    let names = [
        "src/middleware.ts",
        "src/middleware.js",
        "src/middleware/index.ts",
        "src/middleware/index.js",
    ];
    let guards: Vec<String> = first_file(root, &names)
        .map(|_| "middleware".to_string())
        .into_iter()
        .collect();
    let base = "src/pages";
    let rows = files_under(root, base)
        .iter()
        .filter_map(|rel| {
            let kind = match ext(rel) {
                "astro" | "md" | "mdx" | "html" => Kind::Page,
                "ts" | "js" => Kind::Api,
                _ => return None,
            };
            let mut segs = dirs_below(rel, base);
            if segs.iter().any(|s| s.starts_with('_')) || stem(rel).starts_with('_') {
                return None;
            }
            if stem(rel) != "index" {
                segs.push(stem(rel));
            }
            Some(row(url_of(segs), kind, rel, guards.clone()))
        })
        .collect();
    sorted(rows)
}
