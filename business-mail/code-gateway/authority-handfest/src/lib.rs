//! The gateway's [`Authority`] over Handfest. Each read passes a [`ResourceGate`], and each message
//! for a wait passes a [`WaitGate`]. Both record in one ledger.
//!
//! A permission is the JSON list of the signed grants, the root first. A grant names messages as
//! `mailbox/<mailbox name>/<message ID>` under the definition in [`DEFINITION`]. Who may sign a root
//! for which mailbox is in the operator's trust policy, and which key a caller has is in the
//! gateway's configuration (G-05).

use std::collections::BTreeMap;
use std::convert::Infallible;
use std::error::Error;
use std::fmt::Display;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

use code_gateway_core::{Authority, Connection, Down, Judged, MailboxName, MessageId};
use handfest_anchors::{AnchorRevocationAuthenticator, SignedMandate};
use handfest_core::gate::VerifiedMandate;
use handfest_core::profile::{ProfileDigest, ProfileFacts, ProfileRef};
use handfest_core::receipt::EvidenceBlinding;
use handfest_core::trust::TrustBinding;
use handfest_ledger::{LedgerError, SqliteLedger};
use handfest_pep::{
    Attempt, Clock, EndCause, Ended, Event, FactProvider, FactQuery, FactsUnavailable, GateCall,
    GateOutcome, MonotonicClock, NotAttempted, NotRegistered, Operation, Outcome, Registering,
    ResourceGate, ServerRevocations, ViewUnavailable, WaitGate, WaitLimits, Withholding,
    verify_mandate_envelopes,
};
pub use handfest_pep::{Caller, RegistrationId};

/// The definition that every accepted grant pins by its digest. It has one action.
pub const DEFINITION: &[u8] = include_bytes!("mail-code-v1.json");
const DEFINITION_ID: &str = "business-mail.code.v1";
const ACTION: &str = "mail.code.read";
const KIND: &str = "message";
/// The longest accepted permission in bytes. No signature of a longer one is checked.
const MAX_PERMISSION: usize = 64 * 1024;

type Ledger = SqliteLedger<AnchorRevocationAuthenticator>;

/// What the operator configures.
#[derive(Clone)]
pub struct Settings {
    /// The ledger file. It is created if it does not exist.
    pub ledger: PathBuf,
    /// Who may give permission for which mailbox.
    pub policy: TrustBinding,
    /// The signing identity of each caller, by its name in the gateway's configuration.
    pub callers: BTreeMap<String, Caller>,
    pub limits: Bounds,
}

/// The bounds of waits. None may be zero.
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub max_open: usize,
    pub max_open_per_caller: usize,
    pub max_lifetime_seconds: u64,
    pub max_revocation_age_seconds: u64,
}

/// An open wait, until [`Authority::end`]. The gate may have ended it before.
struct Watched {
    caller: String,
    /// The ID that stands for all messages of the mailbox.
    messages: String,
    /// The wall clock went back and the gate ended the wait.
    lost: bool,
}

/// Is told of failures.
pub type Log = Box<dyn FnMut(&dyn Display)>;

/// Judges with Handfest.
pub struct HandfestAuthority<C, M> {
    callers: BTreeMap<String, Caller>,
    reads: ResourceGate<Ledger, C>,
    waits: WaitGate<Ledger, C, M>,
    limits: Bounds,
    watched: BTreeMap<RegistrationId, Watched>,
    /// The wall clock went back and has not passed the old time, as far as is known.
    clock_went_back: bool,
    random: File,
    /// Is told of each failure. None holds anything of a request or a message.
    log: Log,
}

/// The reference to [`DEFINITION`], which a grant names in its `PROFILE` line.
///
/// # Panics
///
/// Never: the name is well formed, and a test reads it.
#[must_use]
pub fn definition() -> ProfileRef {
    let digest = ProfileDigest::sha256(DEFINITION);
    ProfileRef::new(DEFINITION_ID, digest).expect("a well-formed name")
}

impl<C: Clock + Clone, M: MonotonicClock> HandfestAuthority<C, M> {
    /// # Errors
    ///
    /// A limit is zero, the ledger cannot be opened, or the system gives no random numbers.
    pub fn open(
        settings: Settings,
        (clock, monotonic): (C, M),
        log: Log,
    ) -> Result<Self, Box<dyn Error>> {
        let limits = settings.limits;
        let (all, each) = (limits.max_open, limits.max_open_per_caller);
        let bounds = WaitLimits::new(all, each, limits.max_lifetime_seconds)
            .and_then(|bounds| bounds.with_max_revocation_age(limits.max_revocation_age_seconds))
            .map_err(|error| format!("the limits of waits: {error}"))?;
        let reads = resource_gate(&settings, clock.clone())?;
        let waits = WaitGate::new(
            resource_gate(&settings, clock)?,
            monotonic,
            bounds,
            ServerRevocations::StoredOnly,
        );
        Ok(Self {
            callers: settings.callers,
            reads,
            waits,
            limits,
            watched: BTreeMap::new(),
            clock_went_back: false,
            random: File::open("/dev/urandom")?,
            log,
        })
    }

    /// The caller with this name in the configuration. The program establishes the name, so one
    /// that is missing here is a fault of the setup, and nothing can be recorded for it.
    fn caller(&self, connection: &Connection) -> Result<Caller, Down> {
        let caller = self.callers.get(&connection.caller);
        caller.cloned().ok_or(Down)
    }

    fn down(&mut self, error: &LedgerError) -> Down {
        (self.log)(error);
        Down
    }

    /// The gate has ended every wait, and opens none until the clock has passed the old time. The
    /// first time, says so.
    fn clock_went_back(&mut self) -> Down {
        self.watched.values_mut().for_each(|wait| wait.lost = true);
        if !std::mem::replace(&mut self.clock_went_back, true) {
            (self.log)(&"the clock went back: every wait has ended");
        }
        Down
    }

    /// Handfest reports each ending once, with the result of the call that noticed it.
    fn note(&mut self, ended: &[Ended]) {
        let by_clock = |ended: &Ended| matches!(ended.cause, EndCause::ClockWentBack);
        if ended.iter().any(by_clock) {
            self.clock_went_back();
        }
    }

    /// Whether this caller may hold one more wait. A place is taken until the gateway ends the wait.
    /// The gate frees it as soon as it ends one, and a caller whose limit is used up could see by
    /// that that a message with a code has come.
    fn has_room(&self, caller: &str) -> bool {
        let of_caller = self.watched.values().filter(|wait| wait.caller == caller);
        self.watched.len() < self.limits.max_open
            && of_caller.count() < self.limits.max_open_per_caller
    }

    /// Records that the permission does not verify.
    fn refuse<T>(&mut self, caller: &Caller, operation: &Operation) -> Result<Judged<T>, Down> {
        match self.reads.refuse_unverified(caller, operation) {
            Ok(_) => Ok(Judged::Refused),
            Err(error) => Err(self.down(&error)),
        }
    }
}

impl<C: Clock + Clone, M: MonotonicClock> Authority for HandfestAuthority<C, M> {
    type Wait = RegistrationId;

    fn read<V, T>(
        &mut self,
        connection: &Connection,
        mailbox: &MailboxName,
        message: &MessageId,
        open: impl FnOnce() -> Option<V>,
        hand_over: impl FnOnce(V) -> T,
    ) -> Result<Judged<T>, Down> {
        let caller = self.caller(connection)?;
        let operation = operation(messages_of(mailbox) + message.as_str());
        let Some(chain) = verified(&connection.permission) else {
            return self.refuse(&caller, &operation);
        };
        let call = GateCall {
            chain: &chain,
            caller: &caller,
            operation: &operation,
            blinding: blinding(&mut self.random),
        };
        let view = |_: &Operation| View::open(open);
        let outcome = self
            .reads
            .enforce(call, view, |view, _| view.hand_over(hand_over));
        match outcome {
            Ok(GateOutcome::Permitted { used: Ok(used), .. }) => Ok(Judged::HandedOver(used)),
            Ok(GateOutcome::Refused(_)) => Ok(Judged::Refused),
            Err(error) => Err(self.down(&error)),
        }
    }

    fn register(
        &mut self,
        connection: &Connection,
        mailbox: &MailboxName,
    ) -> Result<Judged<RegistrationId>, Down> {
        let caller = self.caller(connection)?;
        if !self.has_room(&connection.caller) {
            return Err(Down);
        }
        // An ID that ends in a slash stands for all messages below it.
        let operation = operation(messages_of(mailbox));
        let Some(chain) = verified(&connection.permission) else {
            return self.refuse(&caller, &operation);
        };
        let Registering { outcome, ended } = self.waits.register(GateCall {
            chain: &chain,
            caller: &caller,
            operation: &operation,
            blinding: blinding(&mut self.random),
        });
        self.note(&ended);
        match outcome {
            Ok(id) => {
                self.clock_went_back = false;
                let wait = Watched {
                    caller: connection.caller.clone(),
                    messages: operation.resource_id,
                    lost: false,
                };
                self.watched.insert(id, wait);
                Ok(Judged::HandedOver(id))
            }
            Err(NotRegistered::Refused(_)) => Ok(Judged::Refused),
            Err(NotRegistered::LedgerUnknown(error)) => Err(self.down(&error)),
            Err(NotRegistered::ClockWentBack) => Err(self.clock_went_back()),
            // The permission was not judged and nothing is recorded, so this is no refusal.
            Err(
                NotRegistered::TooManyOpen
                | NotRegistered::TooManyForCaller
                | NotRegistered::Revocations(_),
            ) => Err(Down),
        }
    }

    fn deliver<V, T>(
        &mut self,
        wait: RegistrationId,
        message: &MessageId,
        open: impl FnOnce() -> Option<V>,
        hand_over: impl FnOnce(V) -> T,
    ) -> Result<Judged<T>, Down> {
        let Some(watched) = self.watched.get(&wait) else {
            return Ok(Judged::Refused);
        };
        let event = Event {
            resource_id: &(watched.messages.clone() + message.as_str()),
            blinding: blinding(&mut self.random),
        };
        let view = |_: &Operation| View::open(open);
        let Attempt { outcome, ended } = self
            .waits
            .deliver(wait, event, view, |view, _| view.hand_over(hand_over));
        self.note(&ended);
        match outcome {
            Outcome::Used { used: Ok(used), .. } => Ok(Judged::HandedOver(used)),
            Outcome::Refused(_) => Ok(Judged::Refused),
            Outcome::NotAttempted(cause) => match cause {
                NotAttempted::NotOpen | NotAttempted::Lapsed | NotAttempted::Unwatched => {
                    Ok(Judged::Refused)
                }
                NotAttempted::ClockWentBack => Err(self.clock_went_back()),
                NotAttempted::Revocations(_) => Err(Down),
            },
            Outcome::Withheld { cause, .. } => match cause {
                Withholding::ClockWentBack => Err(self.clock_went_back()),
                Withholding::Cancelled | Withholding::Lapsed | Withholding::Judgment(_) => {
                    Ok(Judged::Refused)
                }
                // The use is charged and the message is lost to this wait. Only a caller with a
                // permit gets here, so saying so tells nobody of a message they may not know of.
                Withholding::StaleSourceReading
                | Withholding::StaleStoredRevocations
                | Withholding::FactSourceFailed => Err(Down),
            },
            Outcome::LedgerUnknown(error) => Err(self.down(&error)),
        }
    }

    fn check(&mut self) -> Result<(), Down> {
        let random = &mut self.random;
        let report = self.waits.check(|_| blinding(random));
        self.note(&report.ended);
        match report.ledger_failure {
            Some(error) => Err(self.down(&error)),
            None => Ok(()),
        }
    }

    fn end(&mut self, wait: RegistrationId) -> Result<(), Down> {
        let _ = self.waits.canceller().cancel_by_server(wait);
        match self.watched.remove(&wait) {
            Some(Watched { lost: true, .. }) => Err(Down),
            _ => Ok(()),
        }
    }
}

/// What the core opened for one message. No grant under [`DEFINITION`] can ask for a fact.
struct View<V>(Option<V>);

impl<V> View<V> {
    fn open(open: impl FnOnce() -> Option<V>) -> Result<Self, ViewUnavailable> {
        open().map(|value| Self(Some(value))).ok_or(ViewUnavailable)
    }

    fn hand_over<T>(&mut self, hand_over: impl FnOnce(V) -> T) -> Result<T, Infallible> {
        let value = self.0.take().expect("a gate runs the use once");
        Ok(hand_over(value))
    }
}

impl<V> FactProvider for View<V> {
    fn observe(&mut self, _: &FactQuery<'_>) -> Result<ProfileFacts, FactsUnavailable> {
        Ok(ProfileFacts::new())
    }
}

fn messages_of(mailbox: &MailboxName) -> String {
    format!("mailbox/{}/", mailbox.as_str())
}

fn operation(resource_id: String) -> Operation {
    Operation {
        action: ACTION.into(),
        resource_kind: KIND.into(),
        resource_id,
    }
}

/// The grants of a permission, if each signature holds. The gate judges everything else.
fn verified(permission: &str) -> Option<Vec<VerifiedMandate>> {
    if permission.len() > MAX_PERMISSION {
        return None;
    }
    let grants: Vec<SignedMandate> = serde_json::from_str(permission).ok()?;
    verify_mandate_envelopes(&grants).ok()
}

fn blinding(random: &mut File) -> EvidenceBlinding {
    let mut bytes = [0; 32];
    let read = random.read_exact(&mut bytes);
    read.expect("the open random device gives bytes");
    EvidenceBlinding::new(bytes)
}

fn resource_gate<C: Clock>(
    settings: &Settings,
    clock: C,
) -> Result<ResourceGate<Ledger, C>, LedgerError> {
    let authenticator = AnchorRevocationAuthenticator::default_registry();
    let ledger = SqliteLedger::open(&settings.ledger)?.with_revocation_authenticator(authenticator);
    let policy = settings.policy.clone();
    let gate = ResourceGate::new(policy, definition(), DEFINITION, ledger, clock);
    Ok(gate.expect("a valid definition, which a test reads"))
}
