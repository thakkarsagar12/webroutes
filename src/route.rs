use serde::Serialize;

/// How a page reaches the browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Compiled into the bundle of its parent.
    Eager,
    /// Loaded on demand with `loadComponent` or under `loadChildren`.
    Lazy,
    /// Only sends the user elsewhere.
    Redirect,
    /// A page found by file-based routing (Next.js, Nuxt, SvelteKit, Astro).
    Page,
    /// A server endpoint (API route) found by file-based routing.
    Api,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Eager => "eager",
            Kind::Lazy => "lazy",
            Kind::Redirect => "redirect",
            Kind::Page => "page",
            Kind::Api => "api",
        }
    }
}

/// One reachable URL pattern of the app.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct Route {
    pub path: String,
    pub kind: Kind,
    /// Component name, redirect target, or the page file for file-based routing.
    pub target: String,
    /// Guards on this route and every parent, outermost first. For file-based
    /// routing: middleware or hooks whose matcher covers the path (matched, not proven to block).
    pub guards: Vec<String>,
    /// `file:line` of the route object, relative to the project root.
    pub source: String,
}

/// A path relative to the project, always with `/`, so output is the same on Windows.
pub fn slash_path(p: &std::path::Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod slash_tests {
    #[test]
    fn backslashes_become_slashes() {
        assert_eq!(
            super::slash_path(std::path::Path::new(r"src\app\a.ts")),
            "src/app/a.ts"
        );
    }
}
