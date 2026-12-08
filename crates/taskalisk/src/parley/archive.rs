//! Receipt archiving (flyingrobots/taskalisk#262): when the operator sets
//! [`SETTING`], retention moves the bundles it would delete, each receipt
//! with its run directory of sidecars and captures, to that directory
//! instead of deleting them.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

/// The environment variable that names the archive directory.
pub(super) const SETTING: &str = "TASKALISK_RECEIPT_ARCHIVE";

/// The archive directory the operator configured, when set and not empty.
pub(super) fn setting() -> Option<PathBuf> {
    std::env::var_os(SETTING)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Why retention keeps every receipt instead of archiving.
#[derive(Debug)]
pub(super) enum Refusal {
    /// The path is relative or holds a `..` component.
    NotAbsolute,
    /// The path is the working directory or inside it.
    InsideWorkingDirectory,
    /// The directory cannot be created.
    NotWritable(io::Error),
}

/// Checks the archive path against the working directory, then creates it.
/// Nothing is created for a path that is refused.
pub(super) fn prepare(archive: &Path, cwd: &Path) -> Result<(), Refusal> {
    if !archive.is_absolute() || archive.components().any(|c| c == Component::ParentDir) {
        return Err(Refusal::NotAbsolute);
    }
    let cwd = cwd.canonicalize().map_err(Refusal::NotWritable)?;
    if resolved(archive).is_some_and(|archive| archive.starts_with(&cwd)) {
        return Err(Refusal::InsideWorkingDirectory);
    }
    fs::create_dir_all(archive).map_err(Refusal::NotWritable)?;
    // Judge the created directory too: a symlink on its path may lead back.
    let created = archive.canonicalize().map_err(Refusal::NotWritable)?;
    if created.starts_with(&cwd) {
        return Err(Refusal::InsideWorkingDirectory);
    }
    Ok(())
}

/// `path` with its longest existing ancestor resolved through symlinks;
/// `None` when no ancestor resolves.
fn resolved(path: &Path) -> Option<PathBuf> {
    let mut existing = path;
    let mut rest = Vec::new();
    loop {
        if let Ok(real) = existing.canonicalize() {
            return Some(rest.iter().rev().fold(real, |acc, name| acc.join(name)));
        }
        rest.push(existing.file_name()?);
        existing = existing.parent()?;
    }
}

/// Moves the receipt `name` and its run directory from `receipts` to
/// `archive`.
pub(super) fn move_bundle(receipts: &Path, name: &str, archive: &Path) -> io::Result<()> {
    move_bundle_with(receipts, name, archive, &|from, to| fs::rename(from, to))
}

/// [`move_bundle`] with the rename it tries first. The run directory moves
/// first and comes back when the receipt cannot follow, so a failure leaves
/// the bundle where it was. An archive entry is never overwritten.
fn move_bundle_with(
    receipts: &Path,
    name: &str,
    archive: &Path,
    rename: &dyn Fn(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    let stem = name.trim_end_matches(".jsonl");
    let (file, dir) = (receipts.join(name), receipts.join(stem));
    let (file_to, dir_to) = (archive.join(name), archive.join(stem));
    if exists(&file_to) || exists(&dir_to) {
        return Err(already_archived());
    }
    let has_dir = dir.symlink_metadata().is_ok_and(|m| m.is_dir());
    if has_dir {
        move_path(&dir, &dir_to, rename)?;
    }
    if let Err(error) = move_path(&file, &file_to, rename) {
        if has_dir {
            move_path(&dir_to, &dir, rename).map_err(|back| {
                io::Error::other(format!(
                    "{error}; the run directory could not be moved back from the archive: {back}"
                ))
            })?;
        }
        return Err(error);
    }
    Ok(())
}

fn exists(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn already_archived() -> io::Error {
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        "the archive already holds a bundle of this name",
    )
}

/// Renames `from` to `to`, which must not exist, or, when the rename fails
/// (as it does across volumes), copies it and then removes `from`. A failed
/// copy removes what it wrote and leaves `from` alone.
fn move_path(
    from: &Path,
    to: &Path,
    rename: &dyn Fn(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    if exists(to) {
        return Err(already_archived());
    }
    if rename(from, to).is_ok() {
        return Ok(());
    }
    if let Err(error) = copy_tree(from, to) {
        let _ = remove_tree(to);
        return Err(error);
    }
    if let Err(error) = remove_tree(from) {
        // A file still in place keeps its only copy there. A directory may
        // be partly gone, so the whole copy in the archive is kept.
        if from.symlink_metadata().is_ok_and(|m| m.is_file()) {
            let _ = remove_tree(to);
            return Err(error);
        }
    }
    Ok(())
}

/// Copies a regular file, or a directory of them, to `to`, which must not
/// exist, keeping each file's modification time. A symlink is refused,
/// never followed.
fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    let meta = from.symlink_metadata()?;
    if meta.is_dir() {
        fs::create_dir(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy_tree(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }
    if !meta.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a receipt bundle holds something other than files and directories",
        ));
    }
    let mut source = fs::File::open(from)?;
    let mut target = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(to)?;
    io::copy(&mut source, &mut target)?;
    target.sync_all()?;
    target.set_modified(meta.modified()?)
}

fn remove_tree(path: &Path) -> io::Result<()> {
    if path.symlink_metadata()?.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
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
