//! The operator's configuration: one JSON file, and beside it the trust policy and one token file for
//! each caller. What it holds is refused as a whole if any part of it is not usable.

use std::collections::BTreeMap;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io;
use std::net::SocketAddr;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use code_gateway_authority_handfest::{Bounds, Caller, Settings};
use code_gateway_core::Limits;
use handfest_core::ast::KeyId;
use handfest_core::trust::{TenantId, TrustPolicy};
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// The shortest accepted token. 32 random bytes in hexadecimal are 64 characters.
const MIN_TOKEN: usize = 32;
/// The highest accepted number of open waits. Each is one connection, and the ledger needs open files
/// too. A process may often open no more than 1024.
const MAX_WAITS: usize = 512;
/// The highest accepted `longest_wait_seconds`: a day.
const LONGEST_WAIT: u64 = 24 * 60 * 60;
/// How much longer a wait may last while mail that came for it is still to be looked at.
const OVERTIME: Duration = Duration::from_secs(5);
/// How many messages of one mailbox may stand in line for its waits.
const BACKLOG: usize = 4096;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    listen: SocketAddr,
    swarmail: SocketAddr,
    ledger: PathBuf,
    policy: PathBuf,
    tenant: Option<String>,
    #[serde(deserialize_with = "each_once")]
    callers: BTreeMap<String, CallerEntry>,
    longest_wait_seconds: u64,
    max_revocation_age_seconds: u64,
    max_waits: usize,
    max_waits_per_caller: usize,
}

/// The entries of an object that has no name twice. By itself, the last one would win in silence.
fn each_once<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, CallerEntry>, D::Error> {
    struct Entries;

    impl<'de> Visitor<'de> for Entries {
        type Value = BTreeMap<String, CallerEntry>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("an object with each caller once")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut entries = BTreeMap::new();
            while let Some((name, entry)) = map.next_entry()? {
                if entries.insert(name, entry).is_some() {
                    return Err(A::Error::custom("a caller is there twice"));
                }
            }
            Ok(entries)
        }
    }

    deserializer.deserialize_map(Entries)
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
    /// How long one read from the mail server may take.
    pub read_time: Duration,
    pub max_connections: usize,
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
    if !(1..=LONGEST_WAIT).contains(&document.longest_wait_seconds) {
        return Err(format!(
            "longest_wait_seconds: not from 1 to {LONGEST_WAIT}"
        ));
    }
    // A wait of the gateway ends by its own clock, and a second later at the latest by Handfest's.
    let lifetime = document.longest_wait_seconds + OVERTIME.as_secs() + 1;
    if document.max_waits > MAX_WAITS {
        return Err(format!("max_waits: more than {MAX_WAITS}"));
    }
    let ledger = place.join(&document.ledger);
    keep_private(&ledger).map_err(|error| format!("ledger: {error}"))?;
    Ok(Config {
        listen: document.listen,
        swarmail: document.swarmail,
        limits: Limits {
            longest_wait: Duration::from_secs(document.longest_wait_seconds),
            // A check may have to wait for the reads of one request and of one arrival. Each takes at
            // most twice the read time, so this still falls within the age.
            check_every: Duration::from_secs(age) / 2,
            overtime: OVERTIME,
            backlog: BACKLOG,
        },
        read_time: (Duration::from_secs(age) / 10).min(Duration::from_secs(5)),
        max_connections: document.max_waits + 128,
        authority: Settings {
            ledger,
            policy: policy.map_err(|error| format!("policy and tenant: {error}"))?,
            callers: callers.collect(),
            limits: Bounds {
                max_open: document.max_waits,
                max_open_per_caller: document.max_waits_per_caller,
                max_lifetime_seconds: lifetime,
                max_revocation_age_seconds: age,
            },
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
        let key = key.map_err(|error| format!("key of {name}: {error}"))?;
        // The records name the key. Two callers with one key could not be told apart.
        if keys.values().any(|other| *other == key) {
            return Err(format!("key of {name}: another caller has it too"));
        }
        keys.insert(name.clone(), key);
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

fn check_private(path: &Path) -> io::Result<()> {
    if fs::metadata(path)?.mode() & 0o077 != 0 {
        return Err(io::Error::other("others than its owner may use the file"));
    }
    Ok(())
}

/// Creates the ledger file for its owner alone, or looks that it is so. The records tell the reasons
/// that no answer tells.
fn keep_private(ledger: &Path) -> io::Result<()> {
    let mut options = OpenOptions::new();
    match options
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(ledger)
    {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => check_private(ledger),
        created => created.map(drop),
    }
}

fn token(path: &Path) -> io::Result<String> {
    check_private(path)?;
    let text = fs::read_to_string(path)?;
    let token = text.trim_end_matches('\n');
    let accepted = token.len() >= MIN_TOKEN && token.bytes().all(|byte| byte.is_ascii_graphic());
    let reason = "not 32 or more visible ASCII characters";
    accepted
        .then(|| token.into())
        .ok_or_else(|| io::Error::other(reason))
}
