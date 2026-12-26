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
    list.iter().find(|p| has_key(p, key)).map(|p| &p["value"])
}

/// Is `property` of an object literal written as `key: ...`?
pub fn has_key(property: &Value, key: &str) -> bool {
    property["type"] == "Property"
        && (ident(&property["key"]) == Some(key) || str_value(&property["key"]) == Some(key))
}

/// Every call in `node` named one of `names`, in source order. Calls without arguments,
/// e.g. `forRoot()`, are skipped.
pub fn find_calls<'a>(node: &'a Value, names: &[&str]) -> Vec<&'a Value> {
    match node {
        Value::Object(map) => {
            let named = call_name(node).is_some_and(|n| names.contains(&n));
            if named && node["arguments"].get(0).is_some() {
                return vec![node];
            }
            // The keys of a JSON object are sorted by name: `alternate` before `consequent`.
            let mut calls: Vec<_> = map.values().flat_map(|v| find_calls(v, names)).collect();
            calls.sort_by_key(|call| call["start"].as_u64());
            calls
        }
        Value::Array(items) => items.iter().flat_map(|v| find_calls(v, names)).collect(),
        _ => Vec::new(),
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
