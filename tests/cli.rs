use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_web-routes"))
        .args(args)
        .output()
        .expect("binary runs")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}

#[test]
fn table_is_the_default_format() {
    let o = run(&["tests/fixtures/basic"]);
    assert!(o.status.success());
    let out = stdout(&o);
    assert!(
        out.starts_with("path | kind | target | guards | source\n"),
        "{out}"
    );
    assert!(
        out.contains(
            "/shop/cart | lazy | CartComponent | cartGuard | src/app/shop/shop.routes.ts:8"
        )
    );
}

#[test]
fn csv_and_json_formats() {
    let csv = stdout(&run(&["tests/fixtures/basic", "--format", "csv"]));
    assert!(
        csv.contains("/admin/users,eager,UsersComponent,authGuard,src/app/admin/admin.routes.ts:5")
    );
    let json: serde_json::Value =
        serde_json::from_str(&stdout(&run(&["--format", "json", "tests/fixtures/basic"])))
            .expect("valid JSON");
    assert_eq!(json.as_array().map(Vec::len), Some(8));
    assert_eq!(json[1]["kind"], "lazy");
}

#[test]
fn bad_arguments_fail_with_usage() {
    for args in [
        vec![],
        vec!["--format", "xml", "tests/fixtures/basic"],
        vec!["--help"],
    ] {
        let o = run(&args);
        assert!(!o.status.success(), "{args:?} should fail");
        assert!(
            String::from_utf8_lossy(&o.stderr).contains("usage: web-routes"),
            "{args:?}"
        );
    }
}

#[test]
fn missing_folder_exits_1() {
    let o = run(&["tests/fixtures/does-not-exist"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("not a folder"));
}

#[test]
fn mcp_mode_serves_over_stdin_and_stdout() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_web-routes"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("mcp starts");
    let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n\n{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}\n";
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("write");
    let out = child.wait_with_output().expect("exits when stdin closes");
    let lines: Vec<&str> = std::str::from_utf8(&out.stdout)
        .expect("utf8")
        .lines()
        .collect();
    assert_eq!(
        lines.len(),
        2,
        "blank lines and notifications get no reply: {lines:?}"
    );
    assert!(lines[0].contains("\"id\":1") && lines[1].contains("list_routes"));
}
