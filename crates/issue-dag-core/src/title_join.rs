//! How a title joins two things (flyingrobots/taskalisk#48, #226).
//!
//! This module owns the reading of an issue title for the body warning
//! `taskalisk.title-joins`: which joiner it holds and where.

/// What joins two things in a title.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Joiner {
    /// The word `and`, in any ASCII case.
    And,
    /// A semicolon.
    Semicolon,
    /// A standalone `&`.
    Ampersand,
    /// A standalone `+`.
    Plus,
}

impl Joiner {
    /// The joiner as a finding's detail names it: `and`, `;`, `&` or `+`.
    /// It never copies title text, so `AND` is `and`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::And => "and",
            Self::Semicolon => ";",
            Self::Ampersand => "&",
            Self::Plus => "+",
        }
    }
}

/// The first join in a title: its joiner, and where it starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitleJoin {
    /// What joins.
    pub joiner: Joiner,
    /// Where the joiner starts in the title as given, in Unicode scalar
    /// values from 0.
    pub offset: usize,
}

/// The first join in `title`, or `None` when it joins nothing.
#[must_use]
pub fn title_join(title: &str) -> Option<TitleJoin> {
    let _ = title;
    None
}
