//! Operator settings and bounded process launch for the task executor.

#[cfg(target_os = "macos")]
mod broker_data;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod containment;
#[cfg(target_os = "macos")]
mod github_egress;
#[cfg(target_os = "macos")]
mod github_issuer;
#[cfg(target_os = "macos")]
mod github_signer;
#[cfg(target_os = "macos")]
mod github_writer;
#[cfg(target_os = "macos")]
mod host_broker;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod invocation;
#[cfg(target_os = "macos")]
mod model_endpoint;
#[cfg(target_os = "macos")]
mod model_relay;
#[cfg(all(target_os = "macos", test))]
mod model_relay_tests;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod process;
#[cfg(unix)]
mod prompt;
#[cfg(target_os = "macos")]
mod scoped_github;
#[cfg(target_os = "macos")]
mod seatbelt;
mod settings;
mod slots;
#[cfg(target_os = "macos")]
mod unix_broker;

#[cfg(target_os = "macos")]
pub use broker_data::{
    ProgressSubmissionError, UnixBrokerIssueService, post_broker_progress, read_broker_issue,
};
#[cfg(target_os = "macos")]
pub use github_issuer::{
    GitHubIssueCredential, GitHubIssueCredentialIssuer, IssuanceOutcome, issuance_outcome,
};
#[cfg(target_os = "macos")]
pub use github_signer::GitHubAppSigner;
#[cfg(target_os = "macos")]
pub(crate) use github_writer::valid_commit;
#[cfg(target_os = "macos")]
pub use github_writer::{GitHubWriteCredential, ScopedGitHubDraftWriter};
#[cfg(target_os = "macos")]
pub use host_broker::{
    ConfiguredGitHubBroker, GitHubProgressApproval, GitHubScopeAuthority, HostGitHubIssueBroker,
    LegacyGitHubAccess, PublishedProgress,
};
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use invocation::{
    AgentOutcome, AgentRun, AgentRunner, AgentSandbox, AgentTarget, RunError, SandboxCommand,
    SandboxOperation,
};
#[cfg(target_os = "macos")]
pub use model_endpoint::CodexModelEndpoint;
#[cfg(target_os = "macos")]
pub use model_relay::CodexResponsesRelay;
#[cfg(unix)]
pub use prompt::PromptFile;
#[cfg(target_os = "macos")]
pub use scoped_github::ScopedGitHubIssueReader;
#[cfg(target_os = "macos")]
pub use seatbelt::{SeatbeltBroker, SeatbeltGrant, SeatbeltSandbox};
pub use settings::{
    AgentSettings, DEFAULT_BUILD_OUTPUT, DiskSettings, GitHubBrokerSettings, OperatorSettings,
    SeatbeltSettings, SettingsError, load_operator_settings,
};
pub use slots::{AgentSlot, AgentSlots};
#[cfg(target_os = "macos")]
pub use unix_broker::{
    BROKER_FRAME_LIMIT, UnixBrokerTarget, UnixSeatbeltBroker, UnixSeatbeltBrokerProvider,
    UnixSeatbeltBrokerService,
};
