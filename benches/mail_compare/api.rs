//! Protocol 4's API section (accepted decision 0132 §6, story B): fill, the
//! authored fixture ledger, the closed-loop cell scheduler and the exact
//! checks, for any surface whose operations are given as closures. The
//! native surface drives the shared clients (`clients/`); the eval crate's
//! `api-mcp` drives the same scheduler over MCP calls.
//!
//! What a row means (spec AC5, AC9): a planned operation is `started` once
//! a worker took its index before the cell's absolute deadline, and every
//! started operation ends in exactly one terminal row: `exact`,
//! `inexact_fidelity`, `wrong_result`, `failed` or `timeout`. Untaken slots
//! are `unstarted`. Planned = started + unstarted; started = exact +
//! failures (inexact counted with the failures, its latency kept apart).
//! Quantiles are nearest rank over exact successes only.

use crate::clients::{
    self, Capability, ClearScope, Family, Fetched, Method, OpError, Operation, Scope, Spend,
    Summary, Surface,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use tokio::time::Instant;

/// The store fill levels (0132 §6.4).
pub const FILLS: [u32; 4] = [0, 1_000, 10_000, 100_000];
/// Client concurrency (0132 §6.5, acceptance answer 1).
pub const CONCURRENCY: [u32; 3] = [1, 8, 32];
/// Warmup operations per cell, a cell total, discarded (0132 §6.5).
pub const WARMUP: u32 = 20;
/// Measured operations per cell (0132 §6.5).
pub const MEASURED: u32 = 100;
/// A cell's measured window ends at this absolute deadline or at its last
/// operation, whichever comes first; its warmup has its own of the same.
pub const CELL_DEADLINE: Duration = Duration::from_secs(5);
/// A fill level not confirmed retained by then is `fill_not_reached`.
pub const FILL_DEADLINE: Duration = Duration::from_secs(300);
/// Reused SMTP sessions that send the fill (0132 §6.4).
pub const FILL_SESSIONS: usize = 8;
/// Background recipients the fill goes to, round robin (0132 §6.4).
pub const BACKGROUND: u32 = 100;
/// Mail of the measured recipient (0132 §6.1's K).
pub const K: u32 = 10;
/// Survivors beside each delete cell's victims, and the size of each
/// recipient-clear scope and of the sentinel scope.
pub const SURVIVORS: u32 = 10;
/// The label of the fixed link (the eval fixture's own template).
pub const LINK_LABEL: &str = "Confirm your account:";
/// The fixtures' sender.
pub const SENDER: &str = "sender@api.mail-compare.invalid";
/// The ceiling every launch keeps below (0132 §2.4).
pub const CAP: u64 = 150_000;

/// What a fixture is for (spec "Data model").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// The stable ten-message set every read cell reads.
    Read,
    /// A delete cell's warmup or measured victim.
    Victim,
    /// Mail beside the victims that must survive.
    Survivor,
    /// A recipient-clear cell's own ten-message scope.
    ClearScope,
    /// The ten-message scope no clear may touch.
    Sentinel,
    /// A future wait's own message, authored at its attempt (MCP).
    Future,
}

/// One authored fixture: everything an exact check compares, written before
/// the server sees it, and the id the server gave it once resolved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Authored {
    pub token: String,
    pub role: Role,
    pub scope: Scope,
    pub subject: String,
    pub from: String,
    pub text: String,
    pub html: String,
    pub code: String,
    pub link: String,
    pub id: Option<String>,
}

/// SplitMix64, as the wire corpus uses it.
fn mix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The `code_link` corpus kind (0132 §6.5): a multipart message built from
/// the eval fixture's templates, with one six-digit code and one link under
/// [`LINK_LABEL`]. The token carries five digits, so the code is the only
/// six-digit run of the text. Deterministic in `(seed, role, n)`.
pub fn author(seed: u64, role: Role, n: u32, scope: &Scope) -> Authored {
    let letter = match role {
        Role::Read => 'r',
        Role::Victim => 'v',
        Role::Survivor => 's',
        Role::ClearScope => 'c',
        Role::Sentinel => 'n',
        Role::Future => 'f',
    };
    let token = format!("apx{letter}{n:05}q");
    let mut state = seed ^ u64::from(n).wrapping_mul(0xA24B_AED4_963E_E407) ^ (letter as u64);
    let code = format!("{}", 100_000 + mix(&mut state) % 900_000);
    let link = format!("http://app.api.mail-compare.invalid/confirm/{token}");
    let subject = format!("api-fixture {token} verify your account");
    let text = format!(
        "Hello {local},\n\nYour verification code is {code}.\n\n{LINK_LABEL} {link}\n\nReference {token}.\n",
        local = scope.local()
    );
    let html = format!(
        "<p>Hello {local},</p><p>Your verification code is <b>{code}</b>.</p><p>{LINK_LABEL} <a href=\"{link}\">{link}</a></p><p>Reference {token}.</p>",
        local = scope.local()
    );
    Authored {
        token,
        role,
        scope: scope.clone(),
        subject,
        from: SENDER.to_owned(),
        text,
        html,
        code,
        link,
        id: None,
    }
}

/// The RFC 5322 bytes of an authored fixture, CRLF throughout.
pub fn fixture_bytes(a: &Authored) -> Vec<u8> {
    let b = format!("b-{}", a.token);
    let crlf = |s: &str| s.replace('\n', "\r\n");
    format!(
        "From: <{from}>\r\nTo: <{to}>\r\nSubject: {subject}\r\nMessage-ID: <{token}@api.mail-compare.invalid>\r\nDate: Wed, 28 Oct 2026 00:00:00 +0000\r\nMIME-Version: 1.0\r\nContent-Type: multipart/alternative; boundary=\"{b}\"\r\n\r\n--{b}\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{text}\r\n--{b}\r\nContent-Type: text/html; charset=utf-8\r\n\r\n{html}\r\n--{b}--\r\n",
        from = a.from,
        to = a.scope.address,
        subject = a.subject,
        token = a.token,
        text = crlf(&a.text),
        html = a.html,
    )
    .into_bytes()
}

/// The measured recipient's scope.
pub fn read_scope() -> Scope {
    Scope::new("apiread00x")
}

/// Background recipient `n` (0..100), never a measured one.
pub fn background_scope(n: u32) -> Scope {
    Scope::new(&format!("apibg{n:05}x"))
}

/// The sentinel scope no recipient clear may touch.
pub fn sentinel_scope() -> Scope {
    Scope::new("apisent00x")
}

/// Delete cell `c`'s own scope (victims and survivors).
pub fn delete_scope(c: u32) -> Scope {
    Scope::new(&format!("apidel{c:04}x"))
}

/// Recipient-clear cell `c`'s scope `s`.
pub fn clear_scope(c: u32, s: u32) -> Scope {
    Scope::new(&format!("apiclr{c:01}{s:04}x"))
}

/// One planned cell: an operation at a concurrency, or the one global clear.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedCell {
    pub operation: Operation,
    /// `None` for the global clear: one invocation, no replication.
    pub concurrency: Option<u32>,
    pub warmup: u32,
    pub planned: u32,
    /// Clears only: what the documented clear removes.
    pub scope: Option<ClearScope>,
    /// Destructive cells: their index among their operation's cells, which
    /// names their own fixture scope.
    pub ordinal: u32,
}

impl PlannedCell {
    /// `list.c8`, `clear.all`.
    pub fn name(&self) -> String {
        match self.concurrency {
            Some(c) => format!("{}.c{c}", self.operation.name()),
            None => format!("{}.all", self.operation.name()),
        }
    }
}

/// A (target, surface, operation) cell that is published without a
/// measurement: its capability and why.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapabilityRow {
    pub operation: Operation,
    pub status: String,
    pub detail: String,
    pub cites: Vec<String>,
}

fn cite_list(c: &Capability) -> Vec<String> {
    c.cites()
        .iter()
        .map(|c| format!("{} :: {}", c.doc, c.needle))
        .collect()
}

/// The fixed order of a launch's cells (spec AC5, AC6): every read cell at
/// every concurrency, then the future wait (MCP only), then deletes, then
/// recipient clears, then the single global clear where that is the
/// narrowest documented clear. An operation that is not supported is a
/// published capability row, never a cell.
pub fn plan_cells(
    surface: Surface,
    capability: impl Fn(Operation) -> Capability,
) -> (Vec<PlannedCell>, Vec<CapabilityRow>) {
    let mut cells = Vec::new();
    let mut rows = Vec::new();
    let mut ops = vec![
        Operation::List,
        Operation::Search,
        Operation::Get,
        Operation::ExtractCode,
        Operation::ExtractLink,
    ];
    if surface == Surface::Mcp {
        ops.push(Operation::Wait);
    }
    ops.extend([Operation::Delete, Operation::Clear]);
    for op in ops {
        let cap = capability(op);
        if !cap.supported() {
            let detail = match &cap {
                Capability::NotSupported { reason, .. } => (*reason).to_owned(),
                Capability::NotInspected { why } => (*why).to_owned(),
                other => other.status().to_owned(),
            };
            rows.push(CapabilityRow {
                operation: op,
                status: cap.status().to_owned(),
                detail,
                cites: cite_list(&cap),
            });
            continue;
        }
        if op == Operation::Clear && cap.scope() == Some(ClearScope::All) {
            cells.push(PlannedCell {
                operation: op,
                concurrency: None,
                warmup: 0,
                planned: 1,
                scope: Some(ClearScope::All),
                ordinal: 0,
            });
            continue;
        }
        for (ordinal, c) in CONCURRENCY.into_iter().enumerate() {
            cells.push(PlannedCell {
                operation: op,
                concurrency: Some(c),
                warmup: WARMUP,
                planned: MEASURED,
                scope: cap.scope(),
                ordinal: ordinal as u32,
            });
        }
    }
    (cells, rows)
}

/// Every fixture the plan needs before its first cell, authored now and
/// independently of any response (spec AC3): the read set, each delete
/// cell's victims and survivors, each recipient-clear cell's scopes and the
/// sentinel. Future-wait fixtures are authored at their own attempts.
pub fn plan_fixtures(seed: u64, cells: &[PlannedCell]) -> Vec<Authored> {
    let mut out = Vec::new();
    let mut n = 0u32;
    let mut push = |out: &mut Vec<Authored>, role, scope: &Scope| {
        out.push(author(seed, role, n, scope));
        n += 1;
    };
    let reads = cells
        .iter()
        .any(|c| !c.operation.destructive() && c.operation != Operation::Wait);
    let destructive = cells.iter().any(|c| c.operation.destructive());
    if reads || destructive {
        for _ in 0..K {
            push(&mut out, Role::Read, &read_scope());
        }
    }
    for c in cells.iter().filter(|c| c.operation == Operation::Delete) {
        let scope = delete_scope(c.ordinal);
        for _ in 0..c.warmup + c.planned {
            push(&mut out, Role::Victim, &scope);
        }
        for _ in 0..SURVIVORS {
            push(&mut out, Role::Survivor, &scope);
        }
    }
    let recipient_clears: Vec<&PlannedCell> = cells
        .iter()
        .filter(|c| c.operation == Operation::Clear && c.scope == Some(ClearScope::Recipient))
        .collect();
    for c in &recipient_clears {
        for s in 0..c.warmup + c.planned {
            let scope = clear_scope(c.ordinal, s);
            for _ in 0..SURVIVORS {
                push(&mut out, Role::ClearScope, &scope);
            }
        }
    }
    if !recipient_clears.is_empty() {
        for _ in 0..SURVIVORS {
            push(&mut out, Role::Sentinel, &sentinel_scope());
        }
    }
    out
}

/// Every message the launch will hold beyond its fill: the fixtures, plus
/// one per future-wait attempt (warmup and measured). Computed before
/// launch, so fill plus this stays below the cap (spec AC6).
pub fn fixture_growth(seed: u64, cells: &[PlannedCell]) -> u64 {
    let waits: u64 = cells
        .iter()
        .filter(|c| c.operation == Operation::Wait)
        .map(|c| u64::from(c.warmup + c.planned))
        .sum();
    plan_fixtures(seed, cells).len() as u64 + waits
}

/// Refuse a fill whose total would reach the cap: pruning is never worked
/// around, it is kept from happening.
pub fn within_cap(fill: u32, growth: u64) -> Result<(), String> {
    let total = u64::from(fill) + growth;
    if total < CAP {
        Ok(())
    } else {
        Err(format!(
            "fill {fill} plus {growth} fixtures is {total}, not below the cap {CAP}"
        ))
    }
}

/// How one started operation ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum Outcome {
    Exact,
    /// A discrepancy v3's fidelity records already document: its latency is
    /// kept, unranked, and the cell is not at equal results.
    InexactFidelity {
        detail: String,
    },
    WrongResult {
        detail: String,
    },
    Failed {
        reason: String,
    },
    /// The operation's budget ran out with its request unresolved: the
    /// server may still have acted on it.
    Timeout,
}

impl Outcome {
    pub fn class(&self) -> &'static str {
        match self {
            Outcome::Exact => "exact",
            Outcome::InexactFidelity { .. } => "inexact_fidelity",
            Outcome::WrongResult { .. } => "wrong_result",
            Outcome::Failed { .. } => "failed",
            Outcome::Timeout => "timeout",
        }
    }
}

/// An operation error as an outcome.
pub fn from_error(e: OpError) -> Outcome {
    match e {
        OpError::Timeout => Outcome::Timeout,
        // The read answered, with another message: a wrong result.
        OpError::WrongId => Outcome::WrongResult {
            detail: "a different id".into(),
        },
        other => Outcome::Failed {
            reason: other.reason(),
        },
    }
}

/// What an operation closure hands back.
#[derive(Debug, Clone)]
pub struct Done {
    pub outcome: Outcome,
    pub spend: Spend,
    /// A future wait's instants (MCP only).
    pub wait: Option<WaitTimes>,
}

impl Done {
    pub fn of(outcome: Outcome, spend: Spend) -> Done {
        Done {
            outcome,
            spend,
            wait: None,
        }
    }
}

/// A future wait's instants, all on the run's one monotonic clock (spec
/// AC7): the wait call's start and return, the SMTP send's start and its
/// `250`. `ack_to_return_ns` is signed: a return before the acknowledgement
/// is kept as the negative offset it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitTimes {
    pub call_ns: u64,
    pub send_ns: u64,
    pub ack_ns: Option<u64>,
    pub return_ns: u64,
    pub ack_to_return_ns: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Warmup,
    Measured,
}

/// One terminal row: one started operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpRow {
    pub phase: Phase,
    pub index: u32,
    pub worker: u32,
    pub start_ns: u64,
    pub end_ns: u64,
    #[serde(flatten)]
    pub outcome: Outcome,
    pub requests: u32,
    pub bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait: Option<WaitTimes>,
}

/// One phase of one cell, as the scheduler ran it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Ran {
    pub rows: Vec<OpRow>,
    pub planned: u32,
    pub started: u32,
    pub unstarted: u32,
    /// The client's own interval: the instant before the first index was
    /// offered and the instant the last worker returned.
    pub start_ns: u64,
    pub end_ns: u64,
    /// Mutation uncertainty (spec AC5, R1): a delete, clear or future wait
    /// ended in a timeout or a transport loss after dispatch, so the store
    /// may or may not hold its effect. A read's timeout never sets it: the
    /// read keeps its terminal row and later cells still measure.
    pub unresolved: bool,
    /// Local cancellation was not proved within [`CANCEL_BOUND`] of the
    /// deadline: a worker did not return when its operation was dropped.
    /// The chunk cannot be complete and its owner tears the target down.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cancel_unproved: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// How long, past a cell's deadline, its workers have to return once their
/// in-flight operations are dropped (spec AC5): outside measurement.
pub const CANCEL_BOUND: Duration = Duration::from_secs(5);

/// Whether `op` changes the store when it acts: a delete, a clear, or a
/// future wait, whose SMTP delivery is part of the operation.
pub fn mutates(op: Operation) -> bool {
    matches!(op, Operation::Delete | Operation::Clear | Operation::Wait)
}

/// Whether `outcome` leaves `op`'s effect unknown (spec AC5, R1): a
/// mutating operation that timed out, lost its transport after dispatch, or
/// whose SMTP delivery was ambiguous. A completed refusal (a status, a busy
/// or rate-limit answer, a refused fixture) is a known non-effect, and no
/// read is ever uncertain.
pub fn uncertain(op: Operation, outcome: &Outcome) -> bool {
    mutates(op)
        && match outcome {
            Outcome::Timeout => true,
            Outcome::Failed { reason } => {
                matches!(reason.as_str(), "transport" | "fixture_ambiguous")
            }
            _ => false,
        }
}

/// Whether `row` of an `op` cell leaves its effect unknown: [`uncertain`],
/// except that a future wait whose delivery's `250` was observed is a known
/// effect however its wait side ended — cut at the cell's deadline, timed
/// out or lost — since the ledger expects that message (review finding 2).
/// Only a wait whose send went unanswered stays uncertain.
pub fn unresolved(op: Operation, row: &OpRow) -> bool {
    let acked = op == Operation::Wait && row.wait.as_ref().is_some_and(|w| w.ack_ns.is_some());
    !acked && uncertain(op, &row.outcome)
}

/// A boxed operation future.
pub type OpFuture = Pin<Box<dyn Future<Output = Done> + Send>>;

/// The run's monotonic clock (the wire driver's own `Clock` shape, kept
/// here so the eval crate compiles this module without the driver's).
#[derive(Debug, Clone, Copy)]
pub struct Clock(pub std::time::Instant);

impl Clock {
    pub fn now_ns(&self) -> u64 {
        self.0.elapsed().as_nanos() as u64
    }
}

/// Run `planned` operations on `workers` closed-loop workers, each taking
/// the next index from one shared queue, until the queue is empty or the
/// absolute deadline `budget` from now passes. A worker never starts an
/// index at or after the deadline, and every operation gets only what
/// remains of it: one still in flight at the deadline is dropped there
/// (cancelled, its connection discarded with it) and ends as a `timeout`
/// row. Every taken index ends in exactly one row; only untaken indices are
/// unstarted.
pub async fn run_cell<F>(
    clock: Clock,
    phase: Phase,
    workers: u32,
    planned: u32,
    budget: Duration,
    op: Arc<F>,
) -> Ran
where
    F: Fn(u32, u32, Instant) -> OpFuture + Send + Sync + 'static,
{
    run_cell_bounded(clock, phase, workers, planned, budget, CANCEL_BOUND, op).await
}

/// [`run_cell`] with an explicit local-cancellation bound. Every start is
/// recorded in one append-only ledger before its operation runs, so a
/// worker that fails to return within `cancel` of the deadline still leaves
/// its start a terminal `timeout` row, and the phase is marked
/// [`Ran::cancel_unproved`].
pub async fn run_cell_bounded<F>(
    clock: Clock,
    phase: Phase,
    workers: u32,
    planned: u32,
    budget: Duration,
    cancel: Duration,
    op: Arc<F>,
) -> Ran
where
    F: Fn(u32, u32, Instant) -> OpFuture + Send + Sync + 'static,
{
    let start_ns = clock.now_ns();
    let cutoff = Instant::now() + budget;
    let next = Arc::new(AtomicU32::new(0));
    // index -> (worker, start, terminal row once it ends).
    type Ledger = BTreeMap<u32, (u32, u64, Option<OpRow>)>;
    let ledger: Arc<std::sync::Mutex<Ledger>> = Arc::default();
    let mut set = tokio::task::JoinSet::new();
    for worker in 0..workers.max(1) {
        let (op, next, ledger) = (op.clone(), next.clone(), ledger.clone());
        set.spawn(async move {
            loop {
                if Instant::now() >= cutoff {
                    break;
                }
                let index = next.fetch_add(1, Ordering::SeqCst);
                if index >= planned {
                    break;
                }
                let start = clock.now_ns();
                ledger
                    .lock()
                    .expect("ledger lock")
                    .insert(index, (worker, start, None));
                let done = match tokio::time::timeout_at(cutoff, op(worker, index, cutoff)).await {
                    Ok(d) => d,
                    Err(_) => Done::of(Outcome::Timeout, Spend::default()),
                };
                let row = OpRow {
                    phase,
                    index,
                    worker,
                    start_ns: start,
                    end_ns: clock.now_ns(),
                    outcome: done.outcome,
                    requests: done.spend.requests,
                    bytes: done.spend.bytes,
                    wait: done.wait,
                };
                if let Some(e) = ledger.lock().expect("ledger lock").get_mut(&index) {
                    e.2 = Some(row);
                }
            }
        });
    }
    let joined = tokio::time::timeout_at(cutoff + cancel, async {
        while let Some(r) = set.join_next().await {
            // A worker that panicked loses no accounting silently: the
            // panic is the driver's bug, and it propagates.
            r.expect("a cell worker never panics");
        }
    })
    .await;
    let cancel_unproved = joined.is_err();
    if cancel_unproved {
        set.abort_all();
    }
    let end_ns = clock.now_ns();
    let rows: Vec<OpRow> = std::mem::take(&mut *ledger.lock().expect("ledger lock"))
        .into_iter()
        .map(|(index, (worker, start, row))| {
            row.unwrap_or(OpRow {
                phase,
                index,
                worker,
                start_ns: start,
                end_ns,
                outcome: Outcome::Timeout,
                requests: 0,
                bytes: 0,
                wait: None,
            })
        })
        .collect();
    let started = rows.len() as u32;
    Ran {
        // The scheduler does not know the operation: its caller decides
        // which outcomes leave an effect unknown ([`uncertain`]).
        unresolved: false,
        rows,
        planned,
        started,
        unstarted: planned - started,
        start_ns,
        end_ns,
        cancel_unproved,
    }
}

/// Nearest-rank quantile over sorted values (0091 §5's method).
pub fn nearest_rank(sorted: &[u64], p: u32) -> Option<u64> {
    if sorted.is_empty() {
        return None;
    }
    let n = sorted.len() as u64;
    let rank = (u64::from(p) * n).div_ceil(100).max(1);
    sorted.get((rank - 1) as usize).copied()
}

/// One cell's published figures (spec AC9), derived from its rows and its
/// resource window, so admission can recompute every one of them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CellStats {
    pub planned: u32,
    pub started: u32,
    pub unstarted: u32,
    pub exact: u32,
    pub inexact_fidelity: u32,
    pub wrong_result: u32,
    pub failed: u32,
    pub timeout: u32,
    pub p50_ns: Option<u64>,
    pub p95_ns: Option<u64>,
    pub p99_ns: Option<u64>,
    /// Kept apart from the quantiles: the latencies of inexact answers.
    pub inexact_ns: Vec<u64>,
    /// Exact successes per second of the measured client window.
    pub exact_per_second: Option<f64>,
    /// The window's raw target CPU delta over started operations, labelled
    /// per started operation; `None` for no window or nothing started.
    pub cpu_us_per_started: Option<f64>,
    pub client_window_ns: u64,
}

/// The figures of one measured phase. `cpu_usec` is the resource window's
/// raw `usage_usec` delta, when the window was opened.
pub fn stats(ran: &Ran, cpu_usec: Option<u64>) -> CellStats {
    let mut exact: Vec<u64> = Vec::new();
    let mut inexact = Vec::new();
    let mut count = BTreeMap::<&str, u32>::new();
    for r in &ran.rows {
        // A future wait's latency ends at the wait call's return, stamped
        // inside the waiting future: the SMTP QUIT the row's end still
        // includes is not the operation measured (0132 §6.5, §7.3).
        let end = r.wait.as_ref().map_or(r.end_ns, |w| w.return_ns);
        let d = end.saturating_sub(r.start_ns);
        *count.entry(r.outcome.class()).or_default() += 1;
        match r.outcome {
            Outcome::Exact => exact.push(d),
            Outcome::InexactFidelity { .. } => inexact.push(d),
            _ => {}
        }
    }
    exact.sort_unstable();
    let window = ran.end_ns.saturating_sub(ran.start_ns);
    let c = |k: &str| count.get(k).copied().unwrap_or(0);
    CellStats {
        planned: ran.planned,
        started: ran.started,
        unstarted: ran.unstarted,
        exact: c("exact"),
        inexact_fidelity: c("inexact_fidelity"),
        wrong_result: c("wrong_result"),
        failed: c("failed"),
        timeout: c("timeout"),
        p50_ns: nearest_rank(&exact, 50),
        p95_ns: nearest_rank(&exact, 95),
        p99_ns: nearest_rank(&exact, 99),
        inexact_ns: inexact,
        exact_per_second: (window > 0).then_some(exact.len() as f64 / (window as f64 / 1e9)),
        cpu_us_per_started: cpu_usec
            .filter(|_| ran.started > 0)
            .map(|u| u as f64 / f64::from(ran.started)),
        client_window_ns: window,
    }
}

/// Body comparison that ignores only the transport's line-ending and
/// trailing-whitespace choices (the wire driver's `same_body`).
pub fn same_body(authored: Option<&str>, observed: Option<&str>) -> bool {
    let norm = |s: &str| s.replace("\r\n", "\n").trim_end().to_owned();
    match (authored, observed) {
        (None, None) => true,
        (Some(a), Some(o)) => norm(a) == norm(o),
        (None, Some(o)) => o.trim().is_empty(),
        (Some(_), None) => false,
    }
}

/// `list`: exactly the expected ids, no duplicate, none missing or extra.
pub fn check_list(got: Result<Vec<Summary>, OpError>, expected: &BTreeSet<String>) -> Outcome {
    let got = match got {
        Ok(g) => g,
        Err(e) => return from_error(e),
    };
    let mut ids = BTreeSet::new();
    for s in &got {
        if !ids.insert(s.id.clone()) {
            return Outcome::WrongResult {
                detail: format!("duplicate id {}", s.id),
            };
        }
    }
    if &ids == expected {
        Outcome::Exact
    } else {
        Outcome::WrongResult {
            detail: format!(
                "{} ids, {} missing, {} extra",
                ids.len(),
                expected.difference(&ids).count(),
                ids.difference(expected).count()
            ),
        }
    }
}

/// `search`: exactly the one expected id.
pub fn check_search(got: Result<Vec<Summary>, OpError>, expected: &str) -> Outcome {
    match got {
        Err(e) => from_error(e),
        Ok(g) if g.len() == 1 && g[0].id == expected => Outcome::Exact,
        Ok(g) => Outcome::WrongResult {
            detail: format!("{} hits", g.len()),
        },
    }
}

/// The discrepancies v3's fidelity records document, per family: only
/// these may be `inexact_fidelity` (spec AC3, R7). MailSlurper keeps one
/// decoded body per message and no raw source, so the one body part it
/// does not keep may be absent. Nothing else is documented: a part it
/// returns but gets wrong is not that discrepancy.
pub fn documented_discrepancy(family: Family, field: &str) -> bool {
    family == Family::Mailslurper && matches!(field, "text" | "html")
}

/// The one rewrite MailSlurper's kept HTML body is documented to carry
/// (operator ruling 2026-11-18): each anchor gains `rel="nofollow"`. The
/// body with that attribute taken back out of each `<a …>` tag, and
/// nothing else touched.
pub fn mailslurper_unrewritten(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(at) = rest.find("<a ") {
        let end = rest[at..].find('>').map_or(rest.len(), |e| at + e + 1);
        out.push_str(&rest[..at]);
        out.push_str(&rest[at..end].replacen(" rel=\"nofollow\"", "", 1));
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// `get`: subject, from, to, text and HTML as authored (0132 §6.1). Only a
/// documented discrepancy alone — one absent MailSlurper body part, the
/// other part present and exact, or, with the text part absent, the one
/// kept HTML body exact but for its documented `rel="nofollow"` rewrite
/// (operator ruling 2026-11-18, named `html rewritten, text absent`) — is
/// `inexact_fidelity`; a present but otherwise wrong part, a rewritten HTML
/// beside a text part (the ruling covers the single body only), both parts
/// absent, or any other mismatch beside it is a `wrong_result` (R7).
pub fn check_get(family: Family, got: Result<Fetched, OpError>, a: &Authored) -> Outcome {
    let f = match got {
        Ok(f) => f,
        Err(e) => return from_error(e),
    };
    let mut wrong = Vec::new();
    let mut absent = Vec::new();
    let mut rewritten = false;
    if f.subject.as_deref() != Some(a.subject.as_str()) {
        wrong.push("subject");
    }
    if !f
        .from
        .as_deref()
        .is_some_and(|x| x.eq_ignore_ascii_case(&a.from))
    {
        wrong.push("from");
    }
    if f.to.len() != 1 || !f.to[0].eq_ignore_ascii_case(&a.scope.address) {
        wrong.push("to");
    }
    for (field, authored, observed) in [
        ("text", &a.text, f.text.as_deref()),
        ("html", &a.html, f.html.as_deref()),
    ] {
        if same_body(Some(authored), observed) {
            continue;
        }
        let kept = |o: &str| same_body(Some(authored), Some(&mailslurper_unrewritten(o)));
        let single = f.text.as_deref().is_none_or(|t| t.trim().is_empty());
        if field == "html" && family == Family::Mailslurper && single && observed.is_some_and(kept)
        {
            rewritten = true;
            continue;
        }
        if observed.is_none_or(|o| o.trim().is_empty()) {
            absent.push(field);
        } else {
            wrong.push(field);
        }
    }
    if wrong.is_empty() && absent.is_empty() && !rewritten {
        Outcome::Exact
    } else if wrong.is_empty() && absent.len() == 1 && documented_discrepancy(family, absent[0]) {
        let rw = if rewritten { "html rewritten, " } else { "" };
        Outcome::InexactFidelity {
            detail: format!("{rw}{} absent", absent[0]),
        }
    } else {
        let mut detail: Vec<String> = wrong.iter().map(|w| (*w).to_owned()).collect();
        if rewritten && absent.is_empty() {
            // Only an empty authored text reaches here: a rewrite with
            // nothing absent is no documented discrepancy.
            detail.push("html rewritten".into());
        }
        detail.extend(absent.iter().map(|w| format!("{w} absent")));
        Outcome::WrongResult {
            detail: detail.join(","),
        }
    }
}

/// `extract_code` and `extract_link` over a message the client read: the
/// family's answer ([`clients::answer_code`], [`clients::answer_link`])
/// checked by [`check_value`]. A MailSlurper answer that kept only the HTML
/// part yields the authored value as `inexact_fidelity` (the text part is
/// absent; operator ruling 2026-11-18), never `exact`.
pub fn check_extract(
    family: Family,
    got: Result<clients::Fetched, OpError>,
    op: Operation,
    want: &str,
) -> Outcome {
    let f = match got {
        Ok(f) => f,
        Err(e) => return from_error(e),
    };
    let value = match op {
        Operation::ExtractCode => clients::answer_code(family, &f),
        _ => clients::answer_link(family, &f, LINK_LABEL),
    };
    match check_value(Ok(value), want) {
        Outcome::Exact if clients::from_kept_html(family, &f) => Outcome::InexactFidelity {
            detail: "text absent".into(),
        },
        o => o,
    }
}

/// `extract_code` and `extract_link`: exactly the authored value.
pub fn check_value(got: Result<Option<String>, OpError>, want: &str) -> Outcome {
    match got {
        Err(e) => from_error(e),
        Ok(Some(v)) if v == want => Outcome::Exact,
        Ok(Some(_)) => Outcome::WrongResult {
            detail: "a different value".into(),
        },
        Ok(None) => Outcome::WrongResult {
            detail: "no value".into(),
        },
    }
}

/// Invalidate every exact row of `rows` that `bad` names (by index), or
/// every one when `bad` is `None`: an uncertain postcheck never leaves an
/// exact success standing.
fn invalidate(rows: &mut [OpRow], bad: Option<&BTreeSet<u32>>, detail: &str) {
    for r in rows.iter_mut() {
        if r.outcome == Outcome::Exact && bad.is_none_or(|b| b.contains(&r.index)) {
            r.outcome = Outcome::WrongResult {
                detail: detail.to_owned(),
            };
        }
    }
}

/// The untimed batch check after a delete cell (spec AC6). `victims[i]` is
/// the id row `i` deleted, in one index space across warmup and measured
/// rows (warmup first). A successful delete whose victim is still retained
/// is wrong; a missing survivor or unstarted victim, or any extra id,
/// invalidates every success of the cell: the scope was changed by
/// something other than the cell's own deletes. A failed delete's victim
/// may be either way. Returns the problems found.
pub fn postcheck_delete(
    retained: &BTreeSet<String>,
    survivors: &BTreeSet<String>,
    victims: &[String],
    rows: &mut [OpRow],
    warmup: u32,
) -> Vec<String> {
    let mut problems = Vec::new();
    let slot = |r: &OpRow| match r.phase {
        Phase::Warmup => r.index as usize,
        Phase::Measured => (warmup + r.index) as usize,
    };
    let started: BTreeMap<usize, bool> = rows
        .iter()
        .map(|r| (slot(r), r.outcome == Outcome::Exact))
        .collect();
    let mut still = BTreeSet::new();
    for r in rows.iter() {
        if r.outcome == Outcome::Exact && retained.contains(&victims[slot(r)]) {
            still.insert(slot(r));
        }
    }
    if !still.is_empty() {
        problems.push(format!("{} deleted victims still retained", still.len()));
    }
    for r in rows.iter_mut() {
        if still.contains(&slot(r)) {
            r.outcome = Outcome::WrongResult {
                detail: "victim still retained".into(),
            };
        }
    }
    let known: BTreeSet<&String> = survivors.iter().chain(victims.iter()).collect();
    let missing_survivor = survivors.iter().any(|s| !retained.contains(s));
    let missing_unstarted = victims
        .iter()
        .enumerate()
        .any(|(i, v)| !started.contains_key(&i) && !retained.contains(v));
    let extra = retained.iter().any(|id| !known.contains(id));
    if missing_survivor || missing_unstarted || extra {
        problems.push(format!(
            "scope changed outside the cell's deletes (survivor missing {missing_survivor}, unstarted victim missing {missing_unstarted}, extra id {extra})"
        ));
        invalidate(rows, None, "scope changed outside the cell's own deletes");
    }
    problems
}

/// The untimed batch check after a recipient-clear cell: each successfully
/// cleared scope is empty; every unstarted scope still holds its ten; and
/// `outside` (the sentinel, the read set, the background) holds exactly what
/// it held. `counts[s]` is scope `s`'s count after the cell, one index space
/// across warmup and measured rows.
pub fn postcheck_clear(
    counts: &[u64],
    rows: &mut [OpRow],
    warmup: u32,
    outside_intact: bool,
) -> Vec<String> {
    let mut problems = Vec::new();
    let slot = |r: &OpRow| match r.phase {
        Phase::Warmup => r.index as usize,
        Phase::Measured => (warmup + r.index) as usize,
    };
    let started: BTreeSet<usize> = rows.iter().map(slot).collect();
    let bad: BTreeSet<u32> = rows
        .iter()
        .filter(|r| r.outcome == Outcome::Exact && counts[slot(r)] != 0)
        .map(|r| r.index)
        .collect();
    if !bad.is_empty() {
        problems.push(format!("{} cleared scopes still hold mail", bad.len()));
        for r in rows.iter_mut() {
            if r.outcome == Outcome::Exact && counts[slot(r)] != 0 {
                r.outcome = Outcome::WrongResult {
                    detail: "scope still holds mail".into(),
                };
            }
        }
    }
    let untouched_ok = counts
        .iter()
        .enumerate()
        .all(|(s, n)| started.contains(&s) || *n == u64::from(SURVIVORS));
    if !untouched_ok || !outside_intact {
        problems.push(format!(
            "mail outside the cleared scopes changed (unstarted scopes intact {untouched_ok}, outside intact {outside_intact})"
        ));
        invalidate(rows, None, "mail outside the cleared scope changed");
    }
    problems
}

// ============================================================================
// Fill and fixtures (spec AC4)
// ============================================================================

const WORDS: [&str; 16] = [
    "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india", "juliet",
    "kilo", "lima", "mike", "november", "oscar", "papa",
];

fn sentence(state: &mut u64, words: usize) -> String {
    (0..words)
        .map(|_| WORDS[(mix(state) % 16) as usize])
        .collect::<Vec<_>>()
        .join(" ")
}

/// Fill message `index`: the v3 corpus (`wire::authored` with kinds plain,
/// html, multipart cycled, byte for byte, which a test proves) addressed to
/// `to` instead of the corpus's one recipient.
pub fn fill_bytes(seed: u64, run_tag: &str, index: u32, to: &str) -> Vec<u8> {
    let token = format!("mc-{run_tag}-{index:06}");
    let mut state = seed ^ u64::from(index).wrapping_mul(0xA24B_AED4_963E_E407);
    let subject = format!("mail-compare {token} {}", sentence(&mut state, 3));
    let words = sentence(&mut state, 24);
    let text = format!("{token} {words}");
    let html = format!("<p>{token}</p><p>{words}</p>");
    let mut head = format!(
        "From: <sender@mail-compare.invalid>\r\nTo: <{to}>\r\nSubject: {subject}\r\nMessage-ID: <{token}@mail-compare.invalid>\r\nDate: Wed, 28 Oct 2026 00:00:00 +0000\r\nMIME-Version: 1.0\r\n"
    );
    let body = match index % 3 {
        0 => {
            head.push_str("Content-Type: text/plain; charset=utf-8\r\n");
            format!("{text}\r\n")
        }
        1 => {
            head.push_str("Content-Type: text/html; charset=utf-8\r\n");
            format!("{html}\r\n")
        }
        _ => {
            let b = format!("b-{token}");
            head.push_str(&format!(
                "Content-Type: multipart/alternative; boundary=\"{b}\"\r\n"
            ));
            format!(
                "--{b}\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{text}\r\n--{b}\r\nContent-Type: text/html; charset=utf-8\r\n\r\n{html}\r\n--{b}--\r\n"
            )
        }
    };
    format!("{head}\r\n{body}").into_bytes()
}

/// How a fill level ended (0132 §6.4).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FillRecord {
    pub fill: u32,
    pub accepted: u64,
    pub refused: u64,
    pub failed: u64,
    pub ambiguous: u64,
    /// The retained count the store confirmed, untimed; `None` when it
    /// could not be read completely within the bound.
    pub retained: Option<u64>,
    pub reached: bool,
    pub elapsed_ns: u64,
    pub detail: Option<String>,
}

/// One SMTP exchange's bound while filling or preparing fixtures.
pub const SMTP_STEP: Duration = Duration::from_secs(10);
/// An untimed verification listing's bound.
pub const VERIFY_DEADLINE: Duration = Duration::from_secs(120);

/// Every message `client`'s store holds outside the API fixtures: the fill.
/// Swarmail's unauthenticated sessions deliver to its `default` inbox (0004);
/// a per-mailbox store sums the background mailboxes; a shared store is
/// scanned whole.
pub async fn background_count(client: &clients::Client, deadline: Instant) -> Result<u64, OpError> {
    background_ids(client, deadline)
        .await
        .map(|ids| ids.len() as u64)
}

/// Swarmail's unauthenticated inbox, where the fill goes.
pub fn default_inbox() -> Scope {
    Scope {
        address: String::new(),
        inbox: "default".into(),
    }
}

/// Whether `family` numbers its messages per mailbox: Inbucket's ids and
/// GreenMail's IMAP UIDs both count `1`, `2`, … in every mailbox (the
/// pinned bytes on the host, 2026-11-18), so such an id names a message
/// only within the mailbox it was listed in.
pub fn ids_per_mailbox(family: Family) -> bool {
    matches!(family, Family::Inbucket | Family::Greenmail)
}

/// The ledger's name for message `id`, listed in `scope`: the id itself
/// where the store's ids are its own, `<address>/<id>` where they are a
/// mailbox's ([`ids_per_mailbox`]). The fill's background, the authored
/// fixtures and the final listing all name a message this way, so one
/// mailbox's `1` is never another's.
pub fn ledger_key(family: Family, scope: &Scope, id: &str) -> String {
    if ids_per_mailbox(family) {
        format!("{}/{id}", scope.address)
    } else {
        id.to_owned()
    }
}

/// The ids the fill left (untimed, spec AC6): Swarmail's default inbox, a
/// per-mailbox store's background mailboxes, or a shared store's whole
/// listing — taken before any fixture exists, so every id is background.
pub async fn background_ids(
    client: &clients::Client,
    deadline: Instant,
) -> Result<BTreeSet<String>, OpError> {
    let mut spend = Spend::default();
    let ids = |v: Vec<Summary>| v.into_iter().map(|s| s.id);
    match client.family {
        Family::Swarmail => Ok(ids(clients::swarmail::list(
            &client.conn,
            &default_inbox(),
            None,
            deadline,
            &mut spend,
        )
        .await?)
        .collect()),
        Family::Inbucket | Family::Greenmail => {
            let mut out = BTreeSet::new();
            for b in 0..BACKGROUND {
                let scope = background_scope(b);
                let listed = client.list(&scope, deadline, &mut spend).await?;
                out.extend(ids(listed).map(|id| ledger_key(client.family, &scope, &id)));
            }
            Ok(out)
        }
        _ => Ok(client
            .all_ids(deadline)
            .await?
            .unwrap_or_default()
            .into_iter()
            .collect()),
    }
}

/// The interval at which untimed setup reads a store again while it has not
/// yet shown what it acknowledged: the protocol's common 100 ms poll.
pub const SETTLE_POLL: Duration = Duration::from_millis(100);

/// Whether a setup listing is still worth reading again: it held fewer than
/// `want` messages, or its pages moved under the scan. A store that
/// acknowledges before it stores (MailSlurper queues each message after
/// its `250`, so its count grows for seconds after the last send) shows
/// both while it catches up. Any other answer — enough messages, too many,
/// a refusal, a malformed page — is final.
pub fn unsettled(listed: &Result<usize, OpError>, want: usize) -> bool {
    match listed {
        Ok(n) => *n < want,
        Err(e) => *e == OpError::Incomplete,
    }
}

/// Read `read` until it is settled ([`unsettled`]) or the next read could
/// not begin [`SETTLE_POLL`] before `deadline`; the last answer stands.
/// A read again that `deadline` itself cuts (a `timeout`) is no answer of
/// the store's, so then the answer before it stands: a store that kept
/// 784 of 1,000 says so, not "timeout". This is untimed setup, never a
/// measurement: a send is never repeated, only the store is read again.
pub async fn settled<T, F, Fut>(
    deadline: Instant,
    want: usize,
    len: impl Fn(&T) -> usize,
    mut read: F,
) -> Result<T, OpError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, OpError>>,
{
    let mut before: Option<Result<T, OpError>> = None;
    loop {
        let got = match (read().await, before.take()) {
            (Err(OpError::Timeout), Some(earlier)) => return earlier,
            (got, _) => got,
        };
        let n = got.as_ref().map(&len).map_err(|e| *e);
        if !unsettled(&n, want) || Instant::now() + SETTLE_POLL >= deadline {
            return got;
        }
        before = Some(got);
        tokio::time::sleep(SETTLE_POLL).await;
    }
}

/// The fill's background ids, confirmed within the fill's own bound (0132
/// §6.4: a level is not reached only when the count does not reach it
/// within 300 s). With every send accepted (`want`), the store is read
/// again while it shows fewer or is still moving; otherwise no read can
/// make the level, and the first answer stands.
async fn retained_within(
    client: &clients::Client,
    deadline: Instant,
    want: Option<u64>,
) -> Result<BTreeSet<String>, OpError> {
    match want {
        Some(n) => {
            settled(deadline, n as usize, BTreeSet::len, || {
                background_ids(client, deadline)
            })
            .await
        }
        None => background_ids(client, deadline).await,
    }
}

/// Send `n` fill messages over [`FILL_SESSIONS`] reused sessions, round robin
/// over the [`BACKGROUND`] recipients, then confirm the retained count, all
/// within [`FILL_DEADLINE`]. A refused, failed or ambiguous send is never
/// retried and the fill is never reduced: the level is then not reached.
/// `fixtures` is how many API fixtures the store already holds (none, when
/// the fill comes first).
pub async fn fill(
    smtp: std::net::SocketAddr,
    client: &clients::Client,
    (seed, run_tag): (u64, &str),
    n: u32,
    clock: Clock,
) -> FillRecord {
    fill_ledger(smtp, client, (seed, run_tag), n, clock).await.0
}

/// [`fill`], also handing back the background ids it confirmed, which the
/// final ledger holds the store to (spec AC6, R6); `None` when the retained
/// listing could not be read.
pub async fn fill_ledger(
    smtp: std::net::SocketAddr,
    client: &clients::Client,
    (seed, run_tag): (u64, &str),
    n: u32,
    clock: Clock,
) -> (FillRecord, Option<BTreeSet<String>>) {
    fill_within(smtp, client, (seed, run_tag), n, clock, FILL_DEADLINE).await
}

/// [`fill_ledger`] within `bound` instead of [`FILL_DEADLINE`]: the one
/// fill path, its bound a parameter so its exhaustion branch can be driven.
pub async fn fill_within(
    smtp: std::net::SocketAddr,
    client: &clients::Client,
    (seed, run_tag): (u64, &str),
    n: u32,
    clock: Clock,
    bound: Duration,
) -> (FillRecord, Option<BTreeSet<String>>) {
    let start = clock.now_ns();
    let deadline = Instant::now() + bound;
    let mut rec = FillRecord {
        fill: n,
        ..FillRecord::default()
    };
    let mut set = tokio::task::JoinSet::new();
    for s in 0..FILL_SESSIONS as u32 {
        let tag = run_tag.to_owned();
        set.spawn(async move {
            let mut tally = [0u64; 4];
            let mut session = None;
            let mut i = s;
            while i < n {
                if Instant::now() >= deadline {
                    break;
                }
                if session.is_none() {
                    match clients::smtp::Session::open(smtp, SMTP_STEP).await {
                        Ok(x) => session = Some(x),
                        Err(_) => {
                            tally[2] += 1;
                            i += FILL_SESSIONS as u32;
                            continue;
                        }
                    }
                }
                let sess = session.as_mut().expect("opened above");
                let to = background_scope(i % BACKGROUND).address;
                let bytes = fill_bytes(seed, &tag, i, &to);
                let left = deadline.saturating_duration_since(Instant::now());
                let sent = tokio::time::timeout(left, sess.send(SENDER, &to, &bytes))
                    .await
                    .unwrap_or(clients::smtp::Sent::Ambiguous);
                match sent {
                    clients::smtp::Sent::Accepted => tally[0] += 1,
                    clients::smtp::Sent::Refused(_) => tally[1] += 1,
                    clients::smtp::Sent::Failed => {
                        tally[2] += 1;
                        session = None;
                    }
                    clients::smtp::Sent::Ambiguous => {
                        tally[3] += 1;
                        session = None;
                    }
                }
                i += FILL_SESSIONS as u32;
            }
            if let Some(s) = session {
                s.quit().await;
            }
            tally
        });
    }
    while let Some(t) = set.join_next().await {
        let t = t.expect("a fill session never panics");
        rec.accepted += t[0];
        rec.refused += t[1];
        rec.failed += t[2];
        rec.ambiguous += t[3];
    }
    let all_accepted = rec.accepted == u64::from(n);
    let ids = match retained_within(client, deadline, all_accepted.then_some(u64::from(n))).await {
        Ok(ids) => {
            rec.retained = Some(ids.len() as u64);
            Some(ids)
        }
        Err(e) => {
            rec.detail = Some(format!("retained count unreadable: {}", e.reason()));
            None
        }
    };
    rec.reached = rec.accepted == u64::from(n) && rec.retained == Some(u64::from(n));
    if !rec.reached && rec.detail.is_none() {
        rec.detail = Some(format!(
            "accepted {} retained {:?} of {n} within {} s",
            rec.accepted,
            rec.retained,
            bound.as_secs()
        ));
    }
    rec.elapsed_ns = clock.now_ns() - start;
    (rec, ids)
}

/// Send every fixture and resolve its id. Swarmail's fixtures go one AUTH
/// session per scope, into that scope's inbox (0004); everyone else's over
/// [`FILL_SESSIONS`] plain sessions. Ids are resolved by listing each scope
/// untimed and matching the authored token in the subject: the server tells
/// the client which id holds which token, never what the message contains.
/// Every token must appear exactly once and nothing else may be there.
///
/// The whole preparation stops at `end` (the chunk's cell deadline): a
/// preparation cut there is refused like any other, so its cells are
/// published blocked and the chunk still seals.
pub async fn prepare(
    smtp: std::net::SocketAddr,
    client: &clients::Client,
    fixtures: &mut [Authored],
    end: Option<Instant>,
) -> Result<(), String> {
    let work = prepare_within(smtp, client, fixtures, end);
    match end {
        Some(end) => tokio::time::timeout_at(end, work)
            .await
            .unwrap_or_else(|_| Err(CHUNK_DEADLINE.into())),
        None => work.await,
    }
}

async fn prepare_within(
    smtp: std::net::SocketAddr,
    client: &clients::Client,
    fixtures: &mut [Authored],
    end: Option<Instant>,
) -> Result<(), String> {
    let mut by_scope: BTreeMap<Scope, Vec<usize>> = BTreeMap::new();
    for (i, f) in fixtures.iter().enumerate() {
        by_scope.entry(f.scope.clone()).or_default().push(i);
    }
    let swarmail = client.family == Family::Swarmail;
    let mut plain: Vec<Option<clients::smtp::Session>> = (0..FILL_SESSIONS).map(|_| None).collect();
    let mut k = 0usize;
    for (scope, idx) in &by_scope {
        let mut authed = None;
        for &i in idx {
            let sess = if swarmail {
                if authed.is_none() {
                    let mut s = clients::smtp::Session::open(smtp, SMTP_STEP).await?;
                    s.auth(&scope.inbox).await?;
                    authed = Some(s);
                }
                authed.as_mut().expect("opened above")
            } else {
                let slot = &mut plain[k % FILL_SESSIONS];
                k += 1;
                if slot.is_none() {
                    *slot = Some(clients::smtp::Session::open(smtp, SMTP_STEP).await?);
                }
                slot.as_mut().expect("opened above")
            };
            match sess
                .send(SENDER, &scope.address, &fixture_bytes(&fixtures[i]))
                .await
            {
                clients::smtp::Sent::Accepted => {}
                other => {
                    return Err(format!(
                        "fixture {} not accepted: {other:?}",
                        fixtures[i].token
                    ));
                }
            }
        }
        if let Some(s) = authed {
            s.quit().await;
        }
    }
    for s in plain.into_iter().flatten() {
        s.quit().await;
    }
    for (scope, idx) in &by_scope {
        let deadline = verify_deadline(end);
        // Read again while the scope shows fewer than it was sent (a store
        // that stores after its 250); each read has its own budget.
        let listed = settled(deadline, idx.len(), Vec::len, || async {
            let mut spend = Spend::default();
            client.list(scope, deadline, &mut spend).await
        })
        .await
        .map_err(|e| format!("resolving {}: {}", scope.address, e.reason()))?;
        if listed.len() != idx.len() {
            return Err(format!(
                "{} holds {} messages, {} authored",
                scope.address,
                listed.len(),
                idx.len()
            ));
        }
        for &i in idx {
            let token = &fixtures[i].token;
            let hits: Vec<&Summary> = listed
                .iter()
                .filter(|s| s.subject.contains(token.as_str()))
                .collect();
            match hits.as_slice() {
                [one] => fixtures[i].id = Some(one.id.clone()),
                _ => return Err(format!("{token}: {} matches in its scope", hits.len())),
            }
        }
    }
    Ok(())
}

// ============================================================================
// Records (spec AC9)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CellStatus {
    Measured,
    /// Not measured: its warmup failed, its fixtures could not be prepared,
    /// its fill was not reached, an earlier cell left a call unresolved, or
    /// the chunk's deadline came first. Every planned operation is unstarted.
    Blocked,
}

/// One cell as published.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CellRecord {
    pub cell: String,
    pub operation: Operation,
    pub concurrency: Option<u32>,
    pub status: CellStatus,
    pub blocked: Option<String>,
    pub method: Option<Method>,
    pub scope: Option<ClearScope>,
    pub routes: Vec<String>,
    pub cites: Vec<String>,
    pub warmup: Option<Ran>,
    pub measured: Ran,
    pub postcheck: Vec<String>,
}

impl CellRecord {
    /// A cell that never ran: every planned operation unstarted.
    pub fn blocked(cell: &PlannedCell, cap: &Capability, why: &str, at_ns: u64) -> CellRecord {
        let mut r = CellRecord::new(cell, cap);
        r.status = CellStatus::Blocked;
        r.blocked = Some(why.to_owned());
        r.measured = Ran {
            planned: cell.planned,
            unstarted: cell.planned,
            start_ns: at_ns,
            end_ns: at_ns,
            ..Ran::default()
        };
        r
    }

    pub fn new(cell: &PlannedCell, cap: &Capability) -> CellRecord {
        let (method, routes) = match cap {
            Capability::Supported { method, routes, .. } => (
                Some(*method),
                routes.iter().map(|r| (*r).to_owned()).collect(),
            ),
            _ => (None, Vec::new()),
        };
        CellRecord {
            cell: cell.name(),
            operation: cell.operation,
            concurrency: cell.concurrency,
            status: CellStatus::Measured,
            blocked: None,
            method,
            scope: cell.scope,
            routes,
            cites: cite_list(cap),
            warmup: None,
            measured: Ran::default(),
            postcheck: Vec::new(),
        }
    }
}

/// One launch's API section: the `api.json` artifact of a chunk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiRecord {
    pub surface: Surface,
    pub target: String,
    pub repetition: u32,
    pub fill: FillRecord,
    pub fixtures: u64,
    pub growth: u64,
    pub capabilities: Vec<CapabilityRow>,
    pub cells: Vec<CellRecord>,
    /// Why the launch was abandoned after a call it could not resolve.
    pub abandoned: Option<String>,
    /// The store layout the numbers come from (0132 §6.4): whether the fill
    /// shares the measured recipient's listing.
    pub store: String,
    /// The complete batch ledger's problems (spec AC6, R5, R6): empty when
    /// the store held exactly what the authored fixtures and terminal rows
    /// say, or when no ledger ran (an abandoned launch).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ledger: Vec<String>,
    /// The MCP surface's control brackets (spec AC9, R14): every command
    /// the eval runner sent the holder, with its own send and receive
    /// instants and the holder's reply instant. Each clock is read only
    /// against itself; nothing subtracts one from the other.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub control: Vec<Bracket>,
}

/// One control command's bracket: the eval runner's instants around it on
/// its own clock, and the instant the holder stamped on its clock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bracket {
    pub cmd: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub sent_ns: u64,
    pub received_ns: u64,
    pub owner_t_ns: u64,
}

/// The brackets' structure against the record (R14): none on the native
/// surface; on MCP an `idle_fill` first exactly when the fill was reached,
/// then one `window_start`/`window_end` pair per measured cell, in the
/// record's order, none for a blocked cell; each bracket sent before it
/// was received and after the previous one was, on the runner's clock, and
/// each pair's end at or after its start on the holder's.
pub fn check_brackets(rec: &ApiRecord) -> Result<(), String> {
    if rec.surface == Surface::Native {
        return if rec.control.is_empty() {
            Ok(())
        } else {
            Err("a native record carries control brackets".into())
        };
    }
    let mut want: Vec<(&str, Option<&str>)> = Vec::new();
    if rec.fill.reached {
        want.push(("idle_fill", None));
    }
    for c in rec
        .cells
        .iter()
        .filter(|c| c.status == CellStatus::Measured)
    {
        want.push(("window_start", Some(&c.cell)));
        want.push(("window_end", Some(&c.cell)));
    }
    let got: Vec<(&str, Option<&str>)> = rec
        .control
        .iter()
        .map(|b| (b.cmd.as_str(), b.id.as_deref()))
        .collect();
    if got != want {
        return Err(format!(
            "the control brackets {got:?} are not the record's {want:?}"
        ));
    }
    let mut last = 0;
    for b in &rec.control {
        if b.sent_ns > b.received_ns || b.sent_ns < last {
            return Err(format!("the {} bracket is out of order", b.cmd));
        }
        last = b.received_ns;
    }
    let windows: Vec<&Bracket> = rec
        .control
        .iter()
        .filter(|b| b.cmd != "idle_fill")
        .collect();
    for pair in windows.chunks(2) {
        if pair.len() != 2 || pair[1].owner_t_ns < pair[0].owner_t_ns {
            return Err("a window ends before it starts on the holder's clock".into());
        }
    }
    Ok(())
}

/// How a family's store relates the fill to the measured recipient.
pub fn store_label(family: Family) -> &'static str {
    match family {
        Family::Swarmail => "per-test inbox: the fill is outside the measured inbox",
        Family::Inbucket | Family::Greenmail => {
            "per-mailbox store: the fill is in other recipients' mailboxes"
        }
        _ => "shared store: listings and scans see the whole fill",
    }
}

// ============================================================================
// One launch's cells, any surface (spec AC5, AC6)
// ============================================================================

/// The resource bounds of each measured window: the native driver reads the
/// target leaf; a test without a leaf records nothing. Setup, warmup and
/// postchecks are outside every window.
pub trait Meter: Send + Sync {
    fn open<'a>(&'a self, cell: &'a str) -> MeterFuture<'a>;
    fn close<'a>(&'a self, cell: &'a str) -> MeterFuture<'a>;
}

/// A window bound's future: the leaf's read, or a control round trip.
pub type MeterFuture<'a> = Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;

/// No resource bounds (deterministic tests and unenforced real proofs).
pub struct NoMeter;

impl Meter for NoMeter {
    fn open<'a>(&'a self, _: &'a str) -> MeterFuture<'a> {
        Box::pin(async { Ok(()) })
    }
    fn close<'a>(&'a self, _: &'a str) -> MeterFuture<'a> {
        Box::pin(async { Ok(()) })
    }
}

/// What a surface supplies for one cell: an operation closure per phase
/// (warmup indices first, measured after, in one fixture index space) and
/// the untimed postcheck of a destructive cell.
pub trait Surfacer: Send + Sync {
    /// The closure for `cell`'s `phase`; `offset` is where the phase's
    /// indices start in the cell's fixture index space.
    fn op(
        &self,
        cell: &PlannedCell,
        offset: u32,
    ) -> Arc<dyn Fn(u32, u32, Instant) -> OpFuture + Send + Sync>;
    /// After a destructive cell: check the batch ledger and rewrite rows,
    /// every listing within [`VERIFY_DEADLINE`] and never past `end`.
    fn postcheck<'a>(
        &'a self,
        cell: &'a PlannedCell,
        rows: &'a mut Vec<OpRow>,
        end: Option<Instant>,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<String>, String>> + Send + 'a>>;
    /// How long the surface idles before each cell's warmup, outside every
    /// window: none by default. The MCP surface gives [`MCP_CELL_GAP`].
    fn cell_gap(&self) -> Duration {
        Duration::ZERO
    }
}

/// The MCP surface's idle time before each cell (operator ruling
/// 2026-11-18): Swarmail's MCP tool rate is a fixed window of 1,024 calls
/// a second, so a second with no call starts every cell in a fresh window,
/// and a cell's own refusals are its own. It is outside the warmup and
/// every resource window, and the chunk's deadline bounds it.
pub const MCP_CELL_GAP: Duration = Duration::from_secs(1);

/// The blocked reason of a cell the chunk deadline cut or never started.
pub const CHUNK_DEADLINE: &str = "chunk_deadline";

/// A chunk's two stopping points for [`run_cells`] (spec AC5, AC8): no
/// phase starts or runs past `cells`, and no untimed verification runs past
/// `verify`, which is never earlier than `cells`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ends {
    pub cells: Instant,
    pub verify: Instant,
}

/// What a chunk keeps after its last head cell for the complete batch
/// ledger (spec AC6), which runs before the global clear.
pub const LEDGER_RESERVE: Duration = Duration::from_secs(30);

/// What a chunk with a global clear keeps after the batch ledger for that
/// one clear (spec AC6, R5): its measured call's own [`CELL_DEADLINE`] and
/// the postcheck that proves the store empty, so a ledger that used its
/// whole reserve never leaves the clear a deadline already past.
pub const CLEAR_RESERVE: Duration = Duration::from_secs(30);

/// A chunk's stopping points on either surface (spec AC5, AC6): the head
/// cells' [`Ends`], the batch ledger's deadline, and the tail's — the one
/// global clear after the ledger, which owns the time up to `end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stops {
    pub head: Ends,
    pub ledger: Instant,
    pub tail: Ends,
}

/// The [`Stops`] of a chunk measured from `start` whose last verification
/// may run until `end`: the clear's reserve is kept only when the plan has
/// a global clear (`clear`), and no stop falls before `start`.
pub fn stops(start: Instant, end: Instant, clear: bool) -> Stops {
    let at = |back: Duration| end.checked_sub(back).unwrap_or(start).max(start);
    let reserve = if clear { CLEAR_RESERVE } else { Duration::ZERO };
    let ledger = at(reserve);
    Stops {
        head: Ends {
            cells: at(reserve + LEDGER_RESERVE),
            verify: ledger,
        },
        ledger,
        tail: Ends {
            cells: end.max(start),
            verify: end.max(start),
        },
    }
}

/// The deadline of one untimed verification step: its own bound, never
/// past the chunk's `end`.
pub fn verify_deadline(end: Option<Instant>) -> Instant {
    let own = Instant::now() + VERIFY_DEADLINE;
    end.map_or(own, |e| e.min(own))
}

/// What a destructive cell's rows become when the chunk deadline cut its
/// postcheck: no success stands unverified, and nothing is uncertain — the
/// operations themselves answered.
pub const POSTCHECK_CUT: &str = "postcheck_chunk_deadline";

/// Rewrite every exact row of a cell whose postcheck the chunk deadline cut.
pub fn unverified(rows: &mut [OpRow]) {
    for r in rows.iter_mut().filter(|r| r.outcome == Outcome::Exact) {
        r.outcome = Outcome::Failed {
            reason: POSTCHECK_CUT.into(),
        };
    }
}

/// Run `cells` in order (spec AC5, R1): each cell's warmup on its own
/// five-second bound, then its measured operations inside the meter's
/// window, neither past the chunk's `deadline`. A read that times out keeps
/// its terminal row and later cells still run; a failed warmup blocks only
/// its own cell. A delete, clear or wait whose effect is left unknown
/// ([`uncertain`]), or a phase whose local cancellation was not proved,
/// blocks every later cell and abandons the launch: its owner tears the
/// target down, and no final clear runs. A cell not started by `deadline`
/// is blocked, as is one whose warmup ended at it. A postcheck runs within
/// `ends.verify`; one cut there leaves its cell's successes unverified
/// ([`unverified`]), not an infrastructure failure.
pub async fn run_cells(
    cells: &[PlannedCell],
    capability: &dyn Fn(Operation) -> Capability,
    surface: &dyn Surfacer,
    meter: &dyn Meter,
    clock: Clock,
    ends: Option<Ends>,
) -> Result<(Vec<CellRecord>, Option<String>), String> {
    let deadline = ends.map(|e| e.cells);
    let past = |d: Option<Instant>| d.is_some_and(|d| Instant::now() >= d);
    let mut out = Vec::new();
    let mut abandoned: Option<String> = None;
    // A phase's budget: its own five seconds, never past the chunk's end.
    let budget = || {
        deadline.map_or(CELL_DEADLINE, |d| {
            d.saturating_duration_since(Instant::now())
                .min(CELL_DEADLINE)
        })
    };
    let verdict = phase_verdict;
    for cell in cells {
        let cap = capability(cell.operation);
        if let Some(why) = &abandoned {
            out.push(CellRecord::blocked(cell, &cap, why, clock.now_ns()));
            continue;
        }
        if past(deadline) {
            out.push(CellRecord::blocked(
                cell,
                &cap,
                "chunk_deadline",
                clock.now_ns(),
            ));
            continue;
        }
        // The surface's idle gap, before the warmup and outside every window,
        // never past the chunk's deadline: a cell it reaches is cut.
        let gap = surface.cell_gap();
        if !gap.is_zero() {
            let until = Instant::now() + gap;
            tokio::time::sleep_until(deadline.map_or(until, |d| until.min(d))).await;
            if past(deadline) {
                out.push(CellRecord::blocked(
                    cell,
                    &cap,
                    CHUNK_DEADLINE,
                    clock.now_ns(),
                ));
                continue;
            }
        }
        let workers = cell.concurrency.unwrap_or(1);
        let name = cell.name();
        let mut rec = CellRecord::new(cell, &cap);
        if cell.warmup > 0 {
            let mut warm = run_cell(
                clock,
                Phase::Warmup,
                workers,
                cell.warmup,
                budget(),
                Arc::new(wrap(surface.op(cell, 0))),
            )
            .await;
            let failed = warm.unstarted > 0
                || warm.rows.iter().any(|r| {
                    matches!(
                        r.outcome,
                        Outcome::Failed { .. } | Outcome::Timeout | Outcome::WrongResult { .. }
                    )
                });
            abandoned = verdict(&mut warm, cell.operation, "warmup", &name);
            rec.warmup = Some(warm);
            // A warmup the chunk deadline cut, or one that ran to it and
            // left the measured phase no time, is a cut cell, not a failed
            // or an empty one; an unknown effect still abandons first.
            let why = match (abandoned.is_some(), past(deadline), failed) {
                (true, _, _) | (false, false, true) => Some("warmup_failed"),
                (false, true, _) => Some("chunk_deadline"),
                (false, false, false) => None,
            };
            if let Some(why) = why {
                let mut b = CellRecord::blocked(cell, &cap, why, clock.now_ns());
                b.warmup = rec.warmup;
                out.push(b);
                continue;
            }
        }
        meter.open(&name).await?;
        let mut measured = run_cell(
            clock,
            Phase::Measured,
            workers,
            cell.planned,
            budget(),
            Arc::new(wrap(surface.op(cell, cell.warmup))),
        )
        .await;
        meter.close(&name).await?;
        abandoned = verdict(&mut measured, cell.operation, "measured", &name);
        rec.measured = measured;
        if cell.operation.destructive() {
            let mut rows: Vec<OpRow> = rec
                .warmup
                .iter()
                .flat_map(|w| w.rows.clone())
                .chain(rec.measured.rows.clone())
                .collect();
            let verify = ends.map(|e| e.verify);
            rec.postcheck = match surface.postcheck(cell, &mut rows, verify).await {
                Ok(problems) => problems,
                // Cut by the chunk deadline: bounded, sealed, unverified.
                Err(e) if past(verify) => {
                    unverified(&mut rows);
                    vec![format!("{name}: {POSTCHECK_CUT}: {e}")]
                }
                Err(e) => return Err(e),
            };
            let (warm, meas): (Vec<OpRow>, Vec<OpRow>) =
                rows.into_iter().partition(|r| r.phase == Phase::Warmup);
            if let Some(w) = rec.warmup.as_mut() {
                w.rows = warm;
            }
            rec.measured.rows = meas;
        }
        out.push(rec);
    }
    Ok((out, abandoned))
}

/// Why a phase of `op` abandons the launch, if it does: it sets
/// [`Ran::unresolved`] from its rows ([`unresolved`]), and an unproved local
/// cancellation abandons whatever the operation.
pub fn phase_verdict(ran: &mut Ran, op: Operation, what: &str, name: &str) -> Option<String> {
    ran.unresolved = ran.rows.iter().any(|r| unresolved(op, r));
    if ran.cancel_unproved {
        Some(format!(
            "{name}: local cancellation of a {what} call was not proved"
        ))
    } else if ran.unresolved {
        Some(format!(
            "{name}: a {what} {} left its effect unknown",
            op.name()
        ))
    } else {
        None
    }
}

fn wrap(
    f: Arc<dyn Fn(u32, u32, Instant) -> OpFuture + Send + Sync>,
) -> impl Fn(u32, u32, Instant) -> OpFuture + Send + Sync + 'static {
    move |w, i, d| f(w, i, d)
}

/// The native surface over the shared clients: one keep-alive client per
/// worker, the authored ledger and the cell's own fixtures.
pub struct NativeSurface {
    pub clients: Arc<Vec<clients::Client>>,
    pub fixtures: Arc<Vec<Authored>>,
}

impl NativeSurface {
    fn of(&self, role: Role, scope: Option<&Scope>) -> Vec<Authored> {
        self.fixtures
            .iter()
            .filter(|f| f.role == role && scope.is_none_or(|s| &f.scope == s))
            .cloned()
            .collect()
    }

    fn reads(&self) -> Arc<Vec<Authored>> {
        Arc::new(self.of(Role::Read, None))
    }
}

fn id_of(a: &Authored) -> String {
    a.id.clone().unwrap_or_default()
}

impl Surfacer for NativeSurface {
    fn op(
        &self,
        cell: &PlannedCell,
        offset: u32,
    ) -> Arc<dyn Fn(u32, u32, Instant) -> OpFuture + Send + Sync> {
        let clients = self.clients.clone();
        let reads = self.reads();
        match cell.operation {
            Operation::List => {
                let expected: BTreeSet<String> = reads.iter().map(id_of).collect();
                Arc::new(move |w, _i, d| {
                    let (clients, expected) = (clients.clone(), expected.clone());
                    Box::pin(async move {
                        let mut spend = Spend::default();
                        let got = clients[w as usize].list(&read_scope(), d, &mut spend).await;
                        Done::of(check_list(got, &expected), spend)
                    })
                })
            }
            Operation::Search
            | Operation::Get
            | Operation::ExtractCode
            | Operation::ExtractLink => {
                let op = cell.operation;
                Arc::new(move |w, i, d| {
                    let (clients, reads) = (clients.clone(), reads.clone());
                    Box::pin(async move {
                        let a = &reads[((i + offset) % K) as usize];
                        let c = &clients[w as usize];
                        let mut spend = Spend::default();
                        let id = id_of(a);
                        let outcome = match op {
                            Operation::Search => {
                                check_search(c.search(&a.scope, &a.token, d, &mut spend).await, &id)
                            }
                            Operation::Get => {
                                check_get(c.family, c.get(&a.scope, &id, d, &mut spend).await, a)
                            }
                            Operation::ExtractCode => check_extract(
                                c.family,
                                c.get(&a.scope, &id, d, &mut spend).await,
                                op,
                                &a.code,
                            ),
                            _ => check_extract(
                                c.family,
                                c.get(&a.scope, &id, d, &mut spend).await,
                                op,
                                &a.link,
                            ),
                        };
                        Done::of(outcome, spend)
                    })
                })
            }
            Operation::Delete => {
                let victims = Arc::new(self.of(Role::Victim, Some(&delete_scope(cell.ordinal))));
                Arc::new(move |w, i, d| {
                    let (clients, victims) = (clients.clone(), victims.clone());
                    Box::pin(async move {
                        let a = &victims[(i + offset) as usize];
                        let mut spend = Spend::default();
                        let r = clients[w as usize]
                            .delete(&a.scope, &id_of(a), d, &mut spend)
                            .await;
                        Done::of(r.map_or_else(from_error, |()| Outcome::Exact), spend)
                    })
                })
            }
            Operation::Clear | Operation::Wait => {
                let ordinal = cell.ordinal;
                let all = cell.scope == Some(ClearScope::All);
                Arc::new(move |w, i, d| {
                    let clients = clients.clone();
                    Box::pin(async move {
                        let scope = if all {
                            read_scope()
                        } else {
                            clear_scope(ordinal, i + offset)
                        };
                        let mut spend = Spend::default();
                        let r = clients[w as usize].clear(&scope, d, &mut spend).await;
                        Done::of(r.map_or_else(from_error, |()| Outcome::Exact), spend)
                    })
                })
            }
        }
    }

    fn postcheck<'a>(
        &'a self,
        cell: &'a PlannedCell,
        rows: &'a mut Vec<OpRow>,
        end: Option<Instant>,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<String>, String>> + Send + 'a>> {
        Box::pin(async move {
            let c = &self.clients[0];
            let deadline = verify_deadline(end);
            let mut spend = Spend::default();
            let ids = |v: Vec<Summary>| v.into_iter().map(|s| s.id).collect::<BTreeSet<_>>();
            let reason = |e: OpError| format!("postcheck listing: {}", e.reason());
            match (cell.operation, cell.scope) {
                (Operation::Delete, _) => {
                    let scope = delete_scope(cell.ordinal);
                    let retained =
                        ids(c.list(&scope, deadline, &mut spend).await.map_err(reason)?);
                    let survivors: BTreeSet<String> = self
                        .of(Role::Survivor, Some(&scope))
                        .iter()
                        .map(id_of)
                        .collect();
                    let victims: Vec<String> = self
                        .of(Role::Victim, Some(&scope))
                        .iter()
                        .map(id_of)
                        .collect();
                    Ok(postcheck_delete(
                        &retained,
                        &survivors,
                        &victims,
                        rows,
                        cell.warmup,
                    ))
                }
                (Operation::Clear, Some(ClearScope::Recipient)) => {
                    let mut counts = Vec::new();
                    for s in 0..cell.warmup + cell.planned {
                        let scope = clear_scope(cell.ordinal, s);
                        counts.push(
                            c.list(&scope, deadline, &mut spend)
                                .await
                                .map_err(reason)?
                                .len() as u64,
                        );
                    }
                    let sentinel = c
                        .list(&sentinel_scope(), deadline, &mut spend)
                        .await
                        .map_err(reason)?;
                    let read = ids(c
                        .list(&read_scope(), deadline, &mut spend)
                        .await
                        .map_err(reason)?);
                    let want: BTreeSet<String> = self.reads().iter().map(id_of).collect();
                    let intact = sentinel.len() as u32 == SURVIVORS && read == want;
                    Ok(postcheck_clear(&counts, rows, cell.warmup, intact))
                }
                (Operation::Clear, _) => {
                    // The global clear: afterwards the store is empty.
                    let left = match c.all_ids(deadline).await.map_err(reason)? {
                        Some(ids) => ids.len() as u64,
                        None => {
                            let mut n = background_count(c, deadline).await.map_err(reason)?;
                            let scopes: BTreeSet<Scope> =
                                self.fixtures.iter().map(|f| f.scope.clone()).collect();
                            for s in scopes {
                                n += c
                                    .list(&s, deadline, &mut spend)
                                    .await
                                    .map_err(reason)?
                                    .len() as u64;
                            }
                            n
                        }
                    };
                    if left == 0 {
                        Ok(Vec::new())
                    } else {
                        invalidate(rows, None, "the store is not empty after the global clear");
                        Ok(vec![format!(
                            "{left} messages remain after the global clear"
                        )])
                    }
                }
                _ => Ok(Vec::new()),
            }
        })
    }
}

// ============================================================================
// The complete batch ledger (spec AC6, R5, R6)
// ============================================================================

/// What the store must hold at batch end, derived only from authored
/// fixtures, the fill's confirmed background and the terminal rows — never
/// from a fresh server answer. `kept` must all be present, `gone` all
/// absent; `unsure` (a slot whose row is already a failure the postcheck
/// named) is not held either way. `waits` is each future-wait attempt's
/// scope, token and whether its delivery was acknowledged.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Expected {
    pub kept: BTreeSet<String>,
    pub gone: BTreeSet<String>,
    pub unsure: BTreeSet<String>,
    pub waits: Vec<(Scope, String, bool)>,
}

/// The row that ended slot `slot` of a cell, if it started: warmup rows hold
/// slots `0..warmup`, measured row `i` holds `warmup + i`.
fn slot_row(rec: &CellRecord, warmup: u32, slot: u32) -> Option<&OpRow> {
    if slot < warmup {
        rec.warmup.as_ref()?.rows.iter().find(|r| r.index == slot)
    } else {
        rec.measured.rows.iter().find(|r| r.index == slot - warmup)
    }
}

/// Did the row's operation take effect, as far as the client knows? `Some`
/// for an exact answer (yes) or a completed refusal (no); `None` when the
/// row is already a wrong result or its effect is unknown.
fn took_effect(op: Operation, r: Option<&OpRow>) -> Option<bool> {
    match r.map(|r| &r.outcome) {
        None => Some(false),
        Some(Outcome::Exact) => Some(true),
        Some(o @ Outcome::Failed { .. }) if !uncertain(op, o) => Some(false),
        Some(_) => None,
    }
}

/// The expected ledger of a batch (R6): background, the read set, every
/// delete cell's victims (gone where the delete was exact, kept where it was
/// refused or never started) and survivors, every recipient-clear slot's
/// scope (empty where the clear was exact, intact otherwise), the external
/// sentinel, and every future-wait attempt with its acknowledgement.
pub fn expected_ledger(
    seed: u64,
    background: &BTreeSet<String>,
    fixtures: &[Authored],
    cells: &[PlannedCell],
    recs: &[CellRecord],
) -> Expected {
    let mut e = Expected {
        kept: background.clone(),
        ..Expected::default()
    };
    let id = |a: &Authored| a.id.clone().unwrap_or_default();
    let put = |e: &mut Expected, ids: Vec<String>, effect: Option<bool>| {
        let into = match effect {
            Some(true) => &mut e.gone,
            Some(false) => &mut e.kept,
            None => &mut e.unsure,
        };
        into.extend(ids);
    };
    for a in fixtures {
        if matches!(a.role, Role::Read | Role::Survivor | Role::Sentinel) {
            e.kept.insert(id(a));
        }
    }
    for (cell, rec) in cells.iter().zip(recs) {
        match cell.operation {
            Operation::Delete => {
                let scope = delete_scope(cell.ordinal);
                let victims: Vec<&Authored> = fixtures
                    .iter()
                    .filter(|f| f.role == Role::Victim && f.scope == scope)
                    .collect();
                for (slot, v) in victims.iter().enumerate() {
                    let r = slot_row(rec, cell.warmup, slot as u32);
                    put(&mut e, vec![id(v)], took_effect(Operation::Delete, r));
                }
            }
            Operation::Clear if cell.scope == Some(ClearScope::Recipient) => {
                for slot in 0..cell.warmup + cell.planned {
                    let scope = clear_scope(cell.ordinal, slot);
                    let ids = fixtures
                        .iter()
                        .filter(|f| f.role == Role::ClearScope && f.scope == scope)
                        .map(id)
                        .collect();
                    let r = slot_row(rec, cell.warmup, slot);
                    put(&mut e, ids, took_effect(Operation::Clear, r));
                }
            }
            Operation::Wait => {
                for slot in 0..cell.warmup + cell.planned {
                    let scope = wait_scope_of(cell.ordinal, slot);
                    let token =
                        author(seed, Role::Future, cell.ordinal * 1_000 + slot, &scope).token;
                    let acked = slot_row(rec, cell.warmup, slot)
                        .and_then(|r| r.wait.as_ref())
                        .is_some_and(|w| w.ack_ns.is_some());
                    e.waits.push((scope, token, acked));
                }
            }
            _ => {}
        }
    }
    // An id can only be in one place; a kept one wins over an unsure one.
    let kept = e.kept.clone();
    e.unsure.retain(|i| !kept.contains(i));
    e
}

/// The scope of a future wait's attempt `slot` in wait cell `ordinal`: fresh
/// per attempt (spec AC7), shared by both surfaces' ledgers.
pub fn wait_scope_of(ordinal: u32, slot: u32) -> Scope {
    Scope::new(&format!("apiwt{ordinal:01}{slot:04}x"))
}

/// One wait scope's listing beside its expectation (scope, token, acked).
pub type WaitView<'a> = (Vec<Summary>, &'a (Scope, String, bool));

/// Compare what the store holds against `want` (untimed): every kept id
/// present, every gone id absent, no id that nothing accounts for, and
/// every wait scope holding exactly its acknowledged delivery. On a
/// per-mailbox store only the scopes the batch addressed can be listed.
pub fn ledger_problems(
    want: &Expected,
    observed: &BTreeSet<String>,
    waits: &[WaitView<'_>],
) -> Vec<String> {
    let mut out = Vec::new();
    let missing: Vec<&String> = want.kept.difference(observed).collect();
    if !missing.is_empty() {
        out.push(format!(
            "{} expected id(s) missing, e.g. {}",
            missing.len(),
            missing[0]
        ));
    }
    let lingering: Vec<&String> = want.gone.intersection(observed).collect();
    if !lingering.is_empty() {
        out.push(format!(
            "{} deleted or cleared id(s) still present, e.g. {}",
            lingering.len(),
            lingering[0]
        ));
    }
    let mut wait_ids = BTreeSet::new();
    for (got, (scope, token, acked)) in waits {
        let mine = got
            .iter()
            .filter(|s| s.subject.contains(token.as_str()))
            .count();
        let want_n = usize::from(*acked);
        if mine != want_n || got.len() != want_n {
            out.push(format!(
                "{} holds {} message(s), {mine} of them its attempt's, not {want_n}",
                scope.address,
                got.len()
            ));
        }
        wait_ids.extend(got.iter().map(|s| s.id.clone()));
    }
    let extra: Vec<&String> = observed
        .iter()
        .filter(|i| !want.kept.contains(*i) && !want.unsure.contains(*i) && !wait_ids.contains(*i))
        .collect();
    if !extra.is_empty() {
        out.push(format!(
            "{} unaccounted id(s), e.g. {}",
            extra.len(),
            extra[0]
        ));
    }
    out
}

/// A mismatch cannot be attributed to one cell: every destructive or wait
/// success of the batch becomes a wrong result, and every such cell names
/// the problems (spec AC6).
pub fn invalidate_batch(recs: &mut [CellRecord], problems: &[String]) {
    if problems.is_empty() {
        return;
    }
    for r in recs
        .iter_mut()
        .filter(|r| r.operation.destructive() || r.operation == Operation::Wait)
    {
        for ran in r.warmup.iter_mut().chain(std::iter::once(&mut r.measured)) {
            for row in ran.rows.iter_mut() {
                if row.outcome == Outcome::Exact {
                    row.outcome = Outcome::WrongResult {
                        detail: "the final ledger check failed".into(),
                    };
                }
            }
        }
        r.postcheck.extend(problems.iter().cloned());
    }
}

/// Every scope a batch addressed, for a store with no single listing.
fn addressed_scopes(fixtures: &[Authored], want: &Expected, family: Family) -> Vec<Scope> {
    let mut scopes: BTreeSet<Scope> = fixtures.iter().map(|f| f.scope.clone()).collect();
    match family {
        Family::Swarmail => {
            scopes.insert(default_inbox());
        }
        _ => scopes.extend((0..BACKGROUND).map(background_scope)),
    }
    for (s, _, _) in &want.waits {
        scopes.remove(s);
    }
    scopes.into_iter().collect()
}

/// The final batch check, the same on both surfaces (spec AC6, R5, R6):
/// read the store untimed through the target's native API — never a
/// measurement — derive what it must hold from the authored ledger and the
/// terminal rows, and invalidate the batch's destructive and wait successes
/// on any mismatch. Returns the problems.
pub async fn final_ledger(
    client: &clients::Client,
    (seed, background): (u64, &BTreeSet<String>),
    fixtures: &[Authored],
    cells: &[PlannedCell],
    recs: &mut [CellRecord],
    chunk_end: Option<Instant>,
) -> Vec<String> {
    // Its own bound, and never past the chunk's end (AC5): the chunk
    // deadline is a stopping reason for verification too.
    let deadline = verify_deadline(chunk_end);
    let family = client.family;
    // Every id under its ledger name: the fixtures' resolved ids, each
    // listing's ids and each wait scope's (the background already is).
    let keyed: Vec<Authored> = fixtures
        .iter()
        .map(|a| Authored {
            id: a.id.as_deref().map(|id| ledger_key(family, &a.scope, id)),
            ..a.clone()
        })
        .collect();
    let want = expected_ledger(seed, background, &keyed, cells, recs);
    let mut spend = Spend::default();
    let observed = match client.all_ids(deadline).await {
        Ok(Some(all)) => Ok(all.into_iter().collect::<BTreeSet<_>>()),
        Ok(None) => {
            let mut all = BTreeSet::new();
            let mut err = None;
            for scope in addressed_scopes(fixtures, &want, client.family) {
                let listed = if scope == default_inbox() {
                    clients::swarmail::list(&client.conn, &scope, None, deadline, &mut spend).await
                } else {
                    client.list(&scope, deadline, &mut spend).await
                };
                match listed {
                    Ok(v) => all.extend(v.iter().map(|s| ledger_key(family, &scope, &s.id))),
                    Err(e) => {
                        err = Some(e);
                        break;
                    }
                }
            }
            err.map_or(Ok(all), Err)
        }
        Err(e) => Err(e),
    };
    let mut waits = Vec::new();
    let mut problems = Vec::new();
    for w in &want.waits {
        match client.list(&w.0, deadline, &mut spend).await {
            Ok(got) => {
                let got = got
                    .into_iter()
                    .map(|s| Summary {
                        id: ledger_key(family, &w.0, &s.id),
                        ..s
                    })
                    .collect();
                waits.push((got, w));
            }
            Err(e) => problems.push(format!("{}: {}", w.0.address, e.reason())),
        }
    }
    match observed {
        Ok(observed) => {
            // A shared store's listing includes the wait deliveries; a
            // per-mailbox one was not listed there above.
            problems.extend(ledger_problems(&want, &observed, &waits));
        }
        Err(e) => problems.push(format!("ledger listing: {}", e.reason())),
    }
    invalidate_batch(recs, &problems);
    problems
}
