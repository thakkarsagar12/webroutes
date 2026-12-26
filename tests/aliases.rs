use std::path::Path;

fn rows(fixture: &str) -> Vec<String> {
    let dir = Path::new("tests/fixtures").join(fixture);
    let table = webroutes::scan_project(&dir).expect("fixture parses");
    table
        .iter()
        .map(|r| {
            format!(
                "{} | {} | {} | {}",
                r.path,
                r.kind.label(),
                r.target,
                r.guards.join(",")
            )
        })
        .collect()
}

#[test]
fn wildcard_exact_and_base_url_imports() {
    assert_eq!(
        rows("alias-basic"),
        vec![
            "/wild | eager | WildComponent | ",
            "/based | eager | BasedComponent | ",
            "/lazy/page | lazy | LazyComponent | ",
        ]
    );
}

#[test]
fn paths_are_relative_to_the_declaring_config() {
    assert_eq!(rows("alias-nobase"), vec!["/a | eager | AComponent | ",]);
}

#[test]
fn extends_into_a_monorepo_with_fallback_and_longest_prefix() {
    assert_eq!(
        rows("alias-mono/apps/web"),
        vec![
            "/shared | eager | SharedComponent | ",
            "/admin/users | lazy | UsersComponent | ",
        ]
    );
}

#[test]
fn scanning_dot_from_inside_the_app_gives_the_same_rows() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_webroutes"))
        .args([".", "--format", "json"])
        .current_dir("tests/fixtures/alias-mono/apps/web")
        .output()
        .expect("binary runs");
    assert!(out.status.success());
    let table: serde_json::Value = serde_json::from_slice(&out.stdout).expect("routes JSON");
    let got: Vec<_> = table
        .as_array()
        .expect("array")
        .iter()
        .map(|r| (r["path"].as_str(), r["target"].as_str()))
        .collect();
    assert_eq!(
        got,
        vec![
            (Some("/shared"), Some("SharedComponent")),
            (Some("/admin/users"), Some("UsersComponent")),
        ]
    );
}

#[test]
fn tsconfig_with_comments_and_trailing_commas() {
    assert_eq!(rows("alias-jsonc"), vec!["/a | eager | AComponent | ",]);
}

#[test]
fn paths_in_a_referenced_config() {
    assert_eq!(rows("alias-refs"), vec!["/a | eager | AComponent | ",]);
}

#[test]
fn broken_extends_is_harmless() {
    assert_eq!(rows("alias-broken"), vec!["/a | eager | AComponent | ",]);
}

#[test]
fn circular_extends_is_harmless() {
    assert_eq!(rows("alias-circular"), vec!["/a | eager | AComponent | ",]);
}
