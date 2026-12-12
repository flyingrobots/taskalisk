//! `taskalisk mission pin` and `taskalisk mission show`: a pinned,
//! immutable mission manifest (flyingrobots/taskalisk#391).
//!
//! A mission manifest ([`manifest`], `taskalisk.mission_manifest` 1.0.0)
//! names a mission's outcome, its executing identity, the baseline plan
//! digest, the authorized tasks, the acceptance witnesses and the
//! authority flags, each `false` unless set. Authority must come from a
//! document the executing agent cannot edit, so:
//!
//! - `pin` takes the file only at the digest the owner approved
//!   (`--approve`), checks it strictly, and refuses unless the pinning
//!   identity (`gh api user`) is a `--trust-owner` and is not the executor
//!   of this manifest or of any manifest pinned for the mission before;
//! - a pin is a commit on `refs/taskalisk/missions/<mission>` in a store
//!   outside the executing agent's write scope ([`store`]); an amendment is
//!   a new pin on top, so every earlier manifest stays readable by digest;
//! - `show` reads the current pin, or any earlier one with `--digest`,
//!   after checking the whole chain.
//!
//! A manifest's text is data: it is stored and returned as written and
//! never run or followed. Nothing reads a manifest for dispatch yet.

pub mod manifest;
pub mod store;

use std::io::Write;
use std::path::{Path, PathBuf};

use issue_dag_core::{ForgeWrite, Observed, Repo};
use issue_dag_gh::GhForge;
use serde_json::{Value, json};

use crate::cli::{self, SECRETS, TOOL, VERSION};
use crate::human;
use crate::parley::{self, Run, Start, StartupFailure, schema_ref, schemas};

pub use manifest::{Authority, Manifest};

pub const COMMAND: &str = "mission";
const PIN: (&str, &str) = ("taskalisk.mission_pin", "1.0.0");
const MISSION: (&str, &str) = ("taskalisk.mission", "1.0.0");
const MANIFEST: (&str, &str) = (manifest::SCHEMA_ID, manifest::SCHEMA_VERSION);
const DESCRIBED: [((&str, &str), &str); 5] = [
    (
        PIN,
        include_str!("../../../skills/taskalisk/schemas/taskalisk.mission_pin.schema.json"),
    ),
    (
        MISSION,
        include_str!("../../../skills/taskalisk/schemas/taskalisk.mission.schema.json"),
    ),
    (
        MANIFEST,
        include_str!("../../../skills/taskalisk/schemas/taskalisk.mission_manifest.schema.json"),
    ),
    (
        schemas::ERROR,
        include_str!("../schemas/parley.error.schema.json"),
    ),
    (
        schemas::STARTUP_FAILED,
        include_str!("../schemas/parley.startup.failed.schema.json"),
    ),
];
const INTENT: &str = "Pin a mission manifest at the digest a trusted owner approved, on refs/taskalisk/missions/<mission> in a store outside the executing agent's write scope; the executing identity can never pin or amend it. show reads the current pin, or an earlier one by digest. Writes only the store";
const USAGE: &str = "use taskalisk mission pin --file FILE --approve sha256:DIGEST --store DIR --scope OWNER/REPO... --trust-owner LOGIN..., or taskalisk mission show --store DIR --mission ID [--digest sha256:DIGEST]";

/// Parses a mission manifest's bytes.
///
/// # Errors
///
/// Every problem found, one sentence each.
pub fn parse_manifest(bytes: &[u8]) -> Result<Manifest, Vec<String>> {
    manifest::parse(bytes)
}

struct Pin {
    file: String,
    approve: String,
    store: String,
    scope: Vec<Repo>,
    owners: Vec<String>,
}

struct Show {
    store: String,
    mission: String,
    digest: Option<String>,
}

enum Request {
    Pin(Pin),
    Show(Show),
}

fn usage(problem: String) -> StartupFailure {
    StartupFailure {
        code: "startup.arguments_invalid",
        problem,
        remedy: USAGE.into(),
    }
}

fn once(slot: &mut Option<String>, flag: &str, value: &str) -> Result<(), StartupFailure> {
    if slot.replace(value.to_owned()).is_some() {
        return Err(usage(format!("give {flag} once")));
    }
    Ok(())
}

fn parse(args: &[String]) -> Result<Option<Request>, StartupFailure> {
    let mut sub = None;
    let (mut file, mut approve, mut store, mut mission, mut digest) =
        (None, None, None, None, None);
    let (mut scope, mut owners) = (Vec::new(), Vec::new());
    let (mut help, mut json, mut human) = (false, false, false);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let (flag, inline) = cli::split(arg);
        match flag {
            "--help" | "-h" | "--json" | "--human" | "--humanize" if inline.is_none() => {
                help |= matches!(flag, "--help" | "-h");
                json |= flag == "--json";
                human |= matches!(flag, "--human" | "--humanize");
            }
            "--file" | "--approve" | "--store" | "--scope" | "--trust-owner" | "--mission"
            | "--digest" => {
                let value = inline
                    .or_else(|| args.next().map(String::as_str))
                    .filter(|value| !value.is_empty() && !value.starts_with("--"))
                    .ok_or_else(|| usage(format!("{flag} expects a value")))?;
                match flag {
                    "--file" => once(&mut file, flag, value)?,
                    "--approve" => once(&mut approve, flag, value)?,
                    "--store" => once(&mut store, flag, value)?,
                    "--mission" => once(&mut mission, flag, value)?,
                    "--digest" => once(&mut digest, flag, value)?,
                    "--scope" => scope.push(
                        Repo::parse(value)
                            .ok_or_else(|| usage(format!("--scope {value} is not OWNER/REPO")))?,
                    ),
                    _ => {
                        if !manifest::is_login(value) {
                            return Err(usage(format!(
                                "--trust-owner {value} is not a GitHub login"
                            )));
                        }
                        owners.push(value.to_ascii_lowercase());
                    }
                }
            }
            "pin" | "show" if sub.is_none() && inline.is_none() => sub = Some(flag),
            _ => return Err(usage(format!("unrecognized mission argument {arg}"))),
        }
    }
    if json && human {
        return Err(usage("--json and --human contradict each other".into()));
    }
    if help || sub.is_none() {
        return Ok(None);
    }
    let store = store.ok_or_else(|| usage("give the pin store with --store DIR".into()))?;
    if sub == Some("show") {
        if file.is_some() || approve.is_some() || !scope.is_empty() || !owners.is_empty() {
            return Err(usage(
                "show takes only --store, --mission and --digest".into(),
            ));
        }
        let mission = mission.ok_or_else(|| usage("give the mission with --mission ID".into()))?;
        if !manifest::is_mission_id(&mission) {
            return Err(usage(format!("--mission {mission} is not a mission ID")));
        }
        if let Some(digest) = digest.as_deref().filter(|d| !manifest::is_digest(d)) {
            return Err(usage(format!("--digest {digest} is not sha256:DIGEST")));
        }
        return Ok(Some(Request::Show(Show {
            store,
            mission,
            digest,
        })));
    }
    if mission.is_some() || digest.is_some() {
        return Err(usage("pin takes the mission from the manifest".into()));
    }
    let file = file.ok_or_else(|| usage("give the manifest with --file FILE".into()))?;
    let approve = approve
        .ok_or_else(|| usage("give the digest you approved with --approve sha256:DIGEST".into()))?;
    if !manifest::is_digest(&approve) {
        return Err(usage(format!("--approve {approve} is not sha256:DIGEST")));
    }
    if scope.is_empty() {
        return Err(usage(
            "give the repositories the mission may touch with --scope OWNER/REPO".into(),
        ));
    }
    if owners.is_empty() {
        return Err(usage(
            "give the trusted owners who may pin with --trust-owner LOGIN".into(),
        ));
    }
    Ok(Some(Request::Pin(Pin {
        file,
        approve,
        store,
        scope,
        owners,
    })))
}

fn effects() -> Value {
    json!({"reads": ["GitHub", "filesystem", "git"], "writes": ["git"], "network": true, "idempotent": true})
}

pub fn describe(run: &mut Run<'_>, include_errors: bool) {
    let mut effect = effects();
    effect["bookkeeping"] = run.bookkeeping();
    let emits = [PIN, MISSION, schemas::ERROR, schemas::STARTUP_FAILED];
    run.describe(
        json!({
            "event": "command", "name": COMMAND, "intent": INTENT, "effects": effect,
            "secrets": SECRETS,
            "emits": emits.map(|(id, version)| json!({"id": id, "version": version})),
        }),
        schemas::COMMAND,
    );
    let shown = if include_errors { DESCRIBED.len() } else { 3 };
    for ((id, version), text) in &DESCRIBED[..shown] {
        let schema = serde_json::from_str::<Value>(text).unwrap_or_default();
        run.describe(
            json!({"event": "schema", "id": id, "version": version, "schema": schema}),
            schemas::SCHEMA,
        );
    }
}

fn resolved(request: Option<&Request>) -> Value {
    match request {
        None => json!({"discovery": "help", "command": COMMAND}),
        Some(Request::Pin(p)) => json!({"command": COMMAND, "question": {
            "subcommand": "pin", "file": p.file, "approve": p.approve, "store": p.store,
            "scope": p.scope.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "trust_owner": p.owners,
        }}),
        Some(Request::Show(s)) => json!({"command": COMMAND, "question": {
            "subcommand": "show", "store": s.store, "mission": s.mission, "digest": s.digest,
        }}),
    }
}

pub fn main(
    args: &[String],
    cwd: &Path,
    secrets: &[String],
    secret_names: Vec<String>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> u8 {
    let human = args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--human" | "--humanize"));
    let request = match parse(args) {
        Ok(request) => request,
        Err(error) => return parley::startup_failed(TOOL, VERSION, &error, human, secrets, stderr),
    };
    let inputs = match &request {
        Some(Request::Pin(p)) => vec![json!({"path": p.file, "role": "mission_manifest"})],
        _ => Vec::new(),
    };
    let start = Start {
        tool: TOOL,
        v: VERSION,
        command: COMMAND,
        cwd,
        argv: [TOOL, COMMAND]
            .into_iter()
            .map(str::to_owned)
            .chain(args.iter().cloned())
            .collect(),
        resolved: resolved(request.as_ref()),
        inputs,
        effects: effects(),
        secrets: secrets.to_vec(),
        secret_names,
        human: human.then_some(human::render as parley::Human),
        retention: 50,
    };
    let mut run = match Run::start(start, stdout, stderr) {
        Ok(run) => run,
        Err(error) => return parley::startup_failed(TOOL, VERSION, &error, human, secrets, stderr),
    };
    let status = match request {
        Some(Request::Pin(request)) => pin(&mut run, cwd, &request),
        Some(Request::Show(request)) => show(&mut run, cwd, &request),
        None => {
            describe(&mut run, true);
            0
        }
    };
    run.end_with(status)
}

fn absolute(cwd: &Path, path: &str) -> PathBuf {
    let path = Path::new(path);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    }
}

fn store_failed(run: &mut Run<'_>, error: &store::Error) -> u8 {
    let (code, problem, retryable) = match error {
        store::Error::Unavailable(text) => ("mission.store_unavailable", text, true),
        store::Error::Corrupt(text) => ("mission.store_corrupt", text, false),
        store::Error::Contended(text) => ("mission.store_contended", text, true),
    };
    run.error(
        code,
        &cli::one_sentence(problem),
        Some("check the pin store; nothing was pinned from an unread or inconsistent history"),
        Some(retryable),
        None,
    );
    2
}

/// The pin result line, before the fields a stage fills in.
fn pin_line(digest: &str, approve: &str) -> Value {
    json!({
        "event": "mission_pin",
        "mission": null,
        "digest": digest,
        "approved": approve,
        "pinned": false,
        "changed": false,
        "refusals": [],
        "problems": [],
        "identity": null,
        "pinned_by": null,
        "executor": null,
        "previous_digest": null,
        "store_ref": null,
        "commit": null,
        "authority": null,
        "authorized_tasks": null,
        "_schema": schema_ref(PIN),
    })
}

/// The pinning identity: `gh api user`, in ASCII lower case.
fn identity(run: &mut Run<'_>, home: &Repo) -> Option<String> {
    let forge = GhForge::new(home.clone());
    match forge.writer() {
        Observed::Value(actor) if manifest::is_login(&actor.login) => {
            Some(actor.login.to_ascii_lowercase())
        }
        Observed::Value(actor) => {
            run.error(
                "mission.identity_unavailable",
                &cli::one_sentence(&format!(
                    "gh api user answered {:?}, which is not a GitHub login",
                    actor.login
                )),
                Some("authenticate gh as the trusted owner who pins"),
                Some(false),
                None,
            );
            None
        }
        Observed::Unavailable(why) => {
            run.error(
                "mission.identity_unavailable",
                &cli::one_sentence(&format!("the pinning identity could not be read: {why}")),
                Some("authenticate gh as the trusted owner who pins; an app token cannot pin"),
                Some(true),
                None,
            );
            None
        }
    }
}

fn refuse(run: &mut Run<'_>, mut line: Value, codes: &[&str], problems: &[String]) -> u8 {
    line["refusals"] = json!(codes);
    line["problems"] = json!(problems);
    run.result(line);
    1
}

/// The checks that need no read: the approved digest, the manifest and
/// the scope. Fills the manifest's fields into `line`.
fn checked(
    request: &Pin,
    bytes: &[u8],
    digest: &str,
    line: &mut Value,
) -> Result<Manifest, (&'static str, Vec<String>)> {
    if digest != request.approve {
        return Err((
            "digest_mismatch",
            vec![format!(
                "the file's digest is {digest}, not the approved {}",
                request.approve
            )],
        ));
    }
    let manifest = manifest::parse(bytes).map_err(|problems| ("manifest_invalid", problems))?;
    line["mission"] = json!(manifest.mission());
    line["executor"] = json!(manifest.executor());
    line["authority"] = json!(manifest.authority());
    line["authorized_tasks"] = json!(
        manifest
            .authorized_tasks()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    );
    line["store_ref"] = json!(store::reference(manifest.mission()));
    let outside: Vec<String> = manifest
        .authorized_tasks()
        .iter()
        .filter(|task| !request.scope.contains(&Repo::of(task)))
        .map(|task| format!("{task} is outside the trusted scope"))
        .collect();
    if outside.is_empty() {
        Ok(manifest)
    } else {
        Err(("task_outside_scope", outside))
    }
}

/// Why `login` may not pin `manifest` over `pins`: it is not a trusted
/// owner, or it executes this manifest or any manifest pinned before.
fn unauthorized(
    login: &str,
    owners: &[String],
    manifest: &Manifest,
    pins: &[store::Pin],
) -> (Vec<&'static str>, Vec<String>) {
    let mut codes = Vec::new();
    let mut problems = Vec::new();
    if !owners.iter().any(|owner| owner == login) {
        codes.push("pinner_untrusted");
        problems.push(format!("{login} is not a trusted owner"));
    }
    let pinned = pins
        .iter()
        .filter_map(|pin| manifest::parse(&pin.manifest).ok());
    let executes =
        manifest.executor() == login || pinned.into_iter().any(|m| m.executor() == login);
    if executes {
        codes.push("pinner_is_executor");
        problems.push(format!(
            "{login} executes the mission and cannot pin its authority"
        ));
    }
    (codes, problems)
}

fn read_manifest(run: &mut Run<'_>, cwd: &Path, request: &Pin) -> Option<Vec<u8>> {
    run.step(
        "read the manifest file",
        "a pin binds the exact bytes the owner approved",
        None,
    );
    match read_capped(&absolute(cwd, &request.file)) {
        Ok(bytes) => {
            if let Ok(text) = std::str::from_utf8(&bytes) {
                run.input(text);
            }
            Some(bytes)
        }
        Err(error) => {
            run.error(
                "mission.manifest_unreadable",
                &cli::one_sentence(&format!("{}: {error}", request.file)),
                Some("give the manifest file with --file FILE"),
                Some(false),
                None,
            );
            None
        }
    }
}

fn pin(run: &mut Run<'_>, cwd: &Path, request: &Pin) -> u8 {
    let Some(bytes) = read_manifest(run, cwd, request) else {
        return 2;
    };
    let digest = store::digest(&bytes);
    let mut line = pin_line(&digest, &request.approve);
    let manifest = match checked(request, &bytes, &digest, &mut line) {
        Ok(manifest) => manifest,
        Err((code, problems)) => return refuse(run, line, &[code], &problems),
    };
    run.step(
        "read the mission's pins",
        "the executor of any pinned manifest may never pin the mission again",
        Some(json!({"store_ref": line["store_ref"]})),
    );
    let (store, pins) = match store::Store::open(&absolute(cwd, &request.store))
        .and_then(|store| store.history(manifest.mission()).map(|pins| (store, pins)))
    {
        Ok(found) => found,
        Err(error) => return store_failed(run, &error),
    };
    run.step(
        "read the pinning identity",
        "gh api user: the account that pins must be a trusted owner and not an executor",
        None,
    );
    let Some(login) = identity(run, &request.scope[0]) else {
        return 2;
    };
    line["identity"] = json!(login);
    let (codes, problems) = unauthorized(&login, &request.owners, &manifest, &pins);
    if !codes.is_empty() {
        return refuse(run, line, &codes, &problems);
    }
    let parent = pins.first();
    line["pinned"] = json!(true);
    if let Some(current) = parent.filter(|pin| pin.record.digest == digest) {
        line["pinned_by"] = json!(current.record.pinned_by);
        line["previous_digest"] = json!(current.record.previous_digest);
        line["commit"] = json!(current.commit);
        run.result(line);
        return 0;
    }
    let record = store::Record {
        format: store::FORMAT.to_owned(),
        mission: manifest.mission().to_owned(),
        digest,
        pinned_by: login,
        previous_digest: parent.map(|pin| pin.record.digest.clone()),
        at: parley::now_ms(),
    };
    run.step(
        "write the pin",
        "a new commit on the mission ref, moved only from the tip that was read",
        Some(json!({"store_ref": line["store_ref"], "previous_digest": record.previous_digest})),
    );
    match store.append(parent.map(|pin| pin.commit.as_str()), &record, &bytes) {
        Ok(commit) => {
            line["changed"] = json!(true);
            line["pinned_by"] = json!(record.pinned_by);
            line["previous_digest"] = json!(record.previous_digest);
            line["commit"] = json!(commit);
            run.result(line);
            0
        }
        Err(error) => store_failed(run, &error),
    }
}

fn read_capped(path: &Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(u64::try_from(manifest::MAX_BYTES + 1).unwrap_or(u64::MAX))
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn show(run: &mut Run<'_>, cwd: &Path, request: &Show) -> u8 {
    let name = store::reference(&request.mission);
    run.step(
        "read the mission's pins",
        "every pin is checked before any is shown",
        Some(json!({"store_ref": name, "digest": request.digest})),
    );
    let pins = match store::Store::open(&absolute(cwd, &request.store))
        .and_then(|store| store.history(&request.mission))
    {
        Ok(pins) => pins,
        Err(error) => return store_failed(run, &error),
    };
    let found = pins.iter().enumerate().find(|(_, pin)| {
        request
            .digest
            .as_deref()
            .is_none_or(|digest| pin.record.digest == digest)
    });
    let Some((index, pin)) = found else {
        run.error(
            "mission.not_found",
            &cli::one_sentence(&format!(
                "{name} holds no pin{}",
                request
                    .digest
                    .as_deref()
                    .map_or_else(String::new, |d| format!(" of {d}"))
            )),
            Some("check the mission ID and the digest"),
            Some(false),
            None,
        );
        return 2;
    };
    let manifest: Value = serde_json::from_slice(&pin.manifest).unwrap_or(Value::Null);
    run.result(json!({
        "event": "mission",
        "mission": request.mission,
        "digest": pin.record.digest,
        "current": index == 0,
        "pinned_by": pin.record.pinned_by,
        "previous_digest": pin.record.previous_digest,
        "pinned_at": pin.record.at,
        "commit": pin.commit,
        "store_ref": name,
        "pins": pins.len(),
        "manifest": manifest,
        "_schema": schema_ref(MISSION),
    }));
    0
}

/// A result line of this command as prose.
#[must_use]
pub fn prose(line: &Value) -> String {
    let hs = human::hs;
    if line["event"] == "mission" {
        let state = if line["current"] == true {
            "current"
        } else {
            "superseded"
        };
        return format!(
            "Mission {} at {} ({state}), pinned by {}; executor {}; outcome: {}",
            hs(&line["mission"]),
            hs(&line["digest"]),
            hs(&line["pinned_by"]),
            hs(&line["manifest"]["executor"]),
            hs(&line["manifest"]["outcome"]),
        );
    }
    if line["pinned"] == true {
        let verb = if line["changed"] == true {
            "Pinned"
        } else {
            "Already pinned"
        };
        return format!(
            "{verb} mission {} at {} by {}.",
            hs(&line["mission"]),
            hs(&line["digest"]),
            hs(&line["pinned_by"]),
        );
    }
    format!(
        "Refused to pin mission {} ({}): {}",
        hs(&line["mission"]),
        human::texts(&line["refusals"]).join(", "),
        human::texts(&line["problems"]).join("; "),
    )
}
