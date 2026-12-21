//! SvelteKit: `src/routes` with `+page.svelte` and `+server.ts` files.
use std::path::Path;

use super::files::{dirs_below, files_under, first_file, row, sorted, url_of};
use crate::route::{Kind, Route};

pub fn scan(root: &Path) -> Vec<Route> {
    let hooks = first_file(root, &["src/hooks.server.ts", "src/hooks.server.js"]);
    let guards: Vec<String> = hooks
        .map(|_| "hooks.server".to_string())
        .into_iter()
        .collect();
    let base = "src/routes";
    let rows = files_under(root, base)
        .iter()
        .filter_map(|rel| {
            let kind = match rel.file_name()?.to_str()? {
                "+page.svelte" => Kind::Page,
                "+server.ts" | "+server.js" => Kind::Api,
                _ => return None,
            };
            Some(row(
                url_of(dirs_below(rel, base)),
                kind,
                rel,
                guards.clone(),
            ))
        })
        .collect();
    sorted(rows)
}
