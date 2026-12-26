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
fn object_table_lists_eager_lazy_nested_and_catch_all() {
    assert_eq!(
        rows("react-object"),
        vec![
            "/ | eager | Home | ",
            "/component | eager | Home | ",
            "/settings | lazy | Settings | ",
            "/dash | lazy | Dash | ",
            "/stats | lazy | Stats | ",
            "/wrapped | lazy | Dash | ",
            "/app | eager | Layout | ",
            "/app | eager | Home | ",
            "/app/users | eager | Users | ",
            "/app/abs | eager | Abs | ",
            "/ | eager | Shell | ",
            "/inside | eager | Inside | ",
            "/* | eager | Missing | ",
        ]
    );
}

#[test]
fn hash_router_in_a_jsx_file() {
    assert_eq!(rows("react-hash"), vec!["/hash | eager | Home | ",]);
}

#[test]
fn js_and_ts_are_scanned_and_tests_are_not() {
    assert_eq!(
        rows("react-exts"),
        vec!["/js | eager | Home | ", "/ts | eager | Home | ",]
    );
}

#[test]
fn redirects_from_loaders_and_navigate() {
    assert_eq!(
        rows("react-redirect"),
        vec![
            "/short | redirect | /new | ",
            "/block | redirect | /new | ",
            "/nav | redirect | /new | ",
            "/guarded | eager | Guarded | ",
        ]
    );
}

#[test]
fn tables_imported_by_name_and_by_default() {
    assert_eq!(
        rows("react-imported"),
        vec!["/named | eager | Named | ", "/default | eager | Default | ",]
    );
}

#[test]
fn jsx_routes_give_the_same_rows_as_objects() {
    assert_eq!(
        rows("react-jsx"),
        vec![
            "/a | eager | A | ",
            "/a | eager | B | ",
            "/a/dash | lazy | Dash | ",
            "/settings | lazy | Settings | ",
            "/old | redirect | /a | ",
            "/* | eager | Missing | ",
        ]
    );
}

#[test]
fn create_routes_from_elements() {
    assert_eq!(
        rows("react-elements"),
        vec![
            "/a | eager | A | ",
            "/a | eager | B | ",
            "/a/dash | lazy | Dash | ",
            "/settings | lazy | Settings | ",
            "/old | redirect | /a | ",
            "/* | eager | Missing | ",
        ]
    );
}

#[test]
fn two_routers_over_one_table_list_each_route_once() {
    assert_eq!(
        rows("react-ternary"),
        vec!["/one | eager | One | ", "/two | eager | Two | ",]
    );
}

#[test]
fn a_parent_trailing_splat_does_not_consume_the_child_path() {
    assert_eq!(
        rows("react-splat"),
        vec![
            "/* | eager | Shell | ",
            "/video | eager | Video | ",
            "/* | eager | Missing | ",
            "/files/* | eager | Files | ",
            "/files/* | eager | FileList | ",
            "/files/edit | eager | Edit | ",
        ]
    );
}
