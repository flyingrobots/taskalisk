//! Operator-owned loopback listener and client configuration for one model session.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

/// A reserved IPv4 loopback listener and local bearer for a Codex model service.
///
/// The model service must authenticate requests using this bearer before it
/// performs upstream work. Any upstream credential stays in the host service.
pub struct CodexModelEndpoint {
    listener: TcpListener,
    port: u16,
    token: String,
    model: Option<String>,
}

impl CodexModelEndpoint {
    pub(super) const TOKEN_ENVIRONMENT: &str = "TASKALISK_MODEL_TOKEN";

    /// Reserve an ephemeral loopback listener and generate a local bearer.
    /// # Errors
    /// Returns an error if binding or obtaining system randomness fails.
    pub fn bind() -> io::Result<Self> {
        Self::bind_for_model(None)
    }

    pub(super) fn bind_for_model(model: Option<&str>) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?.port();
        let mut entropy = [0; 32];
        getrandom::fill(&mut entropy)
            .map_err(|_| io::Error::other("could not generate model session credentials"))?;
        Ok(Self {
            listener,
            port,
            token: URL_SAFE_NO_PAD.encode(entropy),
            model: model.map(str::to_owned),
        })
    }

    /// Return the listener for the host-side model service.
    #[must_use]
    pub const fn listener(&self) -> &TcpListener {
        &self.listener
    }

    /// The sole TCP port admitted to the sandbox.
    #[must_use]
    pub const fn port(&self) -> u16 {
        self.port
    }

    /// The local session bearer expected by the host model service.
    #[must_use]
    pub fn token(&self) -> &str {
        &self.token
    }

    pub(super) fn configure(&self, home: &Path) -> io::Result<()> {
        let mut config = OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(home.join("config.toml"))?;
        if let Some(model) = &self.model {
            let quoted = serde_json::to_string(model).map_err(io::Error::other)?;
            writeln!(config, "model = {quoted}")?;
        }
        write!(
            config,
            concat!(
                "model_provider = \"taskalisk-local\"\n",
                "web_search = \"disabled\"\n\n",
                "[model_providers.taskalisk-local]\n",
                "name = \"Taskalisk local model endpoint\"\n",
                "base_url = \"http://127.0.0.1:{}/v1\"\n",
                "env_key = \"{}\"\n",
                "wire_api = \"responses\"\n",
                "requires_openai_auth = false\n",
                "supports_websockets = false\n",
            ),
            self.port,
            Self::TOKEN_ENVIRONMENT,
        )
    }
}
