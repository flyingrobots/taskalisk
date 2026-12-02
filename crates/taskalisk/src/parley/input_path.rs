//! Receipt names that must survive while an explicit input path is read.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

/// Receipt entry identities. Keep files and directories separate even when
/// their names are alternate spellings of the same path.
#[derive(Default)]
pub(super) struct Receipts(BTreeSet<(u64, u64)>);

impl Receipts {
    pub(super) fn contains(&self, path: &Path) -> bool {
        !self.0.is_empty() && identity(path).is_some_and(|id| self.0.contains(&id))
    }
}

#[cfg(unix)]
fn identity(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;

    let entry = path.symlink_metadata().ok()?;
    Some((entry.dev(), entry.ino()))
}

#[cfg(not(unix))]
const fn identity(_path: &Path) -> Option<(u64, u64)> {
    // Where this implementation cannot match aliases by identity, defer
    // retention for explicit input runs.
    None
}

/// Protect each receipt encountered along the named path and every symlink
/// hop. Canonicalizing only the final path loses intermediate sidecars.
pub(super) fn receipts(input: &Path, directory: &Path) -> Option<Receipts> {
    let directory = identity(&directory.canonicalize().ok()?)?;
    let mut protected = Receipts::default();
    let mut pending = input.to_path_buf();
    for _ in 0..64 {
        match next_link(&pending, directory, &mut protected).ok()? {
            Some(target) => pending = target,
            None => return Some(protected),
        }
    }
    None
}

/// Traces one path up to its first symlink, collecting receipt components
/// before following it. Relative targets start from the link's parent.
fn next_link(
    path: &Path,
    directory: (u64, u64),
    protected: &mut Receipts,
) -> io::Result<Option<PathBuf>> {
    let mut prefix = PathBuf::new();
    let mut components = path.components();
    while let Some(component) = components.next() {
        match component {
            Component::ParentDir => {
                prefix.pop();
            }
            Component::CurDir => {}
            _ => prefix.push(component),
        }
        // Compare filesystem identity instead of spelling. On a disk that
        // folds case, even the input's ancestor directories can be aliases.
        if prefix.parent().and_then(identity) == Some(directory) {
            let id = identity(&prefix).ok_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, "receipt input entry disappeared")
            })?;
            protected.0.insert(id);
        }
        if !matches!(component, Component::Normal(_)) {
            continue;
        }
        match fs::read_link(&prefix) {
            Ok(target) => {
                prefix.pop();
                return Ok(Some(prefix.join(target).join(components.as_path())));
            }
            Err(error) if error.kind() == io::ErrorKind::InvalidInput => {}
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}
