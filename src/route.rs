use serde::Serialize;

/// How a page reaches the browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Compiled into the bundle of its parent.
    Eager,
    /// Loaded on demand with `loadComponent` or under `loadChildren`.
    Lazy,
    /// Only sends the user elsewhere.
    Redirect,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Eager => "eager",
            Kind::Lazy => "lazy",
            Kind::Redirect => "redirect",
        }
    }
}

/// One reachable URL pattern of the app.
#[derive(Debug, Clone, Serialize)]
pub struct Route {
    pub path: String,
    pub kind: Kind,
    /// Component name, or the redirect target.
    pub target: String,
    /// Guards on this route and on every parent, outermost first.
    pub guards: Vec<String>,
    /// `file:line` of the route object, relative to the project root.
    pub source: String,
}
