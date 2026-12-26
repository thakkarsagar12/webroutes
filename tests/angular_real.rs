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
fn load_children_without_then_follows_the_default_export() {
    assert_eq!(
        rows("ng-default"),
        vec![
            "/named/one | lazy | OneComponent | ",
            "/inline/two | lazy | TwoComponent | ",
        ]
    );
}

#[test]
fn constant_paths_resolve_to_their_text() {
    assert_eq!(
        rows("ng-consts"),
        vec![
            "/about | eager | AboutComponent | ",
            "/help | eager | HelpComponent | ",
            "/admin | eager | AdminComponent | ",
            "/admin | eager | DashboardComponent | ",
            "/admin/users | eager | UsersComponent | ",
            "/admin/create | eager | CreateComponent | ",
        ]
    );
}

#[test]
fn a_path_unknown_from_source_is_a_question_mark_segment() {
    assert_eq!(
        rows("ng-unknown"),
        vec![
            "/? | eager | BuiltComponent | ",
            "/?/x | eager | XComponent | ",
            "/shop | eager | ShopComponent | ",
            "/shop/? | eager | VersionComponent | ",
        ]
    );
}

#[test]
fn an_empty_path_means_the_parent_path() {
    assert_eq!(
        rows("ng-empty"),
        vec!["/a | eager | AComponent | ", "/a | eager | BComponent | ",]
    );
}
