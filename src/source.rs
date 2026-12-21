use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;
use serde_json::Value;

/// One parsed TypeScript file, reduced to what route resolution needs.
pub struct SourceFile {
    text: String,
    pub ast: Value,
    /// Local name -> (resolved file, exported name).
    pub imports: HashMap<String, (PathBuf, String)>,
    /// Top-level variable name -> initializer.
    pub decls: HashMap<String, Value>,
}

impl SourceFile {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, &text, SourceType::ts()).parse();
        let ast: Value = serde_json::from_str(&parsed.program.to_estree_json(true, false))?;
        let dir = path.parent().unwrap_or(Path::new("."));
        let body = ast["body"].as_array().cloned().unwrap_or_default();
        let imports = body.iter().flat_map(|s| imports_of(s, dir)).collect();
        let decls = body.iter().flat_map(decls_of).collect();
        Ok(Self {
            text,
            ast,
            imports,
            decls,
        })
    }

    /// 1-based line of a node's start offset.
    pub fn line_of(&self, node: &Value) -> usize {
        let start = node["start"].as_u64().unwrap_or(0) as usize;
        self.text
            .get(..start)
            .map_or(1, |s| s.matches('\n').count() + 1)
    }
}

fn imports_of(stmt: &Value, dir: &Path) -> Vec<(String, (PathBuf, String))> {
    if stmt["type"] != "ImportDeclaration" {
        return Vec::new();
    }
    let Some(file) = stmt["source"]["value"]
        .as_str()
        .and_then(|s| resolve_module(dir, s))
    else {
        return Vec::new();
    };
    let specs = stmt["specifiers"].as_array().cloned().unwrap_or_default();
    specs
        .iter()
        .filter(|s| s["type"] == "ImportSpecifier")
        .filter_map(|s| {
            Some((
                s["local"]["name"].as_str()?.to_string(),
                (file.clone(), s["imported"]["name"].as_str()?.to_string()),
            ))
        })
        .collect()
}

fn decls_of(stmt: &Value) -> Vec<(String, Value)> {
    let decl = if stmt["type"] == "ExportNamedDeclaration" {
        &stmt["declaration"]
    } else {
        stmt
    };
    if decl["type"] != "VariableDeclaration" {
        return Vec::new();
    }
    let list = decl["declarations"].as_array().cloned().unwrap_or_default();
    list.iter()
        .filter_map(|d| Some((d["id"]["name"].as_str()?.to_string(), d["init"].clone())))
        .collect()
}

/// Resolve a relative module specifier to a `.ts` file.
// ponytail: relative paths only; tsconfig `paths` aliases are skipped until a user needs them.
pub fn resolve_module(dir: &Path, spec: &str) -> Option<PathBuf> {
    if !spec.starts_with('.') {
        return None;
    }
    let base = dir.join(spec);
    let mut with_ts = base.clone().into_os_string();
    with_ts.push(".ts");
    let candidates = [PathBuf::from(with_ts), base.join("index.ts"), base.clone()];
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .map(|p| normalize(&p))
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}
