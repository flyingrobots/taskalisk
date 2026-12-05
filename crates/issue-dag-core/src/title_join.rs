//! How a title joins two things (flyingrobots/taskalisk#48, #226).
//!
//! This module owns the reading of an issue title for the body warning
//! `taskalisk.title-joins`: which joiner it holds and where.

use std::ops::Range;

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
    /// values from 0: the start of an entity that renders it, or the
    /// backslash of an escape.
    pub offset: usize,
}

/// The first join in `title`, or `None` when it joins nothing.
///
/// The title is read as inline Markdown, so `&amp;` is a `&`; the text of a
/// code span is not read, and the span separates words. Outside code it joins at a `;`, at the word `and` (any ASCII
/// case) between two other words, or at a standalone `&` or `+` between two
/// words that each hold a letter or digit. A symbol is standalone when the
/// title as it renders has whitespace on both sides of it, so a symbol inside
/// a word (`R&D`, `C++`, `a+b`) or touching a code span or the text of
/// inline markup (`**A**& B`) does not join; nor does a symbol first or last,
/// or beside another symbol. Of several joins, the first in the title is
/// reported; its offset is where it is written: the start of an entity that
/// renders it, or the backslash of an escape.
#[must_use]
pub fn title_join(title: &str) -> Option<TitleJoin> {
    let rendered = render(title);
    let semicolon = rendered
        .iter()
        .find(|g| g.c == ';')
        .map(|g| (Joiner::Semicolon, g.at));
    let words = words(&rendered);
    let interior = words.windows(3).find_map(|w| {
        let [before, word, after] = w else {
            return None;
        };
        let joiner = match word.text.as_str() {
            "&" => Joiner::Ampersand,
            "+" => Joiner::Plus,
            other if other.eq_ignore_ascii_case("and") => return Some((Joiner::And, word.at)),
            _ => return None,
        };
        let is_word = |w: &Word| w.text.chars().any(char::is_alphanumeric);
        (is_word(before) && is_word(after) && standalone(&rendered, word.index))
            .then_some((joiner, word.at))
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

/// What a rendered character stands for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Text of the title, including the whitespace it renders.
    Text,
    /// A line break or the end of a block: whitespace.
    Break,
    /// The end of inline markup such as emphasis or a link: it renders no
    /// text, so it neither separates nor touches.
    Markup,
    /// A code span: it renders text this check does not read.
    Code,
}

/// One character of rendered text. Every kind but `Text` is a space, so
/// words split at markup and code as they always have.
struct Glyph {
    c: char,
    /// The byte offset in the source where it is written.
    at: usize,
    kind: Kind,
}

/// The rendered text of inline Markdown, each character with the byte
/// offset in `markdown` where it is written. A code span, a line break and
/// the end of markup or a block are a space; a code block and HTML add
/// nothing.
fn render(markdown: &str) -> Vec<Glyph> {
    let mut out = Vec::new();
    let mut in_code = false;
    for (event, range) in Parser::new(markdown).into_offset_iter() {
        let kind = match event {
            Event::Start(Tag::CodeBlock(_)) => {
                in_code = true;
                continue;
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code = false;
                continue;
            }
            Event::Text(text) if !in_code => {
                out.extend(text_glyphs(markdown, &text, range));
                continue;
            }
            Event::Code(_) => Kind::Code,
            Event::End(
                TagEnd::Emphasis
                | TagEnd::Strong
                | TagEnd::Strikethrough
                | TagEnd::Superscript
                | TagEnd::Subscript
                | TagEnd::Link
                | TagEnd::Image,
            ) => Kind::Markup,
            Event::SoftBreak | Event::HardBreak | Event::End(_) => Kind::Break,
            _ => continue,
        };
        out.push(Glyph {
            c: ' ',
            at: range.start,
            kind,
        });
    }
    out
}

/// The glyphs of one text event. Text written as it renders maps character
/// by character, and an escaped character to its backslash; an entity maps
/// to where it starts.
fn text_glyphs(markdown: &str, text: &str, range: Range<usize>) -> Vec<Glyph> {
    let literal = markdown.get(range.clone()) == Some(text);
    // Text that starts just after a backslash starts at an escaped
    // character: an escaped backslash renders as text from its second byte,
    // so it carries on in the same event.
    let escaped = markdown
        .get(..range.start)
        .is_some_and(|head| head.ends_with('\\'));
    text.char_indices()
        .map(|(i, c)| {
            let at = match (literal, i) {
                (true, 0) if escaped && c.is_ascii_punctuation() => range.start.saturating_sub(1),
                (true, _) => range.start.saturating_add(i),
                (false, _) => range.start,
            };
            Glyph {
                c,
                at,
                kind: Kind::Text,
            }
        })
        .collect()
}

/// Whether the glyph at `index` has whitespace on both sides as the title
/// renders. Markup renders nothing and is looked through; a code span
/// renders text and touches.
fn standalone(rendered: &[Glyph], index: usize) -> bool {
    let visible = |g: &&Glyph| g.kind != Kind::Markup;
    let spaced = |g: Option<&Glyph>| g.is_some_and(|g| g.kind != Kind::Code && g.c.is_whitespace());
    let before = rendered
        .get(..index)
        .and_then(|h| h.iter().rev().find(visible));
    let after = rendered
        .get(index.saturating_add(1)..)
        .and_then(|t| t.iter().find(visible));
    spaced(before) && spaced(after)
}

/// A whitespace-separated word of rendered text.
struct Word {
    text: String,
    /// The source offset of its first character.
    at: usize,
    /// The index of its first character in the rendered text.
    index: usize,
}

/// The whitespace-separated words of rendered text.
fn words(rendered: &[Glyph]) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    let mut open = false;
    for (index, g) in rendered.iter().enumerate() {
        if g.c.is_whitespace() {
            open = false;
        } else if let (true, Some(word)) = (open, words.last_mut()) {
            word.text.push(g.c);
        } else {
            words.push(Word {
                text: g.c.to_string(),
                at: g.at,
                index,
            });
            open = true;
        }
    }
    words
}
