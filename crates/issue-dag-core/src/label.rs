//! Labels of violations and warnings (format rule V12).

use core::fmt;

/// Declares [`Label`], its text, its list [`ALL`] and the count
/// [`VARIANTS`] from one list, so a variant cannot exist without its entry.
/// The list is written in the order of the labels' text, which is the
/// derived [`Ord`].
macro_rules! labels {
    ($($(#[doc = $doc:literal])* $name:ident,)+) => {
        /// The label of a violation or a warning, as format rule V12 assigns it.
        ///
        /// Every label is the label of a normative statement of the specification;
        /// [`Label::as_str`] gives it as written there.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Label {
            $($(#[doc = $doc])* $name,)+
        }

        impl Label {
            /// The label as the specification writes it, such as `"V5"`.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$name => stringify!($name),)+
                }
            }
        }

        /// The number of labels.
        pub const VARIANTS: usize = [$(stringify!($name)),+].len();

        /// Every label, once each, in declaration order.
        pub const ALL: [Label; VARIANTS] = [$(Label::$name),+];
    };
}

labels! {
    /// C4: a line break the carrier does not allow.
    C4,
    /// C6: a line that is not an entry line.
    C6,
    /// C7: a duplicate key.
    C7,
    /// C8: a list value that does not end with `]`.
    C8,
    /// L1: a string that is not a reference.
    L1,
    /// L2: a resource key that is empty.
    L2,
    /// L3: an item that is not a meter claim.
    L3,
    /// L4: an integer out of bounds.
    L4,
    /// L5: a version-four resource key contains a backtick.
    L5,
    /// P3: a `.dag` that names another format version.
    P3,
    /// V1: an absent or malformed `.dag`.
    V1,
    /// V10: the advisory on `.size_hours` above 8. A warning, never a violation.
    V10,
    /// V13: a version-three deferral reason is blank or is not a string.
    V13,
    /// V2: an unknown format key.
    V2,
    /// V3: an absent `.id`, or one that is not a string.
    V3,
    /// V4: an absent or wrong `.kind`.
    V4,
    /// V5: a task's keys.
    V5,
    /// V6: a container's keys.
    V6,
    /// V7: a self reference.
    V7,
    /// V8: an optional key.
    V8,
    /// X1: a `.id` that is not the address of the issue (profile rule X1).
    X1,
}

impl fmt::Display for Label {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::VARIANTS;
    use crate::LABELS;

    /// LABELS is declared with the enum: one entry per variant, each once
    /// (consecutive duplicates suffice: the next test proves it sorted).
    #[test]
    fn labels_has_one_entry_per_variant() {
        assert_eq!(LABELS.len(), VARIANTS);
        let mut distinct = LABELS.to_vec();
        distinct.dedup();
        assert_eq!(distinct.len(), VARIANTS);
    }

    /// A set of labels iterates in the ascending order corpus rule CC5 writes
    /// them in: the order of their text, so `V10` comes before `V2`. LABELS
    /// is in that order.
    #[test]
    fn labels_order_as_their_text() {
        let mut by_ord = LABELS;
        by_ord.sort_unstable();
        let mut by_text = LABELS;
        by_text.sort_unstable_by_key(|l| l.as_str());
        assert_eq!(by_ord, by_text);
        assert_eq!(by_ord, LABELS);
    }

    #[test]
    fn texts_are_the_variant_names() {
        for label in LABELS {
            assert_eq!(label.as_str(), format!("{label:?}"));
        }
    }
}
