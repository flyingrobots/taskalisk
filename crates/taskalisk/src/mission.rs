//! Mission manifests (flyingrobots/taskalisk#391). Not implemented yet.

/// A parsed mission manifest.
pub struct Manifest {
    mission: String,
}

impl Manifest {
    /// The mission ID.
    #[must_use]
    pub fn mission(&self) -> &str {
        &self.mission
    }
}

/// Parses a manifest.
///
/// # Errors
///
/// Always, for now.
pub fn parse_manifest(_bytes: &[u8]) -> Result<Manifest, Vec<String>> {
    Err(vec!["not implemented".to_owned()])
}
