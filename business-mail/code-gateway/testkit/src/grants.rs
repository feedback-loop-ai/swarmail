//! Real signatures and a real ledger file, with keys that protect nothing.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Display;
use std::fs::{self, OpenOptions};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use code_gateway_authority_handfest::{Bounds, Caller, HandfestAuthority, Settings};
use code_gateway_contract::AuthorityWorld;
use code_gateway_core::{Connection, MailboxName};
use handfest_anchors::{Ed25519Keypair, SignedMandate, sign_revocation_with, verify_revocation};
use handfest_core::ActorKind;
use handfest_core::ast::{ActorDecl, MandateId};
use handfest_core::receipt::VerdictV2;
use handfest_core::revocation::{RevocationAst, RevocationTarget, render_canonical_revocation};
use handfest_core::trust::TrustPolicy;
use handfest_ledger::SqliteLedger;
use handfest_pep::{Clock, MonotonicClock};
use tempfile::TempDir;

pub const START: i64 = 1_795_600_000;
const VALID_FROM: i64 = 1_700_000_000;
pub const VALID_UNTIL: i64 = 4_000_000_000;

/// Each party has one key, made from its number.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Party {
    Owner = 1,
    Agent,
    Helper,
    Stranger,
    /// The owner of another mailbox, where a policy names one.
    Neighbour,
    /// An agent that nobody gives anything.
    Other,
}

impl Party {
    pub fn key(self) -> Ed25519Keypair {
        Ed25519Keypair::from_secret_bytes([self as u8; 32])
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Agent => "agent",
            Self::Helper => "helper",
            Self::Stranger => "stranger",
            Self::Neighbour => "neighbour",
            Self::Other => "other",
        }
    }

    fn kind(self) -> &'static str {
        match self {
            Self::Owner | Self::Stranger | Self::Neighbour => "org",
            Self::Agent | Self::Helper | Self::Other => "agent",
        }
    }
}

/// Both clocks, moved by the test alone.
#[derive(Clone, Default)]
pub struct Time(Rc<RefCell<u64>>);

impl Time {
    pub fn back(&self, seconds: u64) {
        *self.0.borrow_mut() -= seconds;
    }

    pub fn pass(&self, seconds: u64) {
        *self.0.borrow_mut() += seconds;
    }
}

impl Clock for Time {
    fn now_unix(&self) -> i64 {
        START + i64::try_from(*self.0.borrow()).expect("a small number")
    }
}

impl MonotonicClock for Time {
    fn monotonic_now(&self) -> Duration {
        Duration::from_secs(*self.0.borrow())
    }
}

pub struct World {
    dir: TempDir,
    pub time: Time,
    /// The file while it is broken.
    kept: RefCell<Option<Vec<u8>>>,
    pub faults: Rc<RefCell<Vec<String>>>,
}

impl World {
    pub fn create() -> Self {
        let dir = tempfile::tempdir().expect("a directory");
        let world = Self {
            dir,
            time: Time::default(),
            kept: RefCell::default(),
            faults: Rc::default(),
        };
        let mut file = OpenOptions::new();
        let file = file.write(true).create_new(true).mode(0o600);
        file.open(world.path()).expect("a new file");
        SqliteLedger::open(world.path()).expect("a new ledger");
        world
    }

    pub fn path(&self) -> PathBuf {
        self.dir.path().join("ledger.sqlite")
    }

    pub fn settings(&self) -> Settings {
        let policy = TrustPolicy::from_json_bytes(policy().as_bytes()).expect("a policy");
        let callers = [Party::Agent, Party::Helper, Party::Other].map(|party| {
            let caller = Caller {
                actor_key: party.key().key_id(),
                tenant: None,
            };
            (party.name().to_string(), caller)
        });
        Settings {
            ledger: self.path(),
            policy: policy.bind(None).expect("a policy for one tenant"),
            callers: BTreeMap::from(callers),
            limits: Bounds {
                max_open: 4,
                max_open_per_caller: 2,
                max_lifetime_seconds: 600,
                max_revocation_age_seconds: 60,
            },
        }
    }

    /// A child of `chain`, or a root if it is empty, as a longer chain.
    pub fn grant(
        &self,
        chain: &[SignedMandate],
        (from, to): (Party, Party),
        terms: &str,
        until: i64,
    ) -> Vec<SignedMandate> {
        let parent = chain.last().map(|parent| {
            let id = MandateId::sha256(parent.canonical_words.as_bytes());
            format!("PARENT {id}\n")
        });
        let actor = |party: Party| {
            let (kind, name, key) = (party.kind(), party.name(), party.key().key_id());
            format!("{kind} \"{name}\" (key: {key})")
        };
        let hops = if parent.is_none() { "1 hop" } else { "0 hops" };
        let words = format!(
            "HANDFEST v1\nPROFILE {}\n{}FROM {}\nTO {}\nDELEGATION max {hops}\n{terms}\n",
            code_gateway_authority_handfest::definition(),
            parent.unwrap_or_default(),
            actor(from),
            actor(to),
        );
        let signed = from
            .key()
            .sign_mandate(&words, "local-ed25519", VALID_FROM, until);
        let mut chain = chain.to_vec();
        chain.push(signed.expect("well-formed words"));
        chain
    }

    pub fn root(&self, terms: &str) -> Vec<SignedMandate> {
        self.grant(&[], (Party::Owner, Party::Agent), terms, VALID_UNTIL)
    }

    pub fn child(&self, chain: &[SignedMandate], terms: &str) -> Vec<SignedMandate> {
        self.grant(chain, (Party::Agent, Party::Helper), terms, VALID_UNTIL)
    }

    /// Records that the party who gave a grant takes it back from this time on.
    pub fn revoke_grant(&self, by: Party, grant: &SignedMandate, effective: i64) {
        let kind = match by.kind() {
            "org" => ActorKind::Org,
            _ => ActorKind::Agent,
        };
        let actor = ActorDecl::new(kind, by.name(), by.key().key_id(), [].into());
        let id = MandateId::sha256(grant.canonical_words.as_bytes());
        let target = RevocationTarget::Mandate(id);
        let ast = RevocationAst::new(actor.expect("an actor"), target, effective, None);
        let words = render_canonical_revocation(&ast.expect("a revocation"));
        let (key, anchor) = (by.key(), "local-ed25519");
        let signed = sign_revocation_with(&key, &words, anchor, VALID_FROM, VALID_UNTIL);
        let signed = signed.expect("a signature");
        let verified = verify_revocation(&signed).expect("a valid signature");
        let mut ledger = SqliteLedger::open(self.path()).expect("the ledger");
        let recorded = ledger.record_revocation(&verified, &signed.signature_hex);
        recorded.expect("recorded");
    }

    /// The code of each denial in the records.
    pub fn denials(&self) -> Vec<String> {
        let ledger = SqliteLedger::open_read_only(self.path()).expect("the ledger");
        let decisions = ledger.list_receipts().expect("a sound ledger");
        let verdicts = decisions.iter().filter_map(|decision| {
            let receipt = decision.receipt().as_v2()?;
            match receipt.verdict() {
                VerdictV2::Permit => None,
                VerdictV2::Deny(code) => Some(code.name().to_string()),
            }
        });
        verdicts.collect()
    }

    pub fn receipts(&self) -> usize {
        let ledger = SqliteLedger::open_read_only(self.path()).expect("the ledger");
        ledger.list_receipts().expect("a sound ledger").len()
    }
}

/// The owner alone may give permission, for every mailbox.
#[must_use]
pub fn policy() -> String {
    let owner = Party::Owner.key().key_id();
    format!(
        r#"{{"schema": "handfest.trust-policy/v1", "tenancy": "single", "rules": [{{
            "resource_kind": "message", "resource_pattern": "mailbox/*",
            "actions": ["mail.code.read"], "owners": ["{owner}"], "require": []}}]}}"#
    )
}

#[must_use]
pub fn terms(mailbox: &str, uses: u32) -> String {
    let calls = if uses == 1 { "call" } else { "calls" };
    format!("ALLOW mail.code.read\nON message \"mailbox/{mailbox}/*\"\nLIMIT {uses} {calls}")
}

pub fn connection(party: Party, chain: &[SignedMandate]) -> Connection {
    Connection {
        caller: party.name().into(),
        permission: serde_json::to_string(chain).expect("text"),
    }
}

impl AuthorityWorld for World {
    type Authority = HandfestAuthority<Time, Time>;

    fn authority(&self) -> Self::Authority {
        let faults = self.faults.clone();
        let log = Box::new(move |error: &dyn Display| faults.borrow_mut().push(format!("{error}")));
        let clocks = (self.time.clone(), self.time.clone());
        HandfestAuthority::open(self.settings(), clocks, log).expect("an authority")
    }

    fn permitted(&self, mailbox: &MailboxName, uses: u32) -> Connection {
        let chain = self.root(&terms(mailbox.as_str(), uses));
        connection(Party::Agent, &chain)
    }

    fn unverified(&self) -> Connection {
        let mut chain = self.root(&terms("alpha", 5));
        // The words now say more than what was signed.
        let words = &mut chain[0].canonical_words;
        *words = words.replace("LIMIT 5", "LIMIT 6");
        connection(Party::Agent, &chain)
    }

    fn revoke(&self, connection: &Connection) {
        let chain: Vec<SignedMandate> =
            serde_json::from_str(&connection.permission).expect("grants");
        self.revoke_grant(Party::Owner, &chain[0], self.time.now_unix());
    }

    fn records(&self) -> usize {
        self.receipts()
    }

    /// Writes over the start of the ledger file, or puts it back.
    fn set_down(&self, down: bool) {
        let mut kept = self.kept.borrow_mut();
        let content = if down {
            let content = fs::read(self.path()).expect("the ledger file");
            let mut broken = content.clone();
            broken[..100].fill(0xff);
            *kept = Some(content);
            broken
        } else {
            kept.take().expect("the ledger was down")
        };
        fs::write(self.path(), content).expect("written");
    }
}
