//! Shared rules for frameworks that turn files and folders into URLs.
use std::path::{Path, PathBuf};

use crate::route::{Kind, Route};

/// Every file under `root/dir`, as paths relative to `root`, sorted.
pub fn files_under(root: &Path, dir: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.join(dir)];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(rel) = path.strip_prefix(root) {
                out.push(rel.to_path_buf());
            }
        }
    }
    out.sort();
    out
}

/// First of `dirs` that exists under `root`.
pub fn first_dir<'a>(root: &Path, dirs: &[&'a str]) -> Option<&'a str> {
    dirs.iter().copied().find(|d| root.join(d).is_dir())
}

/// First of `files` that exists under `root`.
pub fn first_file<'a>(root: &Path, files: &[&'a str]) -> Option<&'a str> {
    files.iter().copied().find(|f| root.join(f).is_file())
}

/// One folder or file-name segment in URL form. `None` drops it from the URL.
/// Parameters may sit inside text: `@[user]` -> `@:user`, `[a]-[b]` -> `:a-:b`.
pub fn segment(seg: &str) -> Option<String> {
    if seg.starts_with('(') && seg.ends_with(')') {
        return None; // route group
    }
    let mut out = String::new();
    let mut rest = seg;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after = &rest[open..];
        let double = after.starts_with("[[");
        let close = if double {
            after.find("]]").map(|i| i + 2)
        } else {
            after.find(']').map(|i| i + 1)
        };
        let Some(close) = close else { break };
        out.push_str(&param(&after[..close]));
        rest = &after[close..];
    }
    out.push_str(rest);
    Some(out)
}

/// `[id]` -> `:id`, `[[id]]` -> `:id?`, `[...x]` -> `*x`, `[slug=word]` -> `:slug`.
fn param(bracketed: &str) -> String {
    let (inner, optional) = match bracketed
        .strip_prefix("[[")
        .and_then(|s| s.strip_suffix("]]"))
    {
        Some(i) => (i, "?"),
        None => (bracketed.trim_start_matches('[').trim_end_matches(']'), ""),
    };
    let name = inner.split('=').next().unwrap_or(inner);
    match name.strip_prefix("...") {
        Some(rest) => format!("*{rest}{optional}"),
        None => format!(":{name}{optional}"),
    }
}

/// URL from a list of raw segments.
pub fn url_of<'a>(segs: impl IntoIterator<Item = &'a str>) -> String {
    let parts: Vec<String> = segs.into_iter().filter_map(segment).collect();
    format!("/{}", parts.join("/"))
}

/// Folder names of `rel` below `base`, without the file name.
pub fn dirs_below<'a>(rel: &'a Path, base: &str) -> Vec<&'a str> {
    let inner = rel.strip_prefix(base).unwrap_or(rel);
    let mut parts: Vec<&str> = inner.iter().filter_map(|p| p.to_str()).collect();
    parts.pop();
    parts
}

/// File name without its last extension.
pub fn stem(rel: &Path) -> &str {
    rel.file_stem().and_then(|s| s.to_str()).unwrap_or("")
}

pub fn ext(rel: &Path) -> &str {
    rel.extension().and_then(|s| s.to_str()).unwrap_or("")
}

pub fn row(url: String, kind: Kind, rel: &Path, guards: Vec<String>) -> Route {
    let file = rel.to_string_lossy().to_string();
    Route {
        path: url,
        kind,
        target: file.clone(),
        guards,
        source: format!("{file}:1"),
    }
}

/// Sort file-based rows by URL, then file.
pub fn sorted(mut rows: Vec<Route>) -> Vec<Route> {
    rows.sort_by(|a, b| (&a.path, &a.target).cmp(&(&b.path, &b.target)));
    rows
}

#[cfg(test)]
mod tests {
    use super::segment;

    #[test]
    fn segment_forms() {
        assert_eq!(segment("(group)"), None);
        assert_eq!(segment("(open").as_deref(), Some("(open"));
        assert_eq!(segment("close)").as_deref(), Some("close)"));
        assert_eq!(segment("@[user]").as_deref(), Some("@:user"));
        assert_eq!(segment("[a]-[b]").as_deref(), Some(":a-:b"));
        assert_eq!(segment("[id]").as_deref(), Some(":id"));
        assert_eq!(segment("[[id]]").as_deref(), Some(":id?"));
        assert_eq!(segment("[slug=word]").as_deref(), Some(":slug"));
        assert_eq!(segment("[...rest]").as_deref(), Some("*rest"));
        assert_eq!(segment("[[...rest]]").as_deref(), Some("*rest?"));
        assert_eq!(segment("shop").as_deref(), Some("shop"));
    }
}
