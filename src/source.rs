use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;
use serde_json::{Value, json};

use crate::tsconfig::Cache;

/// Source files that can hold routes.
pub const EXTENSIONS: [&str; 4] = ["ts", "tsx", "jsx", "js"];

/// One parsed source file, reduced to what route resolution needs.
#[derive(Default)]
pub struct SourceFile {
    text: String,
    pub ast: Value,
    /// Local name -> (module specifier, exported name).
    pub imports: HashMap<String, (String, String)>,
    /// Top-level variable name -> initializer; `default` -> the default export.
    pub decls: HashMap<String, Value>,
}

impl SourceFile {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        let ast = parse(&text, path)?;
        let body = ast["body"].as_array().cloned().unwrap_or_default();
        let imports = body.iter().flat_map(imports_of).collect();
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

/// ESTree JSON of `text`; the extension of `path` picks TypeScript, JavaScript or JSX.
pub fn parse(text: &str, path: &Path) -> Result<Value> {
    let allocator = Allocator::default();
    let kind = SourceType::from_path(path).unwrap_or(SourceType::ts());
    // React projects often write JSX in plain `.js` files.
    let kind = kind.with_jsx(kind.is_jsx() || kind.is_javascript());
    let parsed = Parser::new(&allocator, text, kind).parse();
    ensure!(!parsed.fatal_error, "the code cannot be parsed");
    serde_json::from_str(&parsed.program.to_estree_json(true, false))
        .context("the code is nested too deep")
}

fn imports_of(stmt: &Value) -> Vec<(String, (String, String))> {
    if stmt["type"] != "ImportDeclaration" {
        return Vec::new();
    }
    let Some(from) = stmt["source"]["value"].as_str() else {
        return Vec::new();
    };
    let specs = stmt["specifiers"].as_array().cloned().unwrap_or_default();
    specs
        .iter()
        .filter_map(|s| {
            let exported = match s["type"].as_str()? {
                "ImportSpecifier" => s["imported"]["name"].as_str()?,
                "ImportDefaultSpecifier" => "default",
                _ => return None,
            };
            let local = s["local"]["name"].as_str()?.to_string();
            Some((local, (from.to_string(), exported.to_string())))
        })
        .collect()
}

fn decls_of(stmt: &Value) -> Vec<(String, Value)> {
    if stmt["type"] == "ExportDefaultDeclaration" {
        // A class (an Angular module) holds its table in `forChild`, not in a value.
        if stmt["declaration"]["type"] == "ClassDeclaration" {
            return Vec::new();
        }
        return vec![("default".to_string(), stmt["declaration"].clone())];
    }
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
        .flat_map(|d| match d["id"]["name"].as_str() {
            Some(name) => vec![(name.to_string(), d["init"].clone())],
            None => destructured(d),
        })
        .collect()
}

/// `const { a, b: c } = obj` -> `a` = `obj.a`, `c` = `obj.b`.
fn destructured(decl: &Value) -> Vec<(String, Value)> {
    let list = decl["id"]["properties"].as_array().into_iter().flatten();
    list.filter(|p| p["computed"] == false)
        .filter_map(|p| {
            let member = json!({"type": "MemberExpression", "computed": false,
                "object": decl["init"], "property": p["key"]});
            Some((p["value"]["name"].as_str()?.to_string(), member))
        })
        .collect()
}

/// Resolve a module specifier, relative or through a `tsconfig.json` alias, to a source file.
pub fn resolve_module(dir: &Path, spec: &str, cache: &mut Cache) -> Option<PathBuf> {
    if spec.starts_with('.') {
        return source_file(&dir.join(spec));
    }
    crate::tsconfig::alias_targets(dir, spec, cache)
        .iter()
        .find_map(|base| source_file(base))
}

/// The file `base` names: with an extension added, as a folder's `index`, or as written.
fn source_file(base: &Path) -> Option<PathBuf> {
    let with_ext = |ext: &&str| {
        let mut name = base.as_os_str().to_owned();
        name.push(format!(".{ext}"));
        PathBuf::from(name)
    };
    let index = |ext: &&str| base.join(format!("index.{ext}"));
    EXTENSIONS
        .iter()
        .map(with_ext)
        .chain(EXTENSIONS.iter().map(index))
        .chain([base.to_path_buf()])
        .find(|p| p.is_file())
        .map(|p| normalize(&p))
}

/// Resolve `.` and `..` by name. Expects an absolute path.
pub fn normalize(path: &Path) -> PathBuf {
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
