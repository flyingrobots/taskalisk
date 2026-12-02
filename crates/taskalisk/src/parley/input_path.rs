//! Receipt names that must survive while an explicit input path is read.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

/// Protect each receipt encountered along the named path and every symlink
/// hop. Canonicalizing only the final path loses intermediate sidecars.
pub(super) fn receipts(input: &Path, directory: &Path) -> Option<BTreeSet<OsString>> {
    let physical = directory.canonicalize().ok()?;
    let mut protected = BTreeSet::new();
    let mut pending = input.to_path_buf();
    for _ in 0..64 {
        match next_link(&pending, directory, &physical, &mut protected).ok()? {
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
    directory: &Path,
    physical: &Path,
    protected: &mut BTreeSet<OsString>,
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
        if let Ok(inside) = prefix
            .strip_prefix(directory)
            .or_else(|_| prefix.strip_prefix(physical))
            && let Some(Component::Normal(receipt)) = inside.components().next()
        {
            protected.insert(receipt.to_os_string());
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
