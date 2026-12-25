//! Handfest's own mail cases against the gateway, as far as they ask for codes.
//!
//! `mail-cases/select.py` takes them from Handfest and says in `left-out.md` why it leaves one out.
//! The grants are signed again here, for the gateway's definition.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::thread;
use std::time::Duration;

use code_gateway_authority_handfest::{Bounds, HandfestAuthority, Settings};
use code_gateway_contract::AuthorityWorld;
use code_gateway_core::{
    Answer, Arrival, Connection, Down, Gateway, Limits, Mailbox, MessageId, Outlet, ReadRequest,
    StoredMessage, WaitId, WaitRequest, WaitStart,
};
use code_gateway_testkit::grants::{Party, START, Time, VALID_UNTIL, World, connection};
use handfest_anchors::SignedMandate;
use handfest_core::receipt::{ReceiptResource, VerdictV2};
use handfest_core::trust::TrustPolicy;
use handfest_ledger::SqliteLedger;
use serde::Deserialize;

const TABLE: &str = include_str!("../mail-cases/cases.json");
/// The mailboxes that stand for the folders of each mailbox in the cases, in the order of a grant.
const FOLDERS: [&str; 6] = [".archive", ".drafts", ".inbo", ".inbox-", ".inbox-old", ""];
/// The longest wait of the cases.
const LONGEST: Duration = Duration::from_secs(60);

#[derive(Deserialize)]
struct Table {
    stored: Vec<Row>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    #[serde(flatten)]
    action: Action,
    during: Option<Event>,
    #[serde(default)]
    ledger_fault: bool,
    replies: BTreeMap<String, Reply>,
    records: Vec<Record>,
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "lowercase")]
enum Action {
    Read {
        name: String,
        session: String,
        mailbox: String,
        message: String,
    },
    Wait {
        name: String,
        session: String,
        mailbox: String,
    },
    Arrive(Row),
    Advance {
        seconds: u64,
    },
    Revoke {
        revocation: String,
    },
    Tick,
}

/// What happens while the gateway opens a message.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Event {
    Revoke(String),
    Seconds(u64),
}

#[derive(Clone, Deserialize)]
struct Row {
    mailbox: String,
    message: String,
    code: Option<String>,
}

#[derive(Debug, PartialEq, Deserialize)]
#[serde(untagged)]
enum Reply {
    Code { message: String, code: String },
    Other(String),
}

impl From<Answer> for Reply {
    fn from(answer: Answer) -> Self {
        Self::Other(match answer {
            Answer::Code { message, code } => {
                let (message, code) = (message.as_str().into(), code.as_str().into());
                return Self::Code { message, code };
            }
            Answer::Refused => "refused".into(),
            Answer::Ended => "ended".into(),
            Answer::Unavailable => "unavailable".into(),
            Answer::BadRequest => "bad_request".into(),
        })
    }
}

#[derive(Debug, PartialEq, Deserialize)]
struct Record {
    /// Why it was denied, or none for a permit.
    code: Option<String>,
    actor: String,
    /// How many grants paid for it.
    charged: usize,
    resource: String,
}

/// The world of one case: the grants, the ledger and the time.
struct Stage {
    world: World,
    grants: BTreeMap<&'static str, SignedMandate>,
}

fn terms(mailbox: &str, limit: &str) -> String {
    let resources = FOLDERS.map(|folder| format!("message \"mailbox/{mailbox}{folder}/*\""));
    format!("ALLOW mail.code.read\nON {}{limit}", resources.join(", "))
}

impl Stage {
    fn new() -> Self {
        let world = World::create();
        let (agent, helper) = (Party::Agent, Party::Helper);
        let root =
            |from, mailbox| world.grant(&[], (from, agent), &terms(mailbox, ""), VALID_UNTIL);
        let alpha = root(Party::Owner, "alpha");
        let child = |limit: &str, until| {
            let chain = world.grant(&alpha, (agent, helper), &terms("alpha", limit), until);
            chain[1].clone()
        };
        let grants = [
            ("alpha-code", child("", VALID_UNTIL)),
            ("alpha-code-short", child("", START + 30)),
            ("alpha-code-one", child("\nLIMIT 1 call", VALID_UNTIL)),
            ("alpha-code-two", child("\nLIMIT 2 calls", VALID_UNTIL)),
            ("bravo-root", root(Party::Neighbour, "bravo")[0].clone()),
            ("stranger-root", root(Party::Stranger, "alpha")[0].clone()),
            (
                "bravo-over-alpha",
                root(Party::Neighbour, "alpha")[0].clone(),
            ),
            ("alpha-root", alpha[0].clone()),
        ];
        let grants = BTreeMap::from(grants);
        Self { world, grants }
    }

    fn session(&self, name: &str) -> Connection {
        let (party, grants) = match name {
            "all" => (Party::Agent, vec!["alpha-root"]),
            "bravo" => (Party::Agent, vec!["bravo-root"]),
            "unowned-root" => (Party::Agent, vec!["stranger-root"]),
            "other-owner" => (Party::Agent, vec!["bravo-over-alpha"]),
            "other-actor" => (Party::Other, vec!["alpha-root", "alpha-code"]),
            "no-grant" => (Party::Helper, vec![]),
            "code-30-seconds" => (Party::Helper, vec!["alpha-root", "alpha-code-short"]),
            "code-1-call" => (Party::Helper, vec!["alpha-root", "alpha-code-one"]),
            "code-2-calls" => (Party::Helper, vec!["alpha-root", "alpha-code-two"]),
            "code" | "narrow" | "changed-signature" | "changed-root-signature" => {
                (Party::Helper, vec!["alpha-root", "alpha-code"])
            }
            other => panic!("no session {other}"),
        };
        let grants = grants.iter().map(|name| self.grants[name].clone());
        let mut chain: Vec<_> = grants.collect();
        let changed = match name {
            "changed-signature" => chain.last_mut(),
            "changed-root-signature" => chain.first_mut(),
            _ => None,
        };
        if let Some(grant) = changed {
            let last = grant.signature_hex.pop();
            let other = if last == Some('0') { '1' } else { '0' };
            grant.signature_hex.push(other);
        }
        connection(party, &chain)
    }

    fn revoke(&self, name: &str) {
        let (by, grant, after) = match name {
            "alpha-root-now" => (Party::Owner, "alpha-root", 0),
            "alpha-root-later" => (Party::Owner, "alpha-root", 30),
            "alpha-code-now" => (Party::Agent, "alpha-code", 0),
            other => panic!("no revocation {other}"),
        };
        let grant = &self.grants[grant];
        self.world.revoke_grant(by, grant, START + after);
    }

    fn act(&self, event: &Event) {
        match event {
            Event::Revoke(name) => self.revoke(name),
            Event::Seconds(seconds) => self.world.time.pass(*seconds),
        }
    }

    /// The gateway's authority with the limits of the cases, and an owner for each mailbox.
    fn authority(&self) -> HandfestAuthority<Time, Time> {
        let rule = |mailbox: &str, owner: Party| {
            let owner = owner.key().key_id();
            let rule = |folder| {
                format!(
                    r#"{{"resource_kind": "message", "resource_pattern": "mailbox/{mailbox}{folder}/*",
                    "actions": ["mail.code.read"], "owners": ["{owner}"], "require": []}}"#
                )
            };
            FOLDERS.map(rule).join(",")
        };
        let rules = [rule("alpha", Party::Owner), rule("bravo", Party::Neighbour)].join(",");
        let policy = format!(
            r#"{{"schema": "handfest.trust-policy/v1", "tenancy": "single", "rules": [{rules}]}}"#
        );
        let policy = TrustPolicy::from_json_bytes(policy.as_bytes()).expect("a policy");
        let settings = Settings {
            policy: policy.bind(None).expect("one tenant"),
            limits: Bounds {
                max_open: 3,
                max_open_per_caller: 2,
                max_lifetime_seconds: LONGEST.as_secs(),
                max_revocation_age_seconds: 1,
            },
            ..self.world.settings()
        };
        let clocks = (self.world.time.clone(), self.world.time.clone());
        HandfestAuthority::open(settings, clocks, Box::new(|_| {})).expect("an authority")
    }

    /// The records after the first `known`.
    fn records(&self, known: usize) -> Vec<Record> {
        let ledger = SqliteLedger::open_read_only(self.world.path()).expect("the ledger");
        let decisions = ledger.list_receipts().expect("a sound ledger");
        let record = |decision: &handfest_ledger::RecordedDecision| {
            let receipt = decision.receipt().as_v2().expect("a new receipt");
            assert_eq!(receipt.action(), "mail.code.read");
            let parties = [
                (Party::Agent, "assistant"),
                (Party::Helper, "reader"),
                (Party::Other, "other"),
            ];
            let mut parties = parties.into_iter();
            let actor = parties.find(|(party, _)| party.key().key_id() == *receipt.actor_key());
            let ReceiptResource::Structured { id, .. } = decision.receipt().resource() else {
                panic!("a resource of the old form");
            };
            Record {
                code: match receipt.verdict() {
                    VerdictV2::Permit => None,
                    VerdictV2::Deny(code) => Some(code.name().into()),
                },
                actor: actor.expect("a caller").1.into(),
                charged: receipt.charges().len(),
                resource: id.into(),
            }
        };
        decisions[known..].iter().map(record).collect()
    }
}

#[derive(Default)]
struct Shelf {
    rows: Vec<Row>,
    given: usize,
    during: Option<Event>,
}

struct Mail {
    shelf: Rc<RefCell<Shelf>>,
    stage: Rc<Stage>,
}

impl Mailbox for Mail {
    fn message(&self, id: &MessageId) -> Result<Option<StoredMessage>, Down> {
        if let Some(event) = self.shelf.borrow_mut().during.take() {
            self.stage.act(&event);
        }
        let shelf = self.shelf.borrow();
        let row = shelf.rows.iter().find(|row| row.message == id.as_str());
        Ok(row.map(|row| StoredMessage {
            mailbox: row.mailbox.clone(),
            codes: row.code.clone().into_iter().collect(),
        }))
    }

    fn arrivals(&mut self) -> Result<Vec<Arrival>, Down> {
        let mut shelf = self.shelf.borrow_mut();
        let (given, all) = (shelf.given, shelf.rows.len());
        shelf.given = all;
        let arrival = |row: &Row| Arrival {
            mailbox: row.mailbox.clone(),
            message: MessageId::parse(&row.message).expect("an ID"),
        };
        Ok(shelf.rows[given..].iter().map(arrival).collect())
    }
}

#[derive(Default)]
struct Sent(Vec<(WaitId, Answer)>);

impl Outlet for Sent {
    fn send(&mut self, wait: WaitId, answer: Answer) {
        self.0.push((wait, answer));
    }
}

/// Runs one case and gives what differed first.
fn run(stored: &[Row], case: &Case) -> Result<(), String> {
    let stage = Rc::new(Stage::new());
    let shelf = Rc::new(RefCell::new(Shelf {
        rows: stored.to_vec(),
        ..Shelf::default()
    }));
    let mail = Mail {
        shelf: shelf.clone(),
        stage: stage.clone(),
    };
    let limits = Limits {
        longest_wait: LONGEST,
        check_every: Duration::ZERO,
        overtime: Duration::ZERO,
        backlog: 1000,
    };
    let mut gateway = Gateway::new(stage.authority(), mail, limits).expect("a gateway");
    let mut waits: BTreeMap<WaitId, String> = BTreeMap::new();
    let mut known = 0;
    for (number, step) in case.steps.iter().enumerate() {
        let mut replies: BTreeMap<String, Reply> = BTreeMap::new();
        let mut sent = Sent::default();
        shelf.borrow_mut().during.clone_from(&step.during);
        if step.ledger_fault {
            stage.world.set_down(true);
        }
        let now = |stage: &Stage| {
            use handfest_pep::MonotonicClock;
            stage.world.time.monotonic_now()
        };
        match &step.action {
            Action::Read {
                name,
                session,
                mailbox,
                message,
            } => {
                let answer =
                    gateway.read(&stage.session(session), ReadRequest { mailbox, message });
                replies.insert(name.clone(), answer.into());
            }
            Action::Wait {
                name,
                session,
                mailbox,
            } => {
                let request = WaitRequest {
                    mailbox,
                    timeout: LONGEST,
                };
                let by = stage.session(session);
                match gateway.wait(&by, request, now(&stage)) {
                    WaitStart::Waiting(id) => {
                        waits.insert(id, name.clone());
                    }
                    WaitStart::Answered(answer) => {
                        replies.insert(name.clone(), answer.into());
                    }
                }
            }
            Action::Advance { seconds } => stage.world.time.pass(*seconds),
            Action::Revoke { revocation } => stage.revoke(revocation),
            Action::Arrive(row) => shelf.borrow_mut().rows.push(row.clone()),
            Action::Tick => {}
        }
        if matches!(step.action, Action::Arrive(_) | Action::Tick) {
            gateway.tick(now(&stage), &mut sent);
        }
        if step.ledger_fault {
            stage.world.set_down(false);
        }
        for (id, answer) in sent.0 {
            replies.insert(waits[&id].clone(), answer.into());
        }
        let mut records = stage.records(known);
        known += records.len();
        if let Action::Arrive(row) = &step.action {
            // The gateway looks for ended permissions before it offers a message. Its denial is then
            // about the wait and names no message.
            for record in records.iter_mut().filter(|record| record.code.is_some()) {
                if record.resource == format!("mailbox/{}/", row.mailbox) {
                    record.resource += &row.message;
                }
            }
        }
        if replies != step.replies || records != step.records {
            return Err(format!(
                "{} step {number}:\n  expected {:?} {:?}\n  got      {replies:?} {records:?}",
                case.id, step.replies, step.records
            ));
        }
        if shelf.borrow_mut().during.take().is_some() {
            return Err(format!("{} step {number}: no message was opened", case.id));
        }
    }
    Ok(())
}

#[test]
fn the_mail_cases_of_handfest_about_codes_hold() {
    let table: Table = serde_json::from_str(TABLE).expect("the table");
    let stored = &table.stored;
    let failed: Vec<_> = thread::scope(|scope| {
        let cases = table.cases.iter();
        let runs: Vec<_> = cases
            .map(|case| scope.spawn(|| run(stored, case)))
            .collect();
        let results = runs.into_iter().map(|run| run.join().expect("a run"));
        results.filter_map(Result::err).collect()
    });
    assert!(
        failed.is_empty(),
        "{} fail\n{}",
        failed.len(),
        failed.join("\n")
    );
}
