//! Signs short-lived GitHub App assertions using an operator-owned RSA key.

use std::fs::File;
use std::io::{self, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rustix::fs::{Mode, OFlags, open};
use rustix::process::geteuid;
use serde_json::json;
use time::OffsetDateTime;

use super::AgentOutcome;
use super::process::capture;
use super::settings::path_within;
use super::unix_broker::refused;

const KEY_SIZE_LIMIT: u64 = 16 * 1024;
const SIGNATURE_SIZE_LIMIT: usize = 16 * 1024;
const JWT_HEADER: &[u8] = br#"{"alg":"RS256","typ":"JWT"}"#;

/// Signs assertions on the host using the operator's private GitHub App key.
/// The key stays outside the task worktree and enters OpenSSL on its input descriptor.
pub struct GitHubAppSigner {
    client_id: String,
    key: PathBuf,
}

impl GitHubAppSigner {
    /// Select an App client ID and an operator key in a private directory.
    /// # Errors
    /// Refuses invalid IDs, relative paths, a key in the task worktree, and a key
    /// whose owner, access mode, link count or type cannot be verified.
    pub fn new(client_id: &str, key: &Path, worktree: &Path) -> io::Result<Self> {
        if client_id.is_empty()
            || !client_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.')
            || !key.is_absolute()
        {
            return Err(refused(
                "GitHub App signing requires an operator key and client ID",
            ));
        }
        let signer = Self {
            client_id: client_id.to_owned(),
            key: key.canonicalize()?,
        };
        signer.verify_worktree(&worktree.canonicalize()?)?;
        signer.open_key()?;
        Ok(signer)
    }

    pub(super) fn verify_worktree(&self, worktree: &Path) -> io::Result<()> {
        if path_within(&self.key, worktree)? {
            return Err(refused(
                "GitHub App signing key must be outside the task worktree",
            ));
        }
        Ok(())
    }

    /// Create a fresh RS256 assertion for the GitHub App API.
    /// # Errors
    /// Refuses a key whose access changed and a signing failure.
    pub fn assertion(&self) -> io::Result<String> {
        self.assertion_until(&|| false)
    }

    pub(super) fn assertion_until(&self, cancelled: &dyn Fn() -> bool) -> io::Result<String> {
        let key = self.open_key()?;
        let now = OffsetDateTime::now_utc().unix_timestamp();
        let claims = json!({"iat": now - 60, "exp": now + 300, "iss": self.client_id});
        let header = URL_SAFE_NO_PAD.encode(JWT_HEADER);
        let claims = URL_SAFE_NO_PAD.encode(claims.to_string());
        let message = format!("{header}.{claims}");

        let mut input = tempfile::NamedTempFile::new_in(self.key_directory()?)?;
        input.write_all(message.as_bytes())?;
        let mut command = Command::new("/usr/bin/openssl");
        command
            .args([
                "dgst",
                "-sha256",
                "-sigopt",
                "rsa_padding_mode:pkcs1",
                "-sign",
                "/dev/stdin",
                "-passin",
                "pass:",
            ])
            .arg(input.path())
            .env_clear()
            .current_dir("/")
            .stdin(key)
            .stderr(Stdio::null());
        let (outcome, output) = capture(
            &mut command,
            None,
            SIGNATURE_SIZE_LIMIT,
            Duration::from_secs(2),
            cancelled,
        )?;
        if !matches!(outcome, AgentOutcome::Exited(status) if status.success()) || output.is_empty()
        {
            return Err(io::Error::other("could not sign a GitHub App assertion"));
        }
        let signature = URL_SAFE_NO_PAD.encode(output);
        Ok(format!("{message}.{signature}"))
    }

    fn key_directory(&self) -> io::Result<&Path> {
        self.key
            .parent()
            .ok_or_else(|| refused("GitHub App signing key has no parent directory"))
    }

    fn open_key(&self) -> io::Result<File> {
        let uid = geteuid().as_raw();
        let parent = self.key_directory()?.symlink_metadata()?;
        if !parent.is_dir() || parent.uid() != uid || parent.mode() & 0o077 != 0 {
            return Err(refused(
                "GitHub App signing requires a private operator directory",
            ));
        }
        let descriptor = open(
            &self.key,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )?;
        let key = File::from(descriptor);
        let metadata = key.metadata()?;
        if !metadata.is_file()
            || metadata.uid() != uid
            || metadata.mode() & 0o077 != 0
            || metadata.nlink() != 1
            || metadata.len() > KEY_SIZE_LIMIT
        {
            return Err(refused(
                "GitHub App signing requires a private operator key file",
            ));
        }
        Ok(key)
    }
}
