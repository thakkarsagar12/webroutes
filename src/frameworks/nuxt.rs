//! Nuxt: `pages/` files, `server/api` and `server/routes` endpoints, global middleware.
use std::path::Path;

use super::files::{dirs_below, ext, files_under, first_dir, row, sorted, stem, url_of};
use crate::route::{Kind, Route};

const METHODS: [&str; 7] = ["get", "post", "put", "patch", "delete", "head", "options"];

pub fn scan(root: &Path) -> Vec<Route> {
    let guards = global_middleware(root);
    let mut rows = Vec::new();
    if let Some(pages) = first_dir(root, &["pages", "app/pages"]) {
        for rel in files_under(root, pages).iter().filter(|r| ext(r) == "vue") {
            let mut segs = dirs_below(rel, pages);
            if stem(rel) != "index" {
                segs.push(stem(rel));
            }
            rows.push(row(url_of(segs), Kind::Page, rel, guards.clone()));
        }
    }
    for (dir, prefix) in [("server/api", vec!["api"]), ("server/routes", vec![])] {
        for rel in files_under(root, dir)
            .iter()
            .filter(|r| matches!(ext(r), "ts" | "js"))
        {
            let mut segs = prefix.clone();
            segs.extend(dirs_below(rel, dir));
            let name = endpoint_name(stem(rel));
            if name != "index" {
                segs.push(name);
            }
            rows.push(row(url_of(segs), Kind::Api, rel, Vec::new()));
        }
    }
    sorted(rows)
}

/// `hello.get` -> `hello`.
fn endpoint_name(stem: &str) -> &str {
    match stem.rsplit_once('.') {
        Some((name, method)) if METHODS.contains(&method) => name,
        _ => stem,
    }
}

/// Names of `middleware/*.global.ts`; these run before every page.
fn global_middleware(root: &Path) -> Vec<String> {
    let Some(dir) = first_dir(root, &["middleware", "app/middleware"]) else {
        return Vec::new();
    };
    files_under(root, dir)
        .iter()
        .filter_map(|r| stem(r).strip_suffix(".global").map(String::from))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::endpoint_name;

    #[test]
    fn method_suffix_is_dropped() {
        assert_eq!(endpoint_name("hello.get"), "hello");
        assert_eq!(endpoint_name("users.post"), "users");
        assert_eq!(endpoint_name("feed.xml"), "feed.xml");
        assert_eq!(endpoint_name("index"), "index");
    }
}
