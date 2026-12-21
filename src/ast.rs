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
    find_call(node, names).map(|(_, arg)| arg)
}

/// Name and first argument of the first call in `node` named one of `names`.
pub fn find_call(node: &Value, names: &[&str]) -> Option<(String, Value)> {
    match node {
        Value::Object(map) => {
            if let Some(n) = call_name(node).filter(|n| names.contains(n)) {
                // A call without arguments (e.g. forRoot()) is skipped; keep searching.
                if let Some(arg) = node["arguments"].get(0) {
                    return Some((n.to_string(), arg.clone()));
                }
            }
            map.values().find_map(|v| find_call(v, names))
        }
        Value::Array(items) => items.iter().find_map(|v| find_call(v, names)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::member_name;

    #[test]
    fn computed_members_have_no_static_name() {
        let plain = json!({"type": "MemberExpression", "computed": false, "property": {"type": "Identifier", "name": "map"}});
        let computed = json!({"type": "MemberExpression", "computed": true, "property": {"type": "Identifier", "name": "map"}});
        assert_eq!(member_name(&plain), Some("map"));
        assert_eq!(member_name(&computed), None);
    }
}
