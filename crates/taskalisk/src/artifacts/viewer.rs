//! `dag.html` (flyingrobots/taskalisk#236). Not built yet.

use serde_json::Value;

/// A vendored third-party script.
#[derive(Clone, Copy, Debug)]
pub struct Vendored {
    /// Its release.
    pub version: &'static str,
    /// The SHA-256 of its bytes.
    pub sha256: &'static str,
    /// Its text.
    pub source: &'static str,
}

/// The vendored Pele.
pub const PELE: Vendored = Vendored {
    version: "",
    sha256: "",
    source: "",
};

/// A colour theme of the page.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// Its name.
    pub name: &'static str,
    /// The page's background.
    pub background: &'static str,
    /// The page's text.
    pub text: &'static str,
    /// Secondary text.
    pub muted: &'static str,
}

/// The page's themes.
pub const THEMES: [Theme; 0] = [];

/// One state of the legend.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    /// The state.
    pub state: &'static str,
    /// What the legend says of it.
    pub words: &'static str,
    /// Its mark.
    pub mark: &'static str,
    /// Its fill.
    pub fill: &'static str,
    /// Its outline.
    pub stroke: &'static str,
    /// Its text colour.
    pub text: &'static str,
    /// Whether its outline is dashed.
    pub dashed: bool,
}

/// The legend.
pub const LEGEND: [Entry; 0] = [];

/// The viewer's diagram.
#[must_use]
pub const fn diagram(_graph: &Value) -> String {
    String::new()
}

/// The page.
#[must_use]
pub const fn html(_graph: &Value) -> String {
    String::new()
}
