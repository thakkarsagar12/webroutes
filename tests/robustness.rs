use std::path::Path;
use std::process::Command;

/// Rows on stdout (without the header) and stderr of a scan that must exit with 0.
fn scan(dir: &Path) -> (Vec<String>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_webroutes"))
        .arg(dir)
        .output()
        .expect("binary runs");
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(
        out.status.success(),
        "exit {:?}: {stderr}",
        out.status.code()
    );
    let rows = String::from_utf8_lossy(&out.stdout)
        .lines()
        .skip(1)
        .map(str::to_string)
        .collect();
    (rows, stderr)
}

fn rows(fixture: &str) -> Vec<String> {
    scan(&Path::new("tests/fixtures").join(fixture)).0
}

/// A good app plus one file that cannot be read: the app is listed, the file is named on stderr.
fn assert_bad_file_is_skipped(name: &str, content: &[u8]) {
    let dir = tempfile::tempdir().expect("temp dir");
    let app = "provideRouter([{ path: 'home', component: HomeComponent }]);\n";
    std::fs::write(dir.path().join("main.ts"), app).expect("write app");
    std::fs::write(dir.path().join(name), content).expect("write bad file");
    let (rows, stderr) = scan(dir.path());
    assert_eq!(rows, vec!["/home | eager | HomeComponent |  | main.ts:1"]);
    assert!(stderr.contains(name), "no warning names {name}: {stderr:?}");
}

#[test]
fn a_default_exported_module_keeps_its_for_child_routes() {
    assert_eq!(
        rows("ng-default-module"),
        vec![
            "/admin/users | lazy | UsersComponent |  | src/admin.module.ts:4",
            "/shop/cart | lazy | CartComponent |  | src/shop.module.ts:4",
        ]
    );
}

#[test]
fn a_file_that_is_not_utf8_is_skipped_with_a_warning() {
    assert_bad_file_is_skipped("legacy.js", b"// createRouter caf\xe9\nvar x = 1;\n");
}

#[test]
fn a_file_nested_too_deep_is_skipped_with_a_warning() {
    let sum = vec!["'a'"; 150].join(" + ");
    let code = format!("function createRouter() {{}}\nvar s = {sum};\n");
    assert_bad_file_is_skipped("vendor.js", code.as_bytes());
}

#[test]
fn a_spread_that_may_hold_the_path_is_a_question_mark_segment() {
    assert_eq!(
        rows("react-spread"),
        vec![
            "/app | eager | Layout |  | src/main.tsx:5",
            "/app/? | eager | Secret |  | src/main.tsx:9",
            "/app/known | eager | Known |  | src/main.tsx:10",
            "/jsx | eager | Layout |  | src/main.tsx:17",
            "/jsx/? | eager | Page |  | src/main.tsx:18",
            "/jsx/known | eager | Known |  | src/main.tsx:19",
        ]
    );
}

#[test]
fn both_routers_of_a_conditional_are_listed() {
    assert_eq!(
        rows("react-two-routers"),
        vec![
            "/admin | eager | Admin |  | src/main.tsx:4",
            "/user | eager | User |  | src/main.tsx:5",
        ]
    );
}

#[test]
fn routes_that_cannot_be_followed_give_a_warning() {
    let (rows, stderr) = scan(Path::new("tests/fixtures/ng-runtime-spread"));
    assert_eq!(
        rows,
        vec!["/home | eager | HomeComponent |  | src/main.ts:3"]
    );
    assert!(stderr.contains("main.ts"), "no warning: {stderr:?}");
}
