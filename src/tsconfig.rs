//! Import aliases from `tsconfig.json`: `paths`, `baseUrl`, `extends` and `references`.
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::ast::{prop, str_value};

/// `paths` entries: pattern -> targets.
type Patterns = Vec<(String, Vec<String>)>;

/// The alias settings of one config after `extends` and `references`.
#[derive(Default)]
pub struct Aliases {
    base_url: Option<PathBuf>,
    /// Folder of the config that declares `paths`, and its entries.
    paths: Option<(PathBuf, Patterns)>,
}

/// Alias settings already read, by config file.
pub type Cache = HashMap<PathBuf, Aliases>;

/// Paths (without extension) that the non-relative import `spec`, written in `dir`,
/// can stand for. Best match first; empty when no alias applies.
pub fn alias_targets(dir: &Path, spec: &str, cache: &mut Cache) -> Vec<PathBuf> {
    let Some(config) = dir
        .ancestors()
        .map(|d| d.join("tsconfig.json"))
        .find(|p| p.is_file())
    else {
        return Vec::new();
    };
    let aliases = cache
        .entry(config)
        .or_insert_with_key(|file| load(file, &mut HashSet::new()));
    let mut out = Vec::new();
    if let Some((declared_in, patterns)) = &aliases.paths {
        let from = aliases.base_url.as_ref().unwrap_or(declared_in);
        out.extend(matching(patterns, spec).iter().map(|t| from.join(t)));
    }
    out.extend(aliases.base_url.as_ref().map(|b| b.join(spec)));
    out
}

/// Targets of the exact pattern, else of the wildcard with the longest prefix.
fn matching(patterns: &Patterns, spec: &str) -> Vec<String> {
    if let Some((_, targets)) = patterns.iter().find(|(p, _)| p == spec) {
        return targets.clone();
    }
    patterns
        .iter()
        .filter_map(|(pattern, targets)| {
            let (prefix, suffix) = pattern.split_once('*')?;
            let star = spec.strip_prefix(prefix)?.strip_suffix(suffix)?;
            Some((prefix.len(), star, targets))
        })
        .max_by_key(|(len, _, _)| *len)
        .map(|(_, star, targets)| targets.iter().map(|t| t.replacen('*', star, 1)).collect())
        .unwrap_or_default()
}

/// `seen` stops circular `extends`. An unreadable config counts as empty.
fn load(file: &Path, seen: &mut HashSet<PathBuf>) -> Aliases {
    let mut out = Aliases::default();
    let file = crate::source::normalize(file);
    if !seen.insert(file.clone()) {
        return out;
    }
    let Some(config) = read(&file) else {
        return out;
    };
    let dir = file.parent().unwrap_or(Path::new("."));
    // ponytail: `extends` of an npm package is skipped; look in node_modules if a user needs it.
    for parent in strings(prop(&config, "extends")) {
        if parent.starts_with('.') {
            merge(&mut out, load(&json_file(&dir.join(parent)), seen));
        }
    }
    merge(&mut out, own_aliases(&config, dir));
    if out.paths.is_some() || out.base_url.is_some() {
        return out;
    }
    // ponytail: the first referenced project with aliases wins; `include` is not checked.
    let references = prop(&config, "references").and_then(|r| r["elements"].as_array());
    references
        .into_iter()
        .flatten()
        .filter_map(|r| prop(r, "path").and_then(str_value))
        .map(|p| load(&json_file(&dir.join(p)), seen))
        .find(|a| a.paths.is_some() || a.base_url.is_some())
        .unwrap_or(out)
}

fn own_aliases(config: &Value, dir: &Path) -> Aliases {
    let Some(options) = prop(config, "compilerOptions") else {
        return Aliases::default();
    };
    let paths = prop(options, "paths")
        .and_then(|p| p["properties"].as_array())
        .map(|list| {
            list.iter()
                .filter_map(|p| Some((str_value(&p["key"])?.into(), strings(Some(&p["value"])))))
                .collect()
        });
    Aliases {
        base_url: prop(options, "baseUrl")
            .and_then(str_value)
            .map(|b| dir.join(b)),
        paths: paths.map(|list| (dir.to_path_buf(), list)),
    }
}

/// Settings in `over` replace those in `out`.
fn merge(out: &mut Aliases, over: Aliases) {
    out.base_url = over.base_url.or(out.base_url.take());
    out.paths = over.paths.or(out.paths.take());
}

/// A string, or an array of strings.
fn strings(node: Option<&Value>) -> Vec<String> {
    let Some(node) = node else {
        return Vec::new();
    };
    match node["elements"].as_array() {
        Some(list) => list.iter().filter_map(str_value).map(Into::into).collect(),
        None => str_value(node).map(Into::into).into_iter().collect(),
    }
}

/// A config may be named by its folder, or without `.json`.
fn json_file(path: &Path) -> PathBuf {
    if path.is_dir() {
        return path.join("tsconfig.json");
    }
    if path.is_file() {
        return path.to_path_buf();
    }
    let mut name = path.as_os_str().to_owned();
    name.push(".json");
    name.into()
}

/// Read as a JavaScript expression, so comments and trailing commas are fine.
fn read(file: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(file).ok()?;
    let text = format!("({}\n)", text.trim_start_matches('\u{feff}'));
    let ast = crate::source::parse(&text, Path::new("tsconfig.ts")).ok()?;
    Some(crate::ast::unwrap(&ast["body"][0]["expression"]).clone())
}
