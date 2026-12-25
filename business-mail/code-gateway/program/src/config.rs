//! The operator's configuration: one JSON file, and beside it the trust policy and one token file for
//! each caller. What it holds is refused as a whole if any part of it is not usable.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::net::SocketAddr;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use code_gateway_authority_handfest::{Caller, Settings, WaitLimits};
use code_gateway_core::Limits;
use handfest_core::ast::KeyId;
use handfest_core::trust::{TenantId, TrustPolicy};
use serde::Deserialize;

/// The shortest accepted token. 32 random bytes in hexadecimal are 64 characters.
const MIN_TOKEN: usize = 32;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    listen: SocketAddr,
    swarmail: SocketAddr,
    ledger: PathBuf,
    policy: PathBuf,
    tenant: Option<String>,
    callers: BTreeMap<String, CallerEntry>,
    longest_wait_seconds: u64,
    max_revocation_age_seconds: u64,
    max_waits: usize,
    max_waits_per_caller: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CallerEntry {
    key: String,
    token_file: PathBuf,
}

pub struct Config {
    pub listen: SocketAddr,
    pub swarmail: SocketAddr,
    pub authority: Settings,
    pub limits: Limits,
    pub tokens: Tokens,
}

/// The token of each caller, by the caller's name.
pub struct Tokens(Vec<(String, String)>);

impl Tokens {
    /// The name of the caller with this token. The time that it takes does not tell which part of a
    /// wrong token was right.
    pub fn caller(&self, token: &str) -> Option<&str> {
        let equal = |known: &str| {
            let pairs = known.bytes().zip(token.bytes());
            let differences = pairs.fold(0, |seen, (a, b)| seen | (a ^ b));
            known.len() == token.len() && std::hint::black_box(differences) == 0
        };
        let mut found = None;
        for (name, known) in &self.0 {
            if equal(known) {
                found = Some(name.as_str());
            }
        }
        found
    }
}

/// Reads the configuration. A relative path in it starts at the directory of the file. The error
/// names the entry and holds no token.
pub fn load(path: &Path) -> Result<Config, String> {
    let text = fs::read(path).map_err(|error| format!("the configuration: {error}"))?;
    let document: Document =
        serde_json::from_slice(&text).map_err(|error| format!("the configuration: {error}"))?;
    let place = path.parent().unwrap_or(Path::new("."));
    if !document.listen.ip().is_loopback() {
        return Err("listen: not a loopback address".into());
    }
    let (callers, tokens) = callers(place, &document.callers)?;
    let tenant = document.tenant.as_deref().map(TenantId::parse).transpose();
    let tenant = tenant.map_err(|error| format!("tenant: {error}"))?;
    let callers = callers.into_iter().map(|(name, actor_key)| {
        let tenant = tenant.clone();
        (name, Caller { actor_key, tenant })
    });
    let policy = fs::read(place.join(&document.policy));
    let policy = policy.map_err(|error| format!("policy: {error}"))?;
    let policy =
        TrustPolicy::from_json_bytes(&policy).map_err(|error| format!("policy: {error}"))?;
    let policy = policy.bind(tenant.clone());
    let age = document.max_revocation_age_seconds;
    // A wait of the gateway ends by its own clock, and a second later at the latest by Handfest's.
    let lifetime = document.longest_wait_seconds.saturating_add(1);
    let limits = WaitLimits::new(document.max_waits, document.max_waits_per_caller, lifetime);
    let limits = limits.and_then(|limits| limits.with_max_revocation_age(age));
    if document.longest_wait_seconds == 0 {
        return Err("longest_wait_seconds: zero".into());
    }
    Ok(Config {
        listen: document.listen,
        swarmail: document.swarmail,
        limits: Limits {
            longest_wait: Duration::from_secs(document.longest_wait_seconds),
            // A check that starts late still falls within the age.
            check_every: Duration::from_secs(age) / 2,
        },
        authority: Settings {
            ledger: place.join(&document.ledger),
            policy: policy.map_err(|error| format!("policy and tenant: {error}"))?,
            callers: callers.collect(),
            limits: limits.map_err(|error| format!("the limits of waits: {error}"))?,
        },
        tokens,
    })
}

type Keys = BTreeMap<String, KeyId>;

fn callers(
    place: &Path,
    entries: &BTreeMap<String, CallerEntry>,
) -> Result<(Keys, Tokens), String> {
    let (mut keys, mut tokens) = (Keys::new(), Vec::<(String, String)>::new());
    for (name, entry) in entries {
        let key = KeyId::parse(&entry.key);
        keys.insert(
            name.clone(),
            key.map_err(|error| format!("key of {name}: {error}"))?,
        );
        let token = token(&place.join(&entry.token_file));
        let token = token.map_err(|error| format!("token of {name}: {error}"))?;
        if tokens.iter().any(|(_, other)| *other == token) {
            return Err(format!("token of {name}: another caller has it too"));
        }
        tokens.push((name.clone(), token));
    }
    if tokens.is_empty() {
        return Err("callers: none".into());
    }
    Ok((keys, Tokens(tokens)))
}

fn token(path: &Path) -> io::Result<String> {
    if fs::metadata(path)?.mode() & 0o077 != 0 {
        return Err(io::Error::other("others than its owner may use the file"));
    }
    let text = fs::read_to_string(path)?;
    let token = text.trim_end_matches('\n');
    let accepted = token.len() >= MIN_TOKEN && token.bytes().all(|byte| byte.is_ascii_graphic());
    let reason = "not 32 or more visible ASCII characters";
    accepted
        .then(|| token.into())
        .ok_or_else(|| io::Error::other(reason))
}
