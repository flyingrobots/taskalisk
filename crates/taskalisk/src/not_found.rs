//! This module owns what the binary says about a reference that resolves
//! to nothing, for the recorded cause (profile rules D11 to D13): the
//! problem of the `issue.not_found` error that `plan`, a replay and `edit`
//! print, and the message of `doctor`'s cause finding.
//!
//! GitHub answers a repository the token cannot see as one that does not
//! exist (bundle rule OB17), so every text about a repository that was not
//! found says so (flyingrobots/taskalisk#51). The sentence is written once,
//! here.

use issue_dag_core::{Cause, NotFound, Repo};

/// The caveat every text about a repository that was not found carries.
/// A macro, so that `concat!` can put it in a string literal.
macro_rules! private_looks_the_same {
    () => {
        "a private repository the token cannot see looks the same"
    };
}

/// The problem of an `issue.not_found` error: the cause's reference, then
/// the part of it that was not found.
pub fn problem(cause: &Cause) -> String {
    let reference = &cause.reference;
    let repo = Repo::of(reference);
    match cause.not_found {
        NotFound::Owner => format!(
            "{reference}: no account named {} was found",
            reference.owner()
        ),
        NotFound::Repository => format!(
            concat!(
                "{}: the repository {} was not found; ",
                private_looks_the_same!()
            ),
            reference, repo
        ),
        NotFound::Number => format!(
            "{reference}: {repo} has no issue or pull request numbered {} that the token can see",
            reference.number()
        ),
    }
}

/// The message of `doctor`'s cause finding. It names no reference: the
/// finding's subject does.
pub const fn finding_message(not_found: NotFound) -> &'static str {
    match not_found {
        NotFound::Owner => {
            "a reference resolves to nothing: no account has its owner's login (profile rule D11); the run is incomplete"
        }
        NotFound::Repository => concat!(
            "a reference resolves to nothing: its owner has no repository of that name that the token can see; ",
            private_looks_the_same!(),
            " (profile rule D12); the run is incomplete"
        ),
        NotFound::Number => {
            "a reference resolves to nothing: its repository has no issue or pull request of that number that the token can see (profile rule D13); the run is incomplete"
        }
    }
}
