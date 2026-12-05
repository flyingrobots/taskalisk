//! Title joins as the title renders (flyingrobots/taskalisk#226): a `&` or
//! `+` joins only when the rendered title has whitespace on both sides of it,
//! and a join's offset is where it is written, an escape's at its backslash.

use issue_dag_core::{Joiner, TitleJoin, title_join};

/// A symbol glued to inline markup touches a word, as `A& B` does.
#[test]
fn a_symbol_glued_to_inline_markup_does_not_join() {
    for title in [
        "A& B",
        "**A**& B",
        "Fix *foo*+ bar",
        "[A](u)+ B",
        "Fix `x`+ B",
        "Fix +`x` B",
        "Fix `x`&amp; B",
    ] {
        assert_eq!(title_join(title), None, "{title}");
    }
}

/// Oracle: the offsets are counted by hand in the titles as written.
#[test]
fn a_symbol_spaced_from_inline_markup_joins() {
    let join = |joiner, offset| Some(TitleJoin { joiner, offset });
    for (title, want) in [
        ("**A** & B", join(Joiner::Ampersand, 6)),
        ("Fix *foo* + bar", join(Joiner::Plus, 10)),
        ("[A](u) + B", join(Joiner::Plus, 7)),
        ("Fix `x` + B", join(Joiner::Plus, 8)),
        ("Fix + `x` B", join(Joiner::Plus, 4)),
        // Emphasis on the symbol itself adds no text: it renders `A + B`.
        ("*A* *+* B", join(Joiner::Plus, 5)),
    ] {
        assert_eq!(title_join(title), want, "{title}");
    }
}

/// Oracle: the offsets are counted by hand. An escape starts at its
/// backslash; an escaped backslash is no escape of what follows it.
#[test]
fn an_escaped_joiner_is_reported_at_its_backslash() {
    let join = |joiner, offset| Some(TitleJoin { joiner, offset });
    for (title, want) in [
        ("A \\& B", join(Joiner::Ampersand, 2)),
        ("A \\+ B", join(Joiner::Plus, 2)),
        ("A \\; B", join(Joiner::Semicolon, 2)),
        ("A\\\\ \\& B", join(Joiner::Ampersand, 4)),
        // `\\;` is an escaped backslash, then a `;` written where it is.
        ("A\\\\; B", join(Joiner::Semicolon, 3)),
        // `\\&` renders `\&`: the `&` touches the backslash.
        ("A \\\\& B", None),
    ] {
        assert_eq!(title_join(title), want, "{title}");
    }
}
