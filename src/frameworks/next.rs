//! Next.js: `app/` router (page and route files) and `pages/` router.
use std::path::Path;

use super::files::{
    dirs_below, ext, files_under, first_dir, first_file, row, sorted, stem, url_of,
};
use crate::ast::{prop, str_value, unwrap};
use crate::route::{Kind, Route};
use crate::source::SourceFile;

const PAGE_EXT: [&str; 6] = ["tsx", "jsx", "ts", "js", "mdx", "md"];

pub fn scan(root: &Path, warnings: &mut Vec<String>) -> Vec<Route> {
    let matchers = middleware_matchers(root, warnings);
    let mut rows = Vec::new();
    if let Some(app) = first_dir(root, &["app", "src/app"]) {
        rows.extend(
            files_under(root, app)
                .iter()
                .filter_map(|rel| app_route(rel, app)),
        );
    }
    if let Some(pages) = first_dir(root, &["pages", "src/pages"]) {
        rows.extend(
            files_under(root, pages)
                .iter()
                .filter_map(|rel| pages_route(rel, pages)),
        );
    }
    for r in &mut rows {
        if matchers
            .as_ref()
            .is_some_and(|m| m.iter().any(|p| matches(p, &r.path)))
        {
            r.guards.push("middleware".into());
        }
    }
    sorted(rows)
}

fn app_route(rel: &Path, base: &str) -> Option<Route> {
    let kind = match (stem(rel), ext(rel)) {
        ("page", e) if PAGE_EXT.contains(&e) => Kind::Page,
        ("route", "ts" | "js") => Kind::Api,
        _ => return None,
    };
    let dirs = dirs_below(rel, base);
    if dirs
        .iter()
        .any(|d| d.starts_with('_') || d.starts_with("(."))
    {
        return None; // private folders and intercepted routes
    }
    // @slot folders (parallel routes) are not part of the URL in Next.js.
    let url_dirs = dirs.into_iter().filter(|d| !d.starts_with('@'));
    Some(row(url_of(url_dirs), kind, rel, Vec::new()))
}

fn pages_route(rel: &Path, base: &str) -> Option<Route> {
    let name = stem(rel);
    if name.starts_with('_') || !PAGE_EXT.contains(&ext(rel)) {
        return None; // _app, _document, _error
    }
    let mut segs = dirs_below(rel, base);
    let kind = if segs.first() == Some(&"api") {
        Kind::Api
    } else {
        Kind::Page
    };
    if name != "index" {
        segs.push(name);
    }
    Some(row(url_of(segs), kind, rel, Vec::new()))
}

/// `None` = no middleware. `Some([])` never happens: no matcher means every path.
fn middleware_matchers(root: &Path, warnings: &mut Vec<String>) -> Option<Vec<String>> {
    let names = [
        "middleware.ts",
        "middleware.js",
        "src/middleware.ts",
        "src/middleware.js",
    ];
    let file = first_file(root, &names)?;
    let src = match SourceFile::load(&root.join(file)) {
        Ok(src) => src,
        Err(e) => {
            warnings.push(format!("{file}: skipped, guards are missing: {e:#}"));
            return None;
        }
    };
    let matcher = src
        .decls
        .get("config")
        .and_then(|c| prop(unwrap(c), "matcher"))
        .cloned();
    let list: Vec<String> = match matcher {
        Some(m) if m["type"] == "ArrayExpression" => m["elements"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|e| str_value(e).map(String::from))
            .collect(),
        Some(m) => str_value(&m).map(String::from).into_iter().collect(),
        None => vec!["/".into()],
    };
    Some(list)
}

/// Does a middleware matcher such as `/shop/:path*` cover `path`?
// ponytail: compares the literal prefix before the first parameter; regex matchers count as their prefix.
fn matches(pattern: &str, path: &str) -> bool {
    let cut = pattern.find([':', '(', '*']).unwrap_or(pattern.len());
    let prefix = pattern[..cut].trim_end_matches('/');
    if cut == pattern.len() {
        return prefix.is_empty() || path == prefix;
    }
    prefix.is_empty() || path == prefix || path.starts_with(&format!("{prefix}/"))
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn matcher_prefixes() {
        assert!(matches("/shop/:path*", "/shop"));
        assert!(matches("/shop/:path*", "/shop/:id"));
        assert!(!matches("/shop/:path*", "/shopping"));
        assert!(matches("/about", "/about"));
        assert!(!matches("/about", "/about/team"));
        assert!(matches("/", "/anything"));
        assert!(matches("/((?!api|_next).*)", "/dashboard"));
    }
}
