//! RS256 GitHub App signing on the operator host.

#![cfg(target_os = "macos")]

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};
use taskalisk::runner::GitHubAppSigner;
use time::OffsetDateTime;

#[test]
fn signs_an_app_assertion_with_a_private_operator_key() {
    let host = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir()
        .expect("private operator directory");
    let target = tempfile::tempdir().expect("task worktree");
    let key = host.path().join("key.pem");
    generate_ephemeral_key(&key);

    let signer = GitHubAppSigner::new("Iv1.fixture", &key, target.path()).expect("operator signer");
    let assertion = signer.assertion().expect("signed assertion");
    let segments: Vec<_> = assertion.split('.').collect();
    assert_eq!(segments.len(), 3);
    let header: Value =
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(segments[0]).expect("header"))
            .expect("JSON header");
    assert_eq!(header, json!({"alg":"RS256","typ":"JWT"}));
    let claims: Value =
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(segments[1]).expect("claims"))
            .expect("JSON claims");
    let now = OffsetDateTime::now_utc().unix_timestamp();
    assert_eq!(claims["iss"], "Iv1.fixture");
    let issued = claims["iat"].as_i64().expect("issuance claim");
    let expires = claims["exp"].as_i64().expect("expiry claim");
    assert!(issued <= now);
    assert!(expires > now && expires <= now + 600);
    assert!(expires - issued <= 360);

    let message = host.path().join("signed-message");
    let public = host.path().join("public.pem");
    let signature = host.path().join("signature");
    fs::write(&message, format!("{}.{}", segments[0], segments[1])).expect("signing input");
    fs::write(
        &signature,
        URL_SAFE_NO_PAD
            .decode(segments[2])
            .expect("signature bytes"),
    )
    .expect("signature fixture");
    assert!(
        Command::new("/usr/bin/openssl")
            .args(["rsa", "-pubout"])
            .arg("-in")
            .arg(&key)
            .arg("-out")
            .arg(&public)
            .stderr(Stdio::null())
            .status()
            .expect("derive verification key")
            .success()
    );
    assert!(
        Command::new("/usr/bin/openssl")
            .args(["dgst", "-sha256", "-verify"])
            .arg(&public)
            .arg("-signature")
            .arg(&signature)
            .arg(&message)
            .output()
            .expect("independent OpenSSL verification")
            .status
            .success()
    );

    fs::set_permissions(&key, fs::Permissions::from_mode(0o644)).expect("expose fixture key");
    let Err(error) = signer.assertion() else {
        panic!("signed using a group-readable key");
    };
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);

    let checkout_key = target.path().join("checkout.pem");
    fs::copy(&key, &checkout_key).expect("checkout fixture key");
    fs::set_permissions(&checkout_key, fs::Permissions::from_mode(0o600))
        .expect("private checkout key mode");
    let Err(error) = GitHubAppSigner::new("Iv1.fixture", &checkout_key, target.path()) else {
        panic!("accepted a repository-controlled key");
    };
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}

fn generate_ephemeral_key(key: &Path) {
    let destination = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(key)
        .expect("test key file");
    fs::set_permissions(key, fs::Permissions::from_mode(0o600)).expect("private test key");
    assert!(
        Command::new("/usr/bin/openssl")
            .args(["genrsa", "2048"])
            .stdout(destination)
            .stderr(Stdio::null())
            .status()
            .expect("generate test key")
            .success()
    );
}
