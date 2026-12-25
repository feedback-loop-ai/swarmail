//! The course of a read and of a wait.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::time::Duration;

use crate::names::{Code, MailboxName, MessageId};
use crate::ports::{Arrival, Authority, Connection, Down, Judged, Mailbox};
use crate::turns::Turns;

/// Everything that a caller can be told. One value has one form on each interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Code {
        message: MessageId,
        code: Code,
    },
    /// The one refusal, whatever the reason (G-03).
    Refused,
    /// The mail server or the authority could not answer (G-04).
    Unavailable,
    /// The request has no accepted form. Nothing was judged.
    BadRequest,
    /// A wait passed without a code for this caller.
    Ended,
}

/// A read as the request states it, unchecked.
#[derive(Debug, Clone, Copy)]
pub struct ReadRequest<'a> {
    pub mailbox: &'a str,
    pub message: &'a str,
}

/// A wait as the request states it, unchecked.
#[derive(Debug, Clone, Copy)]
pub struct WaitRequest<'a> {
    pub mailbox: &'a str,
    pub timeout: Duration,
}

/// Names one waiting request, in the order in which they opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WaitId(u64);

/// What a request to wait gets at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WaitStart {
    /// The answer follows through the [`Outlet`].
    Waiting(WaitId),
    Answered(Answer),
}

/// The connections of the callers who wait. What it is given has left the gateway.
pub trait Outlet {
    fn send(&mut self, wait: WaitId, answer: Answer);
}

struct Waiting<W> {
    registered: W,
    mailbox: MailboxName,
    deadline: Duration,
    /// A message that came for it was left out.
    missed: bool,
}

/// An arrival that is still to be offered to the waits which opened before it.
struct Pending {
    message: MessageId,
    /// The first wait that opened after it was taken.
    before: WaitId,
}

/// The operator's limits.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub longest_wait: Duration,
    /// How long after one check for revocations the next is due. At most the maximum revocation age.
    pub check_every: Duration,
    /// How much longer a wait may last while messages that came for it are still to be offered.
    pub overtime: Duration,
    /// How many messages of one mailbox may stand in line for its waits. Further ones are left out,
    /// and a wait that ends without a code then says `unavailable`.
    pub backlog: usize,
}

/// The gateway over one authority and one mailbox. There is none without an authority (G-14).
pub struct Gateway<A: Authority, M> {
    authority: A,
    mailbox: M,
    limits: Limits,
    /// When the authority was last asked for revocations, and whether it answered.
    checked: Option<(Duration, Result<(), Down>)>,
    next: WaitId,
    waits: BTreeMap<WaitId, Waiting<A::Wait>>,
    /// By mailbox.
    pending: Turns<Pending>,
}

impl<A: Authority, M: Mailbox> Gateway<A, M> {
    /// Starts to observe the mailbox, so that no wait opens before that.
    ///
    /// # Errors
    ///
    /// The mail server could not answer.
    pub fn new(authority: A, mut mailbox: M, limits: Limits) -> Result<Self, Down> {
        mailbox.arrivals()?;
        Ok(Self {
            authority,
            mailbox,
            limits,
            checked: None,
            next: WaitId(0),
            waits: BTreeMap::new(),
            pending: Turns::default(),
        })
    }

    /// Answers one read.
    pub fn read(&mut self, connection: &Connection, request: ReadRequest<'_>) -> Answer {
        let names = MailboxName::parse(request.mailbox).zip(MessageId::parse(request.message));
        let Some((mailbox, message)) = names else {
            return Answer::BadRequest;
        };
        let down = Cell::new(false);
        let open = || match code_of(&self.mailbox, mailbox.as_str(), &message) {
            Ok(code) => code,
            Err(Down) => {
                down.set(true);
                None
            }
        };
        let hand_over = |code| Answer::Code {
            message: message.clone(),
            code,
        };
        let judged = self
            .authority
            .read(connection, &mailbox, &message, open, hand_over);
        match judged {
            Ok(Judged::HandedOver(answer)) => answer,
            Ok(Judged::Refused) if !down.get() => Answer::Refused,
            Ok(Judged::Refused) | Err(Down) => Answer::Unavailable,
        }
    }

    /// Opens a wait for the next code that arrives in a mailbox. `now` is a monotonic time.
    ///
    /// What the mail server has shown before is for the earlier waits, and never for this one. A message that it accepted a moment ago and has not shown yet counts as the next.
    pub fn wait(
        &mut self,
        connection: &Connection,
        request: WaitRequest<'_>,
        now: Duration,
    ) -> WaitStart {
        let timed = !request.timeout.is_zero() && request.timeout <= self.limits.longest_wait;
        let Some(mailbox) = MailboxName::parse(request.mailbox).filter(|_| timed) else {
            return WaitStart::Answered(Answer::BadRequest);
        };
        if self.take_arrivals().is_err() {
            return WaitStart::Answered(Answer::Unavailable);
        }
        match self.authority.register(connection, &mailbox) {
            Ok(Judged::HandedOver(registered)) => {
                let id = self.next;
                self.next = WaitId(id.0 + 1);
                let deadline = now.saturating_add(request.timeout);
                let waiting = Waiting {
                    registered,
                    mailbox,
                    deadline,
                    missed: false,
                };
                self.waits.insert(id, waiting);
                WaitStart::Waiting(id)
            }
            Ok(Judged::Refused) => WaitStart::Answered(Answer::Refused),
            Err(Down) => WaitStart::Answered(Answer::Unavailable),
        }
    }

    /// The gateway's regular work: ends what was revoked if a check is due, offers one message that
    /// arrived, and answers the waits whose time has passed. Call it often, with a monotonic time.
    /// It returns whether more messages are ready to be offered. One call opens no more than one, so
    /// that much mail for one mailbox holds up neither a check nor another caller. The mailboxes have
    /// their turns.
    ///
    /// A wait that was revoked is answered at its own time and not before. Otherwise the moment of
    /// the answer would tell a caller whose limit is used up that a message with a code has come.
    /// Messages that came in time and are still to be offered make every wait of the mailbox last
    /// longer, up to [`Limits::overtime`].
    pub fn tick(&mut self, now: Duration, outlet: &mut dyn Outlet) -> bool {
        let checked = self.check(now);
        let offered = self.take_arrivals().and_then(|()| self.offer(outlet));
        let more = offered.is_ok() && !self.pending.is_empty();
        let healthy = checked.is_ok() && offered.is_ok();
        let mut over = Vec::new();
        for (id, wait) in self.waits.iter().filter(|(_, wait)| wait.deadline <= now) {
            let mut messages = self.pending.of(wait.mailbox.as_str());
            let unseen = messages.any(|pending| *id < pending.before);
            let last = wait.deadline.saturating_add(self.limits.overtime);
            if !healthy || !unseen || last <= now {
                over.push((*id, healthy && !unseen && !wait.missed));
            }
        }
        for (id, saw_all) in over {
            let sound = self.end(id).is_ok();
            let answer = if saw_all && sound {
                Answer::Ended
            } else {
                Answer::Unavailable
            };
            outlet.send(id, answer);
        }
        more
    }

    /// The result of the last check, after a new one if it is due.
    fn check(&mut self, now: Duration) -> Result<(), Down> {
        let due = |last: Duration| now.saturating_sub(last) >= self.limits.check_every;
        match self.checked {
            Some((last, result)) if !due(last) => result,
            _ => {
                let result = self.authority.check();
                self.checked = Some((now, result));
                result
            }
        }
    }

    /// Ends a wait whose caller has gone.
    pub fn close(&mut self, id: WaitId) {
        // Nobody is told how it ended.
        let _ = self.end(id);
    }

    fn end(&mut self, id: WaitId) -> Result<(), Down> {
        let wait = self.waits.remove(&id);
        wait.map_or(Ok(()), |wait| self.authority.end(wait.registered))
    }

    fn take_arrivals(&mut self) -> Result<(), Down> {
        let before = self.next;
        for Arrival { mailbox, message } in self.mailbox.arrivals()? {
            // A message for which nobody waits needs no turn.
            let waits = self.waits.values_mut();
            let mut concerned = waits.filter(|wait| wait.mailbox.as_str() == mailbox);
            if self.pending.count(&mailbox) >= self.limits.backlog {
                concerned.for_each(|wait| wait.missed = true);
            } else if concerned.next().is_some() {
                self.pending.push(&mailbox, Pending { message, before });
            }
        }
        Ok(())
    }

    /// Offers the next pending message for which there are waits to each of them. One that the mail
    /// server cannot give now stays the first of its mailbox.
    fn offer(&mut self, outlet: &mut dyn Outlet) -> Result<(), Down> {
        while let Some((mailbox, Pending { message, before })) = self.pending.take() {
            let concerned = self.waits.range(..before);
            let concerned = concerned.filter(|(_, wait)| wait.mailbox.as_str() == mailbox);
            let concerned: Vec<_> = concerned.map(|(id, wait)| (*id, wait.registered)).collect();
            if concerned.is_empty() {
                continue;
            }
            let code = match code_of(&self.mailbox, &mailbox, &message) {
                Ok(code) => code,
                Err(Down) => {
                    self.pending.put_back(&mailbox, Pending { message, before });
                    return Err(Down);
                }
            };
            let Some(code) = code else { return Ok(()) };
            for (id, registered) in concerned {
                let hand_over = |code| {
                    let message = message.clone();
                    outlet.send(id, Answer::Code { message, code });
                };
                let open = || Some(code.clone());
                match self
                    .authority
                    .deliver(registered, &message, open, hand_over)
                {
                    Ok(Judged::HandedOver(())) => self.close(id),
                    // An answer now would tell a caller that a message with a code has come, although
                    // nobody has judged whether it may know. The wait goes on without this message:
                    // whether its use was charged is unknown, so it is not tried again.
                    Ok(Judged::Refused) | Err(Down) => {}
                }
            }
            return Ok(());
        }
        Ok(())
    }
}

/// The one code of a message, if the message is in this mailbox.
fn code_of(store: &impl Mailbox, mailbox: &str, message: &MessageId) -> Result<Option<Code>, Down> {
    let stored = store.message(message)?;
    let stored = stored.filter(|stored| stored.mailbox == mailbox);
    Ok(stored.and_then(|stored| Code::only(&stored.codes)))
}
