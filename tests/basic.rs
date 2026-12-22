use std::path::Path;

fn rows() -> Vec<String> {
    let table = web_routes::scan_project(Path::new("tests/fixtures/basic")).expect("fixture parses");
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
fn lists_every_page_with_kind_target_and_guards() {
    let expected = vec![
        "/ | eager | HomeComponent | ",
        "/login | lazy | LoginComponent | ",
        "/admin/users | eager | UsersComponent | authGuard",
        "/admin/users/:id | lazy | UserDetailComponent | authGuard",
        "/shop/list | lazy | ListComponent | ",
        "/shop/cart | lazy | CartComponent | cartGuard",
        "/reports/daily | eager | DailyComponent | authGuard",
        "/old-login | redirect | login | ",
    ];
    assert_eq!(rows(), expected);
}

#[test]
fn records_the_source_file_of_each_route() {
    let table = web_routes::scan_project(Path::new("tests/fixtures/basic")).expect("fixture parses");
    let cart = table
        .iter()
        .find(|r| r.path == "/shop/cart")
        .expect("cart route");
    assert!(
        cart.source.ends_with("shop/shop.routes.ts:8"),
        "{}",
        cart.source
    );
}

#[test]
fn missing_folder_is_an_error() {
    assert!(web_routes::scan_project(Path::new("tests/fixtures/does-not-exist")).is_err());
}
