//! How a title joins two things (flyingrobots/taskalisk#48, #226).
//!
//! This module owns the reading of an issue title for the body warning
//! `taskalisk.title-joins`: which joiner it holds and where.

use pulldown_cmark::{Event, Parser, Tag, TagEnd};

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
///
/// The title is read as inline Markdown, so `&amp;` is a `&` and a code span
/// is a space. Outside code it joins at a `;`, at the word `and` (any ASCII
/// case) between two other words, or at a standalone `&` or `+` between two
/// words that each hold a letter or digit. A symbol inside a word (`R&D`,
/// `C++`, `a+b`), first or last, or beside another symbol does not join.
/// Of several joins, the first in the title is reported; its offset is
/// where it is written, the start of an entity or escape that renders it.
#[must_use]
pub fn title_join(title: &str) -> Option<TitleJoin> {
    let rendered = render(title);
    let semicolon = rendered
        .iter()
        .find(|(c, _)| *c == ';')
        .map(|(_, at)| (Joiner::Semicolon, *at));
    let words = words(&rendered);
    let interior = words.windows(3).find_map(|w| {
        let [before, (word, at), after] = w else {
            return None;
        };
        let joiner = match word.as_str() {
            "&" => Joiner::Ampersand,
            "+" => Joiner::Plus,
            other if other.eq_ignore_ascii_case("and") => return Some((Joiner::And, *at)),
            _ => return None,
        };
        let is_word = |(text, _): &(String, usize)| text.chars().any(char::is_alphanumeric);
        (is_word(before) && is_word(after)).then_some((joiner, *at))
    });
    [semicolon, interior]
        .into_iter()
        .flatten()
        .min_by_key(|(_, at)| *at)
        .map(|(joiner, at)| TitleJoin {
            joiner,
            offset: title.get(..at).map_or(0, |head| head.chars().count()),
        })
}

/// The rendered text of inline Markdown, each character with the byte
/// offset in `markdown` where it is written. A code span, a line break and
/// the end of a block are a space; a code block and HTML add nothing.
fn render(markdown: &str) -> Vec<(char, usize)> {
    let mut out = Vec::new();
    let mut in_code = false;
    for (event, range) in Parser::new(markdown).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(_)) => in_code = true,
            Event::End(TagEnd::CodeBlock) => in_code = false,
            Event::Text(text) if !in_code => {
                // Text written as it renders maps character by character;
                // an entity or escape maps to where it starts.
                let literal = markdown.get(range.clone()) == Some(&*text);
                out.extend(text.char_indices().map(|(i, c)| {
                    let at = if literal {
                        range.start + i
                    } else {
                        range.start
                    };
                    (c, at)
                }));
            }
            Event::Code(_) | Event::SoftBreak | Event::HardBreak | Event::End(_) => {
                out.push((' ', range.start));
            }
            _ => {}
        }
    }
    out
}

/// The whitespace-separated words of rendered text, each with the offset of
/// its first character.
fn words(rendered: &[(char, usize)]) -> Vec<(String, usize)> {
    let mut words: Vec<(String, usize)> = Vec::new();
    let mut open = false;
    for &(c, at) in rendered {
        if c.is_whitespace() {
            open = false;
        } else if let (true, Some((word, _))) = (open, words.last_mut()) {
            word.push(c);
        } else {
            words.push((c.to_string(), at));
            open = true;
        }
    }
    words
}
