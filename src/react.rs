//! React Router's JSX: `<Route>` elements read as route objects.
use serde_json::{Value, json};

use crate::ast::{call_name, ident, prop, unwrap};

/// Outermost `<Routes>` elements in `node`.
// ponytail: a `<Routes>` inside a page is listed from "/"; joining it to the parent's
// `path="x/*"` needs component resolution.
pub fn routes_elements(node: &Value) -> Vec<&Value> {
    match node {
        Value::Object(_) if element_name(node) == Some("Routes") => vec![node],
        Value::Object(map) => map.values().flat_map(routes_elements).collect(),
        Value::Array(items) => items.iter().flat_map(routes_elements).collect(),
        _ => Vec::new(),
    }
}

/// `<Route>` elements in `node` as route objects, looking through `<Routes>`,
/// fragments, `{cond && ...}` and `{cond ? ... : ...}`. Any other child that can hold
/// routes is returned as it is, so that the caller can warn about it.
pub fn route_objects(node: &Value) -> Vec<Value> {
    let node = unwrap(node);
    match node["type"].as_str().unwrap_or("") {
        "JSXElement" if element_name(node) == Some("Route") => vec![route_object(node)],
        "JSXElement" if matches!(element_name(node), Some("Routes" | "Fragment")) => {
            child_objects(node)
        }
        "JSXFragment" => child_objects(node),
        "JSXExpressionContainer" => route_objects(&node["expression"]),
        "LogicalExpression" => route_objects(&node["right"]),
        "ConditionalExpression" => [&node["consequent"], &node["alternate"]]
            .into_iter()
            .flat_map(route_objects)
            .collect(),
        "JSXText" | "JSXEmptyExpression" | "Literal" | "" => Vec::new(),
        _ => vec![node.clone()],
    }
}

fn child_objects(node: &Value) -> Vec<Value> {
    let children = node["children"].as_array().into_iter().flatten();
    children.flat_map(route_objects).collect()
}

/// `<Route path="a" element={<A />}>...</Route>` -> `{ path: "a", element: <A />, children: [...] }`.
fn route_object(node: &Value) -> Value {
    let property = |name: &str, value: Value| json!({"type": "Property", "key": {"type": "Identifier", "name": name}, "value": value});
    let attributes = node["openingElement"]["attributes"].as_array();
    let mut properties: Vec<Value> = attributes
        .into_iter()
        .flatten()
        .filter_map(|a| {
            if a["type"] == "JSXSpreadAttribute" {
                return Some(json!({"type": "SpreadElement", "argument": a["argument"]}));
            }
            let name = a["name"]["name"].as_str()?;
            Some(property(name, attribute_value(a).clone()))
        })
        .collect();
    let children = child_objects(node);
    if !children.is_empty() {
        let list = json!({"type": "ArrayExpression", "elements": children});
        properties.push(property("children", list));
    }
    json!({"type": "ObjectExpression", "start": node["start"], "properties": properties})
}

fn attribute_value(attribute: &Value) -> &Value {
    let value = &attribute["value"];
    if value["type"] == "JSXExpressionContainer" {
        &value["expression"]
    } else {
        value
    }
}

/// `<Name>` or `<React.Name>` -> "Name".
pub fn element_name(node: &Value) -> Option<&str> {
    let name = &node["openingElement"]["name"];
    name["name"]
        .as_str()
        .or_else(|| name["property"]["name"].as_str())
}

/// The page element in a route's `element`, inside any `<Suspense>` or fragment.
pub fn page_element(node: &Value) -> &Value {
    let node = unwrap(node);
    if node["type"] != "JSXFragment" && element_name(node) != Some("Suspense") {
        return node;
    }
    let children = node["children"].as_array().into_iter().flatten();
    let mut elements = children.filter(|c| c["type"] == "JSXElement" || c["type"] == "JSXFragment");
    elements.next().map_or(node, page_element)
}

/// Where a route always redirects: `element: <Navigate to=... />`, or a `loader`
/// that does nothing but `redirect(...)`. A redirect behind an `if` is a check, not a redirect.
pub fn redirect_target(route: &Value) -> Option<&Value> {
    if let Some(page) = prop(route, "element").map(page_element)
        && element_name(page) == Some("Navigate")
    {
        let attributes = page["openingElement"]["attributes"].as_array()?;
        let to = attributes.iter().find(|a| a["name"]["name"] == "to")?;
        return Some(attribute_value(to));
    }
    let mut body = unwrap(&unwrap(prop(route, "loader")?)["body"]);
    if let Some([only]) = body["body"].as_array().map(Vec::as_slice) {
        body = unwrap(&only["argument"]);
    }
    let is_redirect =
        matches!(call_name(body), Some("redirect" | "replace")) && ident(&body["callee"]).is_some();
    is_redirect.then(|| &body["arguments"][0])
}
