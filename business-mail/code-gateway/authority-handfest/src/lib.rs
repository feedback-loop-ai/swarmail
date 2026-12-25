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
    Attempt, Clock, Event, FactProvider, FactQuery, FactsUnavailable, GateCall, GateOutcome,
    MonotonicClock, NotAttempted, NotRegistered, Operation, Outcome, Registering, ResourceGate,
    ServerRevocations, ViewUnavailable, WaitGate, Withholding, verify_mandate_envelopes,
};
pub use handfest_pep::{Caller, RegistrationId, WaitLimits};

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
    pub limits: WaitLimits,
}

/// Judges with Handfest.
pub struct HandfestAuthority<C, M> {
    callers: BTreeMap<String, Caller>,
    reads: ResourceGate<Ledger, C>,
    waits: WaitGate<Ledger, C, M>,
    /// The watched ID of each wait until [`Authority::end`]. The gate may have ended it before.
    watched: BTreeMap<RegistrationId, String>,
    random: File,
    /// Is told of each failure of the ledger. None holds anything of a request or a message.
    log: Box<dyn FnMut(&LedgerError)>,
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
    /// The ledger cannot be opened, or the system gives no random numbers.
    pub fn open(
        settings: Settings,
        (clock, monotonic): (C, M),
        log: Box<dyn FnMut(&LedgerError)>,
    ) -> Result<Self, Box<dyn Error>> {
        let reads = resource_gate(&settings, clock.clone())?;
        let waits = WaitGate::new(
            resource_gate(&settings, clock)?,
            monotonic,
            settings.limits,
            ServerRevocations::StoredOnly,
        );
        Ok(Self {
            callers: settings.callers,
            reads,
            waits,
            watched: BTreeMap::new(),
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
        // An ID that ends in a slash stands for all messages below it.
        let operation = operation(messages_of(mailbox));
        let Some(chain) = verified(&connection.permission) else {
            return self.refuse(&caller, &operation);
        };
        let Registering { outcome, .. } = self.waits.register(GateCall {
            chain: &chain,
            caller: &caller,
            operation: &operation,
            blinding: blinding(&mut self.random),
        });
        match outcome {
            Ok(id) => {
                self.watched.insert(id, operation.resource_id);
                Ok(Judged::HandedOver(id))
            }
            Err(NotRegistered::Refused(_)) => Ok(Judged::Refused),
            Err(NotRegistered::LedgerUnknown(error)) => Err(self.down(&error)),
            // The permission was not judged and nothing is recorded, so this is no refusal.
            Err(
                NotRegistered::ClockWentBack
                | NotRegistered::TooManyOpen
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
            resource_id: &(watched.clone() + message.as_str()),
            blinding: blinding(&mut self.random),
        };
        let view = |_: &Operation| View::open(open);
        let Attempt { outcome, .. } = self
            .waits
            .deliver(wait, event, view, |view, _| view.hand_over(hand_over));
        match outcome {
            Outcome::Used { used: Ok(used), .. } => Ok(Judged::HandedOver(used)),
            Outcome::Refused(_) => Ok(Judged::Refused),
            Outcome::NotAttempted(cause) => match cause {
                NotAttempted::NotOpen
                | NotAttempted::Lapsed
                | NotAttempted::ClockWentBack
                | NotAttempted::Unwatched => Ok(Judged::Refused),
                NotAttempted::Revocations(_) => Err(Down),
            },
            Outcome::Withheld { cause, .. } => match cause {
                Withholding::Cancelled
                | Withholding::ClockWentBack
                | Withholding::Lapsed
                | Withholding::Judgment(_) => Ok(Judged::Refused),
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
        report
            .ledger_failure
            .map_or(Ok(()), |error| Err(self.down(&error)))
    }

    fn end(&mut self, wait: RegistrationId) {
        let _ = self.waits.canceller().cancel_by_server(wait);
        self.watched.remove(&wait);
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
