use serde_json::{Value, json};

fn call(req: Value) -> Value {
    let out = web_routes::mcp::handle(&req.to_string()).expect("request gets a reply");
    serde_json::from_str(&out).expect("reply is JSON")
}

#[test]
fn initialize_announces_tools() {
    let r = call(
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18"}}),
    );
    assert_eq!(r["id"], 1);
    assert_eq!(r["result"]["serverInfo"]["name"], "web-routes");
    assert!(r["result"]["capabilities"]["tools"].is_object());
}

#[test]
fn notifications_get_no_reply() {
    let req = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    assert!(web_routes::mcp::handle(&req.to_string()).is_none());
}

#[test]
fn list_routes_tool_returns_the_route_table() {
    let tools = call(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
    assert_eq!(tools["result"]["tools"][0]["name"], "list_routes");
    let r = call(json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
        "params": {"name": "list_routes", "arguments": {"project_dir": "tests/fixtures/basic"}}}));
    let text = r["result"]["content"][0]["text"]
        .as_str()
        .expect("text content");
    let routes: Value = serde_json::from_str(text).expect("routes JSON");
    assert_eq!(routes.as_array().map(Vec::len), Some(8));
    assert_eq!(r["result"]["isError"], false);
}

#[test]
fn bad_project_dir_is_a_tool_error_not_a_crash() {
    let r = call(json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call",
        "params": {"name": "list_routes", "arguments": {}}}));
    assert_eq!(r["result"]["isError"], true);
}

#[test]
fn unknown_method_is_a_jsonrpc_error() {
    let r = call(json!({"jsonrpc": "2.0", "id": 5, "method": "nope"}));
    assert_eq!(r["error"]["code"], -32601);
}

#[test]
fn invalid_json_is_a_parse_error() {
    let out = web_routes::mcp::handle("{not json").expect("parse errors get a reply");
    let r: Value = serde_json::from_str(&out).expect("reply is JSON");
    assert_eq!(r["error"]["code"], -32700);
}

#[test]
fn unknown_tool_and_missing_folder_are_tool_errors() {
    let r = call(
        json!({"jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": {"name": "nope", "arguments": {}}}),
    );
    assert_eq!(r["result"]["isError"], true);
    let r = call(json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call",
        "params": {"name": "list_routes", "arguments": {"project_dir": "tests/fixtures/does-not-exist"}}}));
    assert_eq!(r["result"]["isError"], true);
    assert!(
        r["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or("")
            .contains("not a folder")
    );
}

#[test]
fn initialize_falls_back_to_a_default_protocol_version() {
    let r = call(json!({"jsonrpc": "2.0", "id": 8, "method": "initialize"}));
    assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
}

#[test]
fn ping_returns_an_empty_result() {
    let r = call(json!({"jsonrpc": "2.0", "id": 9, "method": "ping"}));
    assert_eq!(r["result"], json!({}));
}
