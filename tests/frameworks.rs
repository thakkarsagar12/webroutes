use std::path::Path;

fn rows(dir: &str) -> Vec<String> {
    let table = web_routes::scan_project(Path::new(dir)).expect("fixture scans");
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
            "/login | page | app/@modal/login/page.tsx | ",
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
            "/api/users | api | server/api/users/index.get.ts | ",
            "/sitemap.xml | api | server/routes/sitemap.xml.ts | ",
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
            "/profile/@:user | page | src/routes/profile/@[user]/+page.svelte | hooks.server",
        ]
    );
}

#[test]
fn astro_pages_and_endpoints() {
    assert_eq!(
        rows("tests/fixtures/astro"),
        vec![
            "/ | page | src/pages/index.astro | middleware",
            "/about | page | src/pages/about.md | middleware",
            "/posts/:slug | page | src/pages/posts/[slug].astro | middleware",
            "/rss.xml | api | src/pages/rss.xml.ts | middleware",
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

#[test]
fn next_single_string_matcher_and_non_page_files() {
    assert_eq!(
        rows("tests/fixtures/next-src"),
        vec![
            "/ | page | src/app/page.tsx | ",
            "/dash | page | src/app/dash/page.tsx | middleware",
        ]
    );
}

#[test]
fn angular_ngmodule_forchild_under_loadchildren() {
    assert_eq!(
        rows("tests/fixtures/ngmodule"),
        vec![
            "/ | eager | HomeComponent | ",
            "/labs | eager | HomeComponent | betaGuard,stableGuard",
            "/billing/invoices | lazy | InvoicesComponent | adminOnly",
        ]
    );
}

#[test]
fn next_middleware_without_matcher_covers_every_path() {
    assert_eq!(
        rows("tests/fixtures/next-all"),
        vec!["/ | page | app/page.tsx | middleware"]
    );
}
