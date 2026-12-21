use std::path::Path;

fn rows(dir: &str) -> Vec<String> {
    let table = webroutes::scan_project(Path::new(dir)).expect("fixture scans");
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
fn next_app_and_pages_router() {
    assert_eq!(
        rows("tests/fixtures/next"),
        vec![
            "/ | page | app/page.tsx | ",
            "/about | page | app/(marketing)/about/page.tsx | ",
            "/api/ping | api | pages/api/ping.ts | middleware",
            "/api/users | api | app/api/users/route.ts | middleware",
            "/docs/*slug | page | app/docs/[...slug]/page.mdx | ",
            "/legacy | page | pages/legacy.tsx | ",
            "/shop/:id | page | app/shop/[id]/page.tsx | middleware",
        ]
    );
}

#[test]
fn nuxt_pages_and_server_api() {
    assert_eq!(
        rows("tests/fixtures/nuxt"),
        vec![
            "/ | page | pages/index.vue | auth",
            "/*slug | page | pages/[...slug].vue | auth",
            "/api/hello | api | server/api/hello.ts | ",
            "/users | page | pages/users/index.vue | auth",
            "/users/:id | page | pages/users/[id].vue | auth",
        ]
    );
}

#[test]
fn sveltekit_routes() {
    assert_eq!(
        rows("tests/fixtures/sveltekit"),
        vec![
            "/ | page | src/routes/+page.svelte | hooks.server",
            "/api/health | api | src/routes/api/health/+server.ts | hooks.server",
            "/blog | page | src/routes/(app)/blog/+page.svelte | hooks.server",
            "/blog/:slug | page | src/routes/(app)/blog/[slug=word]/+page.svelte | hooks.server",
        ]
    );
}

#[test]
fn astro_pages_and_endpoints() {
    assert_eq!(
        rows("tests/fixtures/astro"),
        vec![
            "/ | page | src/pages/index.astro | ",
            "/about | page | src/pages/about.md | ",
            "/posts/:slug | page | src/pages/posts/[slug].astro | ",
            "/rss.xml | api | src/pages/rss.xml.ts | ",
        ]
    );
}

#[test]
fn vue_router_routes() {
    assert_eq!(
        rows("tests/fixtures/vue"),
        vec![
            "/ | eager | Home | ",
            "/about | lazy | About | ",
            "/account/settings | lazy | Settings | requireAuth",
            "/old | redirect | /about | ",
            "/:pathMatch(.*)* | lazy | NotFound | ",
        ]
    );
}
