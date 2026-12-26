//! Minimal MCP server over stdio: newline-delimited JSON-RPC 2.0.
// ponytail: hand-rolled, 3 methods; switch to the rmcp crate if we need resources, prompts or HTTP transport.
use std::io::{BufRead, Write};
use std::path::Path;

use serde_json::{Value, json};

const DEFAULT_PROTOCOL: &str = "2025-06-18";

/// Serve MCP on stdin and stdout until stdin closes.
pub fn serve() -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle(&line) {
            writeln!(stdout, "{reply}")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

/// Answer one JSON-RPC message. Notifications get no reply.
pub fn handle(line: &str) -> Option<String> {
    let Ok(req) = serde_json::from_str::<Value>(line) else {
        return Some(error(&Value::Null, -32700, "parse error"));
    };
    let id = req.get("id")?.clone();
    let params = &req["params"];
    let reply = match req["method"].as_str().unwrap_or("") {
        "initialize" => ok(&id, initialize(params)),
        "ping" => ok(&id, json!({})),
        "tools/list" => ok(&id, json!({ "tools": [list_routes_tool()] })),
        "tools/call" => ok(&id, call_tool(params)),
        _ => error(&id, -32601, "method not found"),
    };
    Some(reply)
}

fn initialize(params: &Value) -> Value {
    let version = params["protocolVersion"]
        .as_str()
        .unwrap_or(DEFAULT_PROTOCOL);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "webroutes", "version": env!("CARGO_PKG_VERSION") },
    })
}

fn list_routes_tool() -> Value {
    json!({
        "name": "list_routes",
        "description": "List every route of a web app from its source code (Angular, Vue Router, React Router, Next.js, Nuxt, SvelteKit, Astro): path, kind (eager, lazy, page, api or redirect), target, guards and file:line.",
        "inputSchema": {
            "type": "object",
            "properties": { "project_dir": { "type": "string", "description": "Absolute path of the project folder (the one with package.json)." } },
            "required": ["project_dir"],
        },
    })
}

fn call_tool(params: &Value) -> Value {
    if params["name"] != "list_routes" {
        return tool_result("unknown tool", true);
    }
    let Some(dir) = params["arguments"]["project_dir"].as_str() else {
        return tool_result("project_dir is required", true);
    };
    let scan = crate::scan_with_warnings(Path::new(dir));
    match scan.and_then(|(rows, warnings)| Ok((serde_json::to_string(&rows)?, warnings))) {
        Ok((text, warnings)) => {
            let mut result = tool_result(&text, false);
            if !warnings.is_empty() {
                let text = format!("Routes may be missing:\n{}", warnings.join("\n"));
                if let Some(content) = result["content"].as_array_mut() {
                    content.push(json!({ "type": "text", "text": text }));
                }
            }
            result
        }
        Err(e) => tool_result(&format!("{e:#}"), true),
    }
}

fn tool_result(text: &str, is_error: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
}

fn ok(id: &Value, result: Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}

fn error(id: &Value, code: i64, message: &str) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }).to_string()
}
