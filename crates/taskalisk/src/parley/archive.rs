//! Receipt archiving (flyingrobots/taskalisk#262): when the operator sets
//! [`SETTING`], retention moves the bundles it would delete, each receipt
//! with its run directory of sidecars and captures, to that directory
//! instead of deleting them.

use std::io;
use std::path::{Path, PathBuf};

/// The environment variable that names the archive directory.
pub(super) const SETTING: &str = "TASKALISK_RECEIPT_ARCHIVE";

/// The archive directory the operator configured, when set and not empty.
pub(super) fn setting() -> Option<PathBuf> {
    None
}

/// Why retention keeps every receipt instead of archiving.
#[derive(Debug)]
#[allow(dead_code)] // RED stub; removed with the implementation.
pub(super) enum Refusal {
    /// The path is relative or holds a `..` component.
    NotAbsolute,
    /// The path is the working directory or inside it.
    InsideWorkingDirectory,
    /// The directory cannot be created.
    NotWritable(io::Error),
}

/// Checks the archive path against the working directory and creates it.
pub(super) fn prepare(_archive: &Path, _cwd: &Path) -> Result<(), Refusal> {
    Err(Refusal::NotWritable(io::Error::other("not implemented")))
}

/// Moves the receipt `name` and its run directory from `receipts` to
/// `archive`.
pub(super) fn move_bundle(receipts: &Path, name: &str, archive: &Path) -> io::Result<()> {
    move_bundle_with(receipts, name, archive, &|from, to| {
        std::fs::rename(from, to)
    })
}

fn move_bundle_with(
    _receipts: &Path,
    _name: &str,
    _archive: &Path,
    _rename: &dyn Fn(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    Err(io::Error::other("not implemented"))
}

#[cfg(test)]
mod tests {
    use super::move_bundle_with;
    use std::fs;
    use std::io;
    use std::path::{Path, PathBuf};

    /// A temporary directory holding `receipts/` with one bundle, `r.jsonl`
    /// and `r/1.json`, and an empty `archive/`; removed when dropped.
    struct Bundle(PathBuf);

    impl Bundle {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "taskalisk-archive-unit-{}-{name}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("receipts/r")).expect("receipts");
            fs::create_dir_all(root.join("archive")).expect("archive");
            fs::write(root.join("receipts/r.jsonl"), "receipt\n").expect("receipt");
            fs::write(root.join("receipts/r/1.json"), "sidecar").expect("sidecar");
            Self(root)
        }

        fn receipts(&self) -> PathBuf {
            self.0.join("receipts")
        }

        fn archive(&self) -> PathBuf {
            self.0.join("archive")
        }

        fn in_place(&self) -> bool {
            read(&self.receipts().join("r.jsonl")) == "receipt\n"
                && read(&self.receipts().join("r/1.json")) == "sidecar"
        }

        fn archive_is_empty(&self) -> bool {
            fs::read_dir(self.archive())
                .expect("archive")
                .next()
                .is_none()
        }
    }

    impl Drop for Bundle {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_default()
    }

    fn across_volumes(_: &Path, _: &Path) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::CrossesDevices))
    }

    /// Edge: a move across volumes, where rename fails, copies the bundle
    /// and then removes the source.
    #[test]
    fn a_move_across_volumes_copies_then_removes() {
        let bundle = Bundle::new("volumes");
        move_bundle_with(
            &bundle.receipts(),
            "r.jsonl",
            &bundle.archive(),
            &across_volumes,
        )
        .expect("the bundle moves");
        assert_eq!(read(&bundle.archive().join("r.jsonl")), "receipt\n");
        assert_eq!(read(&bundle.archive().join("r/1.json")), "sidecar");
        assert!(!bundle.receipts().join("r.jsonl").exists());
        assert!(!bundle.receipts().join("r").exists());
    }

    /// Known failure mode: a partial move. The run directory moves, the
    /// receipt cannot; the directory comes back and the archive is left as
    /// it was.
    #[cfg(unix)]
    #[test]
    fn a_partial_move_is_undone() {
        use std::os::unix::fs::PermissionsExt;

        let bundle = Bundle::new("partial");
        let receipt = bundle.receipts().join("r.jsonl");
        // Unreadable, so the copy that follows a failed rename fails too.
        fs::set_permissions(&receipt, fs::Permissions::from_mode(0o000)).expect("chmod");
        let rename = |from: &Path, to: &Path| {
            if from.extension().is_some_and(|x| x == "jsonl") {
                across_volumes(from, to)
            } else {
                fs::rename(from, to)
            }
        };
        let moved = move_bundle_with(&bundle.receipts(), "r.jsonl", &bundle.archive(), &rename);
        fs::set_permissions(&receipt, fs::Permissions::from_mode(0o644)).expect("chmod");
        assert!(moved.is_err(), "the move reports its failure");
        assert!(bundle.in_place(), "the bundle is back in place");
        assert!(bundle.archive_is_empty(), "nothing partial is archived");
    }

    /// An archived bundle of the same name is never overwritten.
    #[test]
    fn an_existing_archive_entry_is_never_overwritten() {
        let bundle = Bundle::new("existing");
        fs::write(bundle.archive().join("r.jsonl"), "earlier").expect("an earlier copy");
        let moved = move_bundle_with(&bundle.receipts(), "r.jsonl", &bundle.archive(), &|a, b| {
            fs::rename(a, b)
        });
        assert_eq!(
            moved.map_err(|e| e.kind()),
            Err(io::ErrorKind::AlreadyExists)
        );
        assert_eq!(read(&bundle.archive().join("r.jsonl")), "earlier");
        assert!(bundle.in_place());
    }

    /// A bundle with no run directory moves alone.
    #[test]
    fn a_receipt_without_a_run_directory_moves_alone() {
        let bundle = Bundle::new("alone");
        fs::remove_dir_all(bundle.receipts().join("r")).expect("no run directory");
        move_bundle_with(&bundle.receipts(), "r.jsonl", &bundle.archive(), &|a, b| {
            fs::rename(a, b)
        })
        .expect("the receipt moves");
        assert_eq!(read(&bundle.archive().join("r.jsonl")), "receipt\n");
        assert!(!bundle.archive().join("r").exists());
    }
}
