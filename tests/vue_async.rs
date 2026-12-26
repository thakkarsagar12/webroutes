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
fn define_async_component_is_lazy() {
    assert_eq!(
        rows("vue-async"),
        vec!["/about | lazy | About | ", "/team | lazy | Team | ",]
    );
}

#[test]
fn a_lazy_top_level_const_is_lazy() {
    assert_eq!(
        rows("vue-const"),
        vec!["/reports | lazy | Reports | ", "/audit | lazy | Audit | ",]
    );
}

#[test]
fn imported_and_plain_components_stay_eager() {
    assert_eq!(
        rows("vue-eager"),
        vec!["/ | eager | Home | ", "/plain | eager | Plain | ",]
    );
}
