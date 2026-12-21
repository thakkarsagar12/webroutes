//! Small read helpers over the ESTree JSON that oxc produces.
use serde_json::Value;

/// Strip parentheses and TypeScript-only wrappers (`as`, `satisfies`, `!`).
pub fn unwrap(node: &Value) -> &Value {
    match node["type"].as_str() {
        Some(
            "ParenthesizedExpression"
            | "TSAsExpression"
            | "TSSatisfiesExpression"
            | "TSNonNullExpression",
        ) => unwrap(&node["expression"]),
        _ => node,
    }
}

pub fn ident(node: &Value) -> Option<&str> {
    (node["type"] == "Identifier")
        .then(|| node["name"].as_str())
        .flatten()
}

pub fn str_value(node: &Value) -> Option<&str> {
    let node = unwrap(node);
    (node["type"] == "Literal")
        .then(|| node["value"].as_str())
        .flatten()
}

/// `a.b` -> "b".
pub fn member_name(node: &Value) -> Option<&str> {
    let node = unwrap(node);
    (node["type"] == "MemberExpression" && node["computed"] == false)
        .then(|| ident(&node["property"]))
        .flatten()
}

/// `fn(...)` or `obj.fn(...)` -> "fn".
pub fn call_name(node: &Value) -> Option<&str> {
    if node["type"] != "CallExpression" {
        return None;
    }
    ident(&node["callee"]).or_else(|| member_name(&node["callee"]))
}

/// Value of property `key` in an object literal.
pub fn prop<'a>(obj: &'a Value, key: &str) -> Option<&'a Value> {
    let list = obj["properties"].as_array()?;
    list.iter()
        .find(|p| {
            p["type"] == "Property"
                && (ident(&p["key"]) == Some(key) || str_value(&p["key"]) == Some(key))
        })
        .map(|p| &p["value"])
}

/// First argument of the first call anywhere in `node` named one of `names`.
pub fn find_call_arg(node: &Value, names: &[&str]) -> Option<Value> {
    match node {
        Value::Object(map) => {
            if call_name(node).is_some_and(|n| names.contains(&n)) {
                return node["arguments"].get(0).cloned();
            }
            map.values().find_map(|v| find_call_arg(v, names))
        }
        Value::Array(items) => items.iter().find_map(|v| find_call_arg(v, names)),
        _ => None,
    }
}
