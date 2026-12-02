//! Fixture-proven trial transcripts (issue #391; decision 0143, accepted
//! 2026-12-02).
//!
//! A transcript is the ordered record of what each assigned agent said and
//! which MCP tools it called, with which arguments and which results, kept
//! as private run output beside `result.json`. Nothing in it is copied from
//! the agent's raw output: every leaf is a closed label, a bounded integer,
//! or a reference to a fixture fact the verifier can rebuild from the bound
//! row's task and roster ("agent 0's assigned inbox"). Prose, dynamic
//! values and anything unproven become typed omission markers.
//!
//! Three owners, kept apart:
//!
//! - the **projector** ([`SessionProjector`], [`claude_stream`],
//!   [`codex_exec`]) turns a source's events into closed events, under the
//!   input, frame, depth, event and in-flight caps, stopping at the first
//!   exceeded limit with the limit recorded;
//! - [`fit`] budgets the encoded trial to [`TRIAL_LIMIT`] deterministically,
//!   in assignment order, keeping a valid ordered prefix;
//! - the **verifier** ([`verify`]) reads the exact bytes again, by itself:
//!   unsafe strings refuse by name before any shape check, then the closed
//!   schema, canonical encoding, caps, ordinals and references against the
//!   row's task. Its errors are finite labels only.
//!
//! Authority: decision 0143 was accepted by the operator on 2026-12-02. It
//! permits the runner-owned bounded stdout reader on direct Claude/Codex
//! launches, the dsh private session read after reap and the nested driver
//! handoff as a closed projection ([`capture`]), and metadata version 2
//! binds the companion in every new leaf ([`crate::artifacts::AUTHORITY`]).
//! No pinned producer's source format has yet been proved against a real
//! signed-in CLI, so the shipped availability decision ([`live_proved`])
//! admits no route: a started wrapper session records
//! `live_contract_unproved` until the operator's paid live proof for that
//! route is recorded, and a child flag, environment or self-reported
//! version cannot promote it.
use crate::runner::TrialResult;
use serde::{Deserialize, Serialize};

/// The companion's fixed name in a retained leaf.
pub const FILE: &str = "transcript.json";
/// The only transcript schema.
pub const SCHEMA_VERSION: u32 = 1;
/// The encoded trial, at most.
pub const TRIAL_LIMIT: usize = 256 * 1024;
/// One source frame (a JSON line), at most.
pub const FRAME_LIMIT: usize = 64 * 1024;
/// Source input inspected per session, at most.
pub const INPUT_LIMIT: usize = 4 * 1024 * 1024;
/// JSON nesting depth of one source frame or transcript, at most.
pub const DEPTH_LIMIT: usize = 16;
/// Retained events per session, at most.
pub const EVENT_LIMIT: usize = 1024;
/// Calls awaiting their result per session, at most.
pub const IN_FLIGHT_LIMIT: usize = 64;
/// The fixture's planted canary: a transcript carrying it is refused as
/// `secret_present`. Any string naming a canary is treated the same way.
pub const PLANTED_CANARY: &str = "swarmail-eval-planted-canary";

/// Which kind of agent produced the sessions, rebuilt from the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    /// The oracle and null controls: no model conversation exists.
    Builtin,
    /// An operator argv with no reviewed source contract.
    External,
    Claude,
    Codex,
    Dsh,
    /// A refused request: no agent was resolved.
    None,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Route {
    Direct,
    ViaBrokkr,
    NotApplicable,
}
/// Why a component, or part of one, has no evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    SourceUnsupported,
    NotStarted,
    Builtin,
    FormatUnknown,
    Interrupted,
    /// Decision 0143's launch exception was not accepted when the record
    /// was built: written only by the offline generation of 2026-12-01,
    /// still read so that evidence is validated rather than lost.
    LaunchExceptionPending,
    /// The route's capture is connected, but the pinned producer's source
    /// contract has not been proved against the real signed-in CLI: the
    /// projection is discarded and this typed absence stands in for it.
    LiveContractUnproved,
    /// No recognized source record established this component: zero
    /// events here is not an observation.
    CoverageUnknown,
    /// A call whose reply the completed source never carried.
    MissingReply,
    OrphanReply,
    UnknownLifecycle,
    Truncated,
    /// The candidate failed the proof before retention; its bytes were
    /// discarded and this record stands in their place.
    ProofFailed,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", content = "reason", rename_all = "snake_case")]
pub enum Component {
    Observed,
    /// A proved prefix: what is retained was observed, what follows is not.
    Partial(Reason),
    Unavailable(Reason),
}
impl Component {
    fn evidenced(self) -> bool {
        !matches!(self, Component::Unavailable(_))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    pub messages: Component,
    pub calls: Component,
    pub arguments: Component,
    pub results: Component,
}
impl Coverage {
    pub fn unavailable(reason: Reason) -> Self {
        let c = Component::Unavailable(reason);
        Self {
            messages: c,
            calls: c,
            arguments: c,
            results: c,
        }
    }
    pub fn observed() -> Self {
        Self {
            messages: Component::Observed,
            calls: Component::Observed,
            arguments: Component::Observed,
            results: Component::Observed,
        }
    }
    fn any_evidenced(&self) -> bool {
        self.all().iter().any(|c| c.evidenced())
    }
    fn all(&self) -> [Component; 4] {
        [self.messages, self.calls, self.arguments, self.results]
    }
    /// Every evidenced component becomes a prefix ending for `reason`.
    fn close(&mut self, reason: Reason) {
        for c in [
            &mut self.messages,
            &mut self.calls,
            &mut self.arguments,
            &mut self.results,
        ] {
            partial(c, reason);
        }
    }
}
fn partial(c: &mut Component, reason: Reason) {
    if *c == Component::Observed {
        *c = Component::Partial(reason);
    }
}
/// Which limit ended a session's retained prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Truncation {
    None,
    TrialBudget,
    EventCap,
    InputCap,
    FrameCap,
    DepthCap,
    InFlightCap,
}
/// Why a span is not retained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Omission {
    /// Free text with no whole fixture fact in it.
    Prose,
    /// A value the verifier cannot rebuild offline (a code, an id, a time).
    DynamicValue,
    /// A nested object or array.
    Structured,
    /// A key outside the reviewed vocabulary.
    UntrustedKey,
}
/// One retained span: a fixture fact by role, or an omission marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "part", rename_all = "snake_case", deny_unknown_fields)]
pub enum Part {
    /// The assigned inbox of roster agent `agent`.
    Inbox {
        agent: u8,
    },
    /// The assigned login identity of roster agent `agent`.
    Identity {
        agent: u8,
    },
    /// An inbox of the fixture's synthetic shape that is no assigned one.
    UnassignedInbox,
    /// An address in the fixture's synthetic domain that is no assigned one.
    UnassignedIdentity,
    AppUrl,
    McpUrl,
    Omitted {
        reason: Omission,
    },
}
const fn omitted(reason: Omission) -> Part {
    Part::Omitted { reason }
}
/// One argument value. There is no number: every producer-supplied
/// number (an id, a count, an account number) is a `dynamic_value`
/// omission; only harness ordinals are serialized, in their declared
/// positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Value {
    Fact { fact: Part },
    Bool { value: bool },
    Null,
    EmptyString,
}
/// The reviewed tool vocabulary: Swarmail's MCP tools and the fixture's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    SwarmailSearchEmails,
    SwarmailGetEmail,
    SwarmailGetLatestEmail,
    SwarmailGetDeliverabilityReport,
    SwarmailDeleteEmail,
    SwarmailClearInbox,
    SwarmailClearAll,
    SwarmailWaitForEmail,
    SwarmailExtractLinks,
    SwarmailExtractCodes,
    SwarmailSeedEmail,
    SwarmailSetChaos,
    SwarmailClearChaos,
    SwarmailWaitForCode,
    SwarmailWaitForLink,
    SwarmailCreateInbox,
    SwarmailListAttachments,
    SwarmailGetAttachment,
    EvalHttp,
    /// An MCP tool outside the vocabulary: its arguments are not retained.
    Other,
}
/// The MCP server the wrappers register Swarmail under.
pub const SWARMAIL_SERVER: &str = crate::wrappers::SWARMAIL_SERVER;
/// The MCP server the wrappers register the fixture's `eval_http` under.
pub const FIXTURE_SERVER: &str = "fixture";
impl Tool {
    /// A tool by its exact server and name: Swarmail's tools only on the
    /// Swarmail server, `eval_http` only on the fixture's. A reviewed name
    /// on any other server (a competitor's, a user's) is `Other`.
    pub fn of(server: &str, name: &str) -> Self {
        let t = match serde_json::from_value(serde_json::Value::String(name.into())) {
            Ok(t) => t,
            Err(_) => return Tool::Other,
        };
        match (server, t) {
            (FIXTURE_SERVER, Tool::EvalHttp) => Tool::EvalHttp,
            (SWARMAIL_SERVER, Tool::EvalHttp | Tool::Other) => Tool::Other,
            (SWARMAIL_SERVER, t) => t,
            _ => Tool::Other,
        }
    }
    /// The argument keys this tool's reviewed input schema declares; any
    /// other key is `untrusted`, its name and value not retained.
    pub fn keys(self) -> &'static [Key] {
        use Key::*;
        match self {
            Tool::SwarmailSearchEmails => &[Inbox, To, From, Subject, SinceMs, Limit, Offset],
            Tool::SwarmailGetEmail
            | Tool::SwarmailDeleteEmail
            | Tool::SwarmailExtractLinks
            | Tool::SwarmailExtractCodes
            | Tool::SwarmailGetDeliverabilityReport
            | Tool::SwarmailListAttachments => &[Id],
            Tool::SwarmailGetAttachment => &[Id, Index],
            Tool::SwarmailGetLatestEmail => &[Inbox, Count],
            Tool::SwarmailClearInbox => &[Inbox],
            Tool::SwarmailWaitForEmail => &[Inbox, To, From, Subject, SinceMs, Count, TimeoutMs],
            Tool::SwarmailWaitForCode | Tool::SwarmailWaitForLink => {
                &[Inbox, To, From, Subject, SinceMs, TimeoutMs]
            }
            Tool::SwarmailSeedEmail => &[Inbox, From, To, Subject, Text, Html],
            Tool::SwarmailSetChaos => &[Event, Probability, DelayMs],
            Tool::SwarmailCreateInbox => &[Inbox, Name],
            Tool::EvalHttp => &[Method, Path, Body],
            Tool::SwarmailClearAll | Tool::SwarmailClearChaos | Tool::Other => &[],
        }
    }
}
/// Whether a fixture fact may stand in this field: an address field holds
/// an inbox or identity, a free-text field any fact, and an id, count,
/// time or method field none at all.
pub fn admits(key: Key, fact: Part) -> bool {
    use Key::*;
    match fact {
        Part::Omitted { reason } => !matches!(reason, Omission::UntrustedKey) || key == Untrusted,
        Part::Inbox { .. }
        | Part::Identity { .. }
        | Part::UnassignedInbox
        | Part::UnassignedIdentity => matches!(
            key,
            Inbox | From | To | Name | Query | Subject | Text | Html | Body
        ),
        Part::AppUrl | Part::McpUrl => matches!(key, Query | Subject | Text | Html | Body),
    }
}
/// The reviewed argument keys, across the vocabulary's input schemas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Key {
    Inbox,
    Id,
    EmailId,
    Query,
    From,
    To,
    Subject,
    Text,
    Html,
    TimeoutMs,
    SinceMs,
    Limit,
    Offset,
    Index,
    Event,
    Probability,
    DelayMs,
    Count,
    Name,
    Filename,
    Method,
    Path,
    Body,
    /// A key outside the vocabulary; its name and value are not retained.
    Untrusted,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Argument {
    pub key: Key,
    pub value: Value,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Ok,
    /// The tool answered with nothing: an empty list, object or text.
    Empty,
    ToolError,
}
/// One observed event. `seq` is the session's local order; `group` is the
/// source record it came from (events sharing a group arrived together and
/// the source gives no finer timing); `call` is a session-local ordinal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    Message {
        seq: u32,
        group: u32,
        parts: Vec<Part>,
    },
    Call {
        seq: u32,
        group: u32,
        call: u32,
        tool: Tool,
        arguments: Vec<Argument>,
    },
    Result {
        seq: u32,
        group: u32,
        call: u32,
        outcome: Outcome,
        parts: Vec<Part>,
    },
}
impl Event {
    fn order(&self) -> (u32, u32) {
        match self {
            Event::Message { seq, group, .. }
            | Event::Call { seq, group, .. }
            | Event::Result { seq, group, .. } => (*seq, *group),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Session {
    pub session: u32,
    pub coverage: Coverage,
    pub truncation: Truncation,
    pub events: Vec<Event>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transcript {
    pub schema_version: u32,
    pub trial_id: String,
    /// The row's catalogue task, if it names one; a refused row's arbitrary
    /// request text is never copied.
    pub task: Option<String>,
    /// That task's definition digest, as the row binds it: a transcript
    /// carried into a leaf of another task refuses even when the agent
    /// counts agree.
    pub definition_sha256: Option<String>,
    pub source: SourceKind,
    pub route: Route,
    pub sessions: Vec<Session>,
}

impl Transcript {
    /// Whether this is a verified `proof_failed` fallback: some session's
    /// candidate failed the proof and was discarded before retention.
    pub fn failed_proof(&self) -> bool {
        self.sessions.iter().any(|s| {
            s.coverage
                .all()
                .contains(&Component::Unavailable(Reason::ProofFailed))
        })
    }
}

/// The source kind and route a row's agent stands for.
pub fn source_of(row: &TrialResult) -> (SourceKind, Route) {
    use crate::provenance::{AgentKind, ToolSurface};
    let agent = &row.provenance.agent;
    match (&agent.kind, &agent.tool_surface) {
        (_, ToolSurface::Wrapper { profile, .. }) => (
            match profile.family() {
                "claude" => SourceKind::Claude,
                "codex" => SourceKind::Codex,
                _ => SourceKind::Dsh,
            },
            if profile.via_brokkr() {
                Route::ViaBrokkr
            } else {
                Route::Direct
            },
        ),
        (AgentKind::Builtin, _) => (SourceKind::Builtin, Route::NotApplicable),
        (AgentKind::External, _) => (SourceKind::External, Route::NotApplicable),
        (AgentKind::Invalid, _) => (SourceKind::None, Route::NotApplicable),
    }
}
/// The row's assigned agent count: its task's, or none for a refused row.
pub fn assigned(row: &TrialResult) -> usize {
    row.task
        .as_deref()
        .and_then(crate::tasks::find)
        .map_or(0, |t| t.agent_count as usize)
}
/// The task identity a transcript of `row` binds: a catalogue task and the
/// definition digest the row records for it.
pub fn task_binding(row: &TrialResult) -> (Option<String>, Option<String>) {
    let task = row.task.clone().filter(|t| crate::tasks::find(t).is_some());
    let definition = match &row.provenance.task.definition_sha256 {
        crate::provenance::Availability::Present { value, .. } if task.is_some() => {
            Some(value.clone())
        }
        _ => None,
    };
    (task, definition)
}
/// What the row's launch evidence says of roster agent `index`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifecycle {
    /// No launch evidence: the agent never started (a synthesized or
    /// cancelled slot, a refused request).
    NotStarted,
    /// Launch evidence (an exit entry) with neither a code nor a signal:
    /// the agent started and no exit was observed.
    Interrupted,
    /// The agent ran to an observed exit.
    Exited,
}
pub fn lifecycle(row: &TrialResult, index: usize) -> Lifecycle {
    match row.agent_exits.get(index) {
        None => Lifecycle::NotStarted,
        Some(e) if e.code.is_none() && e.signal.is_none() => Lifecycle::Interrupted,
        Some(_) => Lifecycle::Exited,
    }
}
/// The record of a trial whose sources were not observed: one session per
/// assigned agent, in assignment order, each typed `unavailable` with its
/// reason. A started wrapper session's reason is `live_contract_unproved`
/// while its route's live proof is outstanding ([`live_proved`]).
pub fn unobserved(row: &TrialResult) -> Transcript {
    let (source, route) = source_of(row);
    let reason = match source {
        SourceKind::Builtin => Reason::Builtin,
        SourceKind::External | SourceKind::None => Reason::SourceUnsupported,
        SourceKind::Claude | SourceKind::Codex | SourceKind::Dsh => Reason::LiveContractUnproved,
    };
    let (task, definition_sha256) = task_binding(row);
    Transcript {
        schema_version: SCHEMA_VERSION,
        trial_id: row.trial_id.clone(),
        task,
        definition_sha256,
        source,
        route,
        sessions: (0..assigned(row))
            .map(|i| Session {
                session: i as u32,
                coverage: Coverage::unavailable(match lifecycle(row, i) {
                    Lifecycle::NotStarted => Reason::NotStarted,
                    Lifecycle::Interrupted => Reason::Interrupted,
                    Lifecycle::Exited => reason,
                }),
                truncation: Truncation::None,
                events: Vec::new(),
            })
            .collect(),
    }
}
/// The unobserved record with every session's reason `proof_failed`: what
/// is retained in place of a candidate the proof refused.
pub fn proof_failed(row: &TrialResult) -> Transcript {
    let mut t = unobserved(row);
    for s in &mut t.sessions {
        s.coverage = Coverage::unavailable(Reason::ProofFailed);
    }
    t
}

// ---------------------------------------------------------------- roster

/// One assigned agent's fixture facts. Runtime only: never serialized.
#[derive(Debug, Clone)]
pub struct Assigned {
    pub identity: String,
    pub inbox: String,
}
/// The trial's fixture facts the projector may reference by role. The
/// projector never copies one of them: it emits the role, and the verifier
/// needs only the row's task to judge the role.
///
/// A roster is built from the actual assignment ([`Roster::assigned`]) and
/// carries the trial's private-value registry (the fixture admin bearer and
/// every issued literal, `toolvalues`). A value the registry holds, in any
/// spelling or encoding it searches, is withheld even when it would match a
/// fact; an incomplete registry withholds every fact, so uncertain
/// provenance retains nothing but omissions.
#[derive(Debug, Clone)]
pub struct Roster {
    agents: Vec<Assigned>,
    app_url: String,
    mcp_url: String,
    registry: crate::toolvalues::Registry,
    /// A wrapper's own view ([`Roster::local`]): it knows only its own
    /// agent, at this roster index, so every other inbox or identity is
    /// unresolved there and withheld rather than guessed.
    local: Option<u8>,
    /// The task's agent count, for a local roster's sibling inboxes.
    siblings: u8,
}
const INBOX_NAMES: [&str; 3] = ["ada", "grace", "barbara"];
/// The fixture's synthetic mail domains (the runner's single-agent domain,
/// its routed inbox-isolation domain and the fixture's own).
pub const FIXTURE_DOMAINS: [&str; 3] = ["example.test", "swarmail.test", "fixture.eval"];
fn fixture_domain(domain: &str) -> bool {
    let d = domain.to_ascii_lowercase();
    FIXTURE_DOMAINS
        .iter()
        .any(|f| d == *f || d.ends_with(&format!(".{f}")))
}
/// `eval-<8 hex>-<name>`: the shape of every inbox the runner assigns.
fn inbox_shaped(s: &str) -> bool {
    let Some((short, name)) = s.strip_prefix("eval-").and_then(|r| r.split_once('-')) else {
        return false;
    };
    short.len() == 8 && short.bytes().all(|b| b.is_ascii_hexdigit()) && INBOX_NAMES.contains(&name)
}
fn token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '@' | '+')
}
fn url_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "/-._~%?#=&:+@".contains(c)
}
impl Roster {
    /// The roster of one trial's actual assignment: the assigned agents in
    /// assignment order (the task's agent count, at most three), the
    /// trial's application and MCP URLs, and its sealed registry.
    pub fn assigned(
        agents: Vec<Assigned>,
        app_url: String,
        mcp_url: String,
        registry: crate::toolvalues::Registry,
    ) -> Result<Self, &'static str> {
        if agents.len() > INBOX_NAMES.len()
            || agents
                .iter()
                .enumerate()
                .any(|(i, a)| !inbox_shaped(&a.inbox) || !a.inbox.ends_with(INBOX_NAMES[i]))
        {
            return Err("roster_assignment");
        }
        Ok(Self {
            agents,
            app_url,
            mcp_url,
            registry,
            local: None,
            siblings: 0,
        })
    }
    /// A nested wrapper's roster: its own agent at the index its assigned
    /// inbox names (`ada` 0, `grace` 1, `barbara` 2), the task's agent
    /// count and the trial's URLs. Every assigned inbox is
    /// `eval-<short>-<name>` with the trial's one `short` (the runner's
    /// `identities`), so a sibling's inbox resolves to its agent and any
    /// other inbox-shaped value is unassigned. A sibling's login identity
    /// is random and unknown here, so it, and any fixture-domain address
    /// not the wrapper's own, is withheld as a `dynamic_value` omission.
    /// The wrapper holds no registry: the runner reconciles the projection
    /// against the full roster and its sealed registry ([`reconcile`]).
    pub fn local(
        own: Assigned,
        agents: usize,
        app_url: String,
        mcp_url: String,
    ) -> Result<Self, &'static str> {
        let index = INBOX_NAMES
            .iter()
            .position(|n| own.inbox.ends_with(&format!("-{n}")))
            .filter(|i| inbox_shaped(&own.inbox) && *i < agents && agents <= INBOX_NAMES.len())
            .ok_or("roster_assignment")?;
        Ok(Self {
            agents: vec![own],
            app_url,
            mcp_url,
            registry: crate::toolvalues::Registry::new(),
            local: Some(index as u8),
            siblings: agents as u8,
        })
    }
    /// How many agents the roster assigns.
    pub fn len(&self) -> usize {
        self.agents.len()
    }
    pub fn is_empty(&self) -> bool {
        self.agents.is_empty()
    }
    /// The role of an exact value, if it is a whole fixture fact.
    pub fn fact(&self, value: &str) -> Option<Part> {
        if value.is_empty() || self.registry.withholds(value) {
            return None;
        }
        if value == self.mcp_url {
            return Some(Part::McpUrl);
        }
        if value == self.app_url {
            return Some(Part::AppUrl);
        }
        for (i, a) in self.agents.iter().enumerate() {
            let agent = self.local.unwrap_or(i as u8);
            if value == a.identity {
                return Some(Part::Identity { agent });
            }
            if value == a.inbox {
                return Some(Part::Inbox { agent });
            }
        }
        if self.local.is_some() {
            if !inbox_shaped(value) {
                return None;
            }
            let short = &self.agents[0].inbox[..self.agents[0].inbox.len()
                - INBOX_NAMES[self.local.unwrap_or(0) as usize].len()];
            return Some(
                INBOX_NAMES[..self.siblings as usize]
                    .iter()
                    .position(|n| value.strip_prefix(short) == Some(n))
                    .map_or(Part::UnassignedInbox, |j| Part::Inbox { agent: j as u8 }),
            );
        }
        if inbox_shaped(value) {
            return Some(Part::UnassignedInbox);
        }
        match value.rsplit_once('@') {
            Some((local, domain))
                if !local.is_empty() && !local.contains('@') && fixture_domain(domain) =>
            {
                Some(Part::UnassignedIdentity)
            }
            _ => None,
        }
    }
    /// Free text as ordered fixture facts with omission markers between.
    /// Only whole, unambiguous tokens match: a URL by its exact span up to
    /// a non-URL character, every other fact as a whole token.
    pub fn scan(&self, text: &str) -> Vec<Part> {
        let mut parts = Vec::new();
        let mut prose = false;
        fn emit(parts: &mut Vec<Part>, prose: &mut bool, part: Option<Part>) {
            match part {
                Some(p) => {
                    if std::mem::take(prose) {
                        parts.push(omitted(Omission::Prose));
                    }
                    parts.push(p);
                }
                None => *prose = true,
            }
        }
        let mut i = 0;
        while i < text.len() {
            let rest = &text[i..];
            let c = rest.chars().next().expect("in bounds");
            if rest.starts_with("http://") || rest.starts_with("https://") {
                let end = rest.find(|c| !url_char(c)).unwrap_or(rest.len());
                let url = rest[..end].trim_end_matches(['.', ',', ':']);
                let part = [(&self.mcp_url, Part::McpUrl), (&self.app_url, Part::AppUrl)]
                    .into_iter()
                    .find(|(u, _)| u.as_str() == url)
                    .map(|(_, p)| p);
                emit(&mut parts, &mut prose, part);
                i += end;
            } else if token_char(c) {
                let end = rest.find(|c| !token_char(c)).unwrap_or(rest.len());
                // Sentence punctuation is not part of a fact.
                let token = rest[..end].trim_end_matches(['.', '-', '_']);
                emit(&mut parts, &mut prose, self.fact(token));
                i += end;
            } else {
                if !c.is_whitespace() {
                    prose = true;
                }
                i += c.len_utf8();
            }
        }
        if prose {
            parts.push(omitted(Omission::Prose));
        }
        parts
    }
}

// ---------------------------------------------------------------- projector

/// One event of a source, after its format parser. Source ids are
/// transient: they correlate a result to its call and are never retained.
#[derive(Debug, Clone, PartialEq)]
pub enum SourceEvent {
    /// A recognized assistant record of the reviewed format: it establishes
    /// the `messages` component even when it carries no text.
    Assistant,
    Message(String),
    Call {
        id: String,
        server: String,
        tool: String,
        arguments: serde_json::Value,
    },
    /// A tool the CLI runs itself (a shell, an editor): not retained. Its
    /// id, when the source gives one, correlates its reply, which is
    /// dropped and never counted as an orphan.
    Builtin {
        id: Option<String>,
    },
    Result {
        id: String,
        is_error: bool,
        content: serde_json::Value,
    },
    /// The source's terminal record: the session completed, so components
    /// it established with no event are observed empty.
    End,
    /// A lifecycle record the parser does not know.
    Unknown,
}
/// The JSON nesting depth of a value.
fn depth(v: &serde_json::Value) -> usize {
    match v {
        serde_json::Value::Array(a) => 1 + a.iter().map(depth).max().unwrap_or(0),
        serde_json::Value::Object(o) => 1 + o.values().map(depth).max().unwrap_or(0),
        _ => 0,
    }
}
/// A call awaiting its reply: its ordinal and its event's position.
#[derive(Debug, Clone, Copy)]
struct Open {
    call: u32,
    at: usize,
}
/// One session's bounded projection.
///
/// Each component starts `unavailable: coverage_unknown`; a recognized
/// event of that component establishes it. A component is observed empty
/// only when the source's terminal record arrives after a recognized
/// assistant record. A stream that ends without its terminal record keeps
/// its proved prefix as `partial: interrupted`.
pub struct SessionProjector<'a> {
    roster: &'a Roster,
    session: Session,
    in_flight: std::collections::BTreeMap<String, Open>,
    /// Ids of calls already answered: a later sighting is an unknown
    /// lifecycle, never a new call or an orphan.
    closed: std::collections::BTreeSet<String>,
    builtin: std::collections::BTreeSet<String>,
    calls: u32,
    group: u32,
    input: usize,
    stopped: bool,
    ended: bool,
    saw_builtin: bool,
    saw_unknown: bool,
    saw_orphan: bool,
}
impl<'a> SessionProjector<'a> {
    pub fn new(roster: &'a Roster, session: u32) -> Self {
        Self {
            roster,
            session: Session {
                session,
                coverage: Coverage::unavailable(Reason::CoverageUnknown),
                truncation: Truncation::None,
                events: Vec::new(),
            },
            in_flight: Default::default(),
            closed: Default::default(),
            builtin: Default::default(),
            calls: 0,
            group: 0,
            input: 0,
            stopped: false,
            ended: false,
            saw_builtin: false,
            saw_unknown: false,
            saw_orphan: false,
        }
    }
    /// Stop at the first exceeded limit: every component keeps its proved
    /// prefix and names the limit; later input is drained, never parsed.
    fn stop(&mut self, why: Truncation) {
        if !self.stopped {
            self.stopped = true;
            self.session.truncation = why;
            self.session.coverage.close(Reason::Truncated);
            // A component the limit cut off before anything established it
            // names the limit too, so a first frame over a cap still yields
            // a valid record of what stopped it.
            let c = &mut self.session.coverage;
            for x in [
                &mut c.messages,
                &mut c.calls,
                &mut c.arguments,
                &mut c.results,
            ] {
                if *x == Component::Unavailable(Reason::CoverageUnknown) {
                    *x = Component::Unavailable(Reason::Truncated);
                }
            }
        }
    }
    /// The source ended early (a dead writer, a deadline, a cancel): what
    /// was observed stays, as a prefix ending for `interrupted`.
    pub fn interrupted(&mut self) {
        if !self.stopped {
            self.stopped = true;
            self.session.coverage.close(Reason::Interrupted);
        }
    }
    fn push(&mut self, make: impl FnOnce(u32) -> Event) -> bool {
        if self.session.events.len() >= EVENT_LIMIT {
            self.stop(Truncation::EventCap);
            return false;
        }
        let seq = self.session.events.len() as u32;
        self.session.events.push(make(seq));
        true
    }
    /// One source record's events, in their exposed order, sharing a group.
    pub fn record(&mut self, events: Vec<SourceEvent>) {
        if self.stopped {
            return;
        }
        let group = self.group;
        self.group += 1;
        for e in events {
            if self.stopped {
                return;
            }
            self.event(group, e);
        }
    }
    /// One raw frame (a JSON line) through `parse`, with the input, frame
    /// and depth caps applied before anything is parsed further.
    pub fn frame(&mut self, line: &[u8], parse: impl Fn(&serde_json::Value) -> Vec<SourceEvent>) {
        if self.stopped {
            return;
        }
        self.input = self.input.saturating_add(line.len() + 1);
        if self.input > INPUT_LIMIT {
            return self.stop(Truncation::InputCap);
        }
        if line.len() > FRAME_LIMIT {
            return self.stop(Truncation::FrameCap);
        }
        if line.iter().all(u8::is_ascii_whitespace) {
            return;
        }
        let Ok(v) = serde_json::from_slice::<serde_json::Value>(line) else {
            // An unreadable frame: the format is not the reviewed one.
            self.stopped = true;
            return self.session.coverage.close(Reason::FormatUnknown);
        };
        if depth(&v) > DEPTH_LIMIT {
            return self.stop(Truncation::DepthCap);
        }
        self.record(parse(&v));
    }
    /// A whole stream of JSON lines; an unterminated last line is a frame
    /// like any other and meets the same caps.
    pub fn stream(&mut self, bytes: &[u8], parse: impl Fn(&serde_json::Value) -> Vec<SourceEvent>) {
        let bytes = bytes.strip_suffix(b"\n").unwrap_or(bytes);
        for line in bytes.split(|b| *b == b'\n') {
            if self.stopped {
                break;
            }
            self.frame(line, &parse);
        }
    }
    fn establish(c: &mut Component) {
        if *c == Component::Unavailable(Reason::CoverageUnknown) {
            *c = Component::Observed;
        }
    }
    fn event(&mut self, group: u32, e: SourceEvent) {
        self.ended = matches!(e, SourceEvent::End);
        match e {
            SourceEvent::End => {}
            SourceEvent::Assistant => Self::establish(&mut self.session.coverage.messages),
            SourceEvent::Message(text) => {
                Self::establish(&mut self.session.coverage.messages);
                let parts = self.roster.scan(&text);
                self.push(|seq| Event::Message { seq, group, parts });
            }
            SourceEvent::Builtin { id } => {
                self.saw_builtin = true;
                if let Some(id) = id {
                    if self.builtin.len() >= IN_FLIGHT_LIMIT {
                        return self.stop(Truncation::InFlightCap);
                    }
                    self.builtin.insert(id);
                }
            }
            SourceEvent::Unknown => self.saw_unknown = true,
            SourceEvent::Call {
                id,
                server,
                tool,
                arguments,
            } => {
                let tool = Tool::of(&server, &tool);
                let arguments = self.arguments(tool, &arguments);
                // A later sighting of an in-flight call is an update to that
                // call: revised arguments apply at its original position.
                if let Some(open) = self.in_flight.get(&id).copied() {
                    if let Some(Event::Call { arguments: a, .. }) =
                        self.session.events.get_mut(open.at)
                    {
                        *a = arguments;
                    }
                    return;
                }
                if self.closed.contains(&id) {
                    self.saw_unknown = true;
                    return;
                }
                if self.in_flight.len() >= IN_FLIGHT_LIMIT {
                    return self.stop(Truncation::InFlightCap);
                }
                Self::establish(&mut self.session.coverage.calls);
                Self::establish(&mut self.session.coverage.arguments);
                let call = self.calls;
                let at = self.session.events.len();
                if self.push(|seq| Event::Call {
                    seq,
                    group,
                    call,
                    tool,
                    arguments,
                }) {
                    self.calls += 1;
                    self.in_flight.insert(id, Open { call, at });
                }
            }
            SourceEvent::Result {
                id,
                is_error,
                content,
            } => {
                if self.builtin.remove(&id) {
                    return;
                }
                let Some(open) = self.in_flight.get(&id).copied() else {
                    if self.closed.contains(&id) {
                        self.saw_unknown = true;
                    } else {
                        self.saw_orphan = true;
                    }
                    return;
                };
                Self::establish(&mut self.session.coverage.results);
                let (outcome, parts) = self.result(is_error, &content);
                let call = open.call;
                if self.push(|seq| Event::Result {
                    seq,
                    group,
                    call,
                    outcome,
                    parts,
                }) {
                    self.in_flight.remove(&id);
                    self.closed.insert(id);
                }
            }
        }
    }
    fn value(&self, key: Key, v: &serde_json::Value) -> Value {
        use serde_json::Value as J;
        let omit = |reason| Value::Fact {
            fact: omitted(reason),
        };
        match v {
            J::Null => Value::Null,
            J::Bool(b) => Value::Bool { value: *b },
            // Every producer-supplied number may be an identifier.
            J::Number(_) => omit(Omission::DynamicValue),
            J::String(s) if s.is_empty() => Value::EmptyString,
            J::String(s) => match self.roster.fact(s) {
                Some(fact) if admits(key, fact) => Value::Fact { fact },
                _ => omit(Omission::DynamicValue),
            },
            J::Array(_) | J::Object(_) => omit(Omission::Structured),
        }
    }
    /// A call's arguments: the tool's reviewed keys, in source order; any
    /// other key, and every argument of an unreviewed tool, is `untrusted`.
    fn arguments(&self, tool: Tool, args: &serde_json::Value) -> Vec<Argument> {
        let untrusted = |reason| Argument {
            key: Key::Untrusted,
            value: Value::Fact {
                fact: omitted(reason),
            },
        };
        if tool == Tool::Other {
            return Vec::new();
        }
        let Some(map) = args.as_object() else {
            return match args {
                serde_json::Value::Null => Vec::new(),
                _ => vec![untrusted(Omission::Structured)],
            };
        };
        map.iter()
            .map(|(k, v)| {
                match serde_json::from_value::<Key>(serde_json::Value::String(k.clone())) {
                    Ok(key) if tool.keys().contains(&key) => Argument {
                        key,
                        value: self.value(key, v),
                    },
                    _ => untrusted(Omission::UntrustedKey),
                }
            })
            .collect()
    }
    fn result(&self, is_error: bool, content: &serde_json::Value) -> (Outcome, Vec<Part>) {
        let text = content_text(content);
        if is_error {
            return (Outcome::ToolError, self.roster.scan(&text));
        }
        let trimmed = text.trim();
        let json = serde_json::from_str::<serde_json::Value>(trimmed).ok();
        if trimmed.is_empty() || json.as_ref().is_some_and(empty_value) {
            return (Outcome::Empty, Vec::new());
        }
        // A JSON reply is scanned value by value, never as one string.
        let parts = match json {
            Some(v) => {
                let mut parts = Vec::new();
                self.json_parts(&v, &mut parts);
                parts
            }
            None => self.roster.scan(&text),
        };
        (Outcome::Ok, parts)
    }
    fn json_parts(&self, v: &serde_json::Value, out: &mut Vec<Part>) {
        use serde_json::Value as J;
        let add = |p: Part, out: &mut Vec<Part>| {
            if !(matches!(p, Part::Omitted { .. }) && out.last() == Some(&p)) {
                out.push(p);
            }
        };
        match v {
            J::String(s) => self.roster.scan(s).into_iter().for_each(|p| add(p, out)),
            J::Array(a) => a.iter().for_each(|v| self.json_parts(v, out)),
            J::Object(o) => o.values().for_each(|v| self.json_parts(v, out)),
            _ => add(omitted(Omission::DynamicValue), out),
        }
    }
    /// The session as observed. A source that reached its terminal record
    /// after a recognized assistant record has its still-unknown components
    /// observed empty, and a call still awaiting its reply closes `results`
    /// as `missing_reply`; one that did not reach it is `interrupted`.
    pub fn finish(mut self) -> Session {
        let c = &mut self.session.coverage;
        if !self.stopped {
            if self.ended && c.messages == Component::Observed {
                for x in [&mut c.calls, &mut c.arguments, &mut c.results] {
                    Self::establish(x);
                }
            }
            if !self.ended {
                c.close(Reason::Interrupted);
            } else if !self.in_flight.is_empty() {
                partial(&mut c.results, Reason::MissingReply);
            }
        }
        if self.saw_builtin {
            partial(&mut c.calls, Reason::Builtin);
        }
        if self.saw_unknown {
            partial(&mut c.calls, Reason::UnknownLifecycle);
        }
        if self.saw_orphan {
            partial(&mut c.results, Reason::OrphanReply);
        }
        self.session
    }
}
fn empty_value(v: &serde_json::Value) -> bool {
    use serde_json::Value as J;
    match v {
        J::Null => true,
        J::String(s) => s.is_empty(),
        J::Array(a) => a.is_empty(),
        J::Object(o) => {
            o.is_empty()
                || (o.len() == 1 && o.values().all(|v| v.as_array().is_some_and(Vec::is_empty)))
        }
        _ => false,
    }
}
/// An MCP result's text: a string, or the text blocks of a content array.
fn content_text(content: &serde_json::Value) -> String {
    use serde_json::Value as J;
    match content {
        J::String(s) => s.clone(),
        J::Array(blocks) => blocks
            .iter()
            .filter_map(|b| b.get("text").and_then(J::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        J::Object(o) => o.get("content").map(content_text).unwrap_or_default(),
        _ => String::new(),
    }
}

/// Split a Claude `mcp__<server>__<tool>` name. Claude joins a server name
/// and a tool name with `__`; the server names the wrappers register
/// (`swarmail`, `fixture`) hold none, so the first separator ends the
/// server.
fn claude_tool(name: &str) -> Option<(&str, &str)> {
    name.strip_prefix("mcp__")?
        .split_once("__")
        .filter(|(s, t)| !s.is_empty() && !t.is_empty())
}
/// Claude Code's `--output-format stream-json` records (the pinned 2.1.329
/// shape; live proof outstanding, `evals/wrappers.md`): assistant `text` and
/// `tool_use` blocks, user `tool_result` blocks, and the terminal `result`
/// record. A recognized assistant record establishes `messages`; init,
/// thinking and diagnostic records carry nothing and establish nothing.
pub fn claude_stream(v: &serde_json::Value) -> Vec<SourceEvent> {
    let blocks = v["message"]["content"].as_array();
    match (v["type"].as_str(), blocks) {
        (Some("assistant"), Some(blocks)) => std::iter::once(SourceEvent::Assistant)
            .chain(blocks.iter().filter_map(|b| match b["type"].as_str() {
                Some("text") => b["text"].as_str().map(|t| SourceEvent::Message(t.into())),
                Some("tool_use") => {
                    let name = b["name"].as_str().unwrap_or_default();
                    let id = b["id"].as_str().filter(|i| !i.is_empty());
                    Some(match (claude_tool(name), id) {
                        (Some((server, tool)), Some(id)) => SourceEvent::Call {
                            id: id.into(),
                            server: server.into(),
                            tool: tool.into(),
                            arguments: b["input"].clone(),
                        },
                        (_, id) => SourceEvent::Builtin {
                            id: id.map(String::from),
                        },
                    })
                }
                Some("thinking" | "redacted_thinking") => None,
                _ => Some(SourceEvent::Unknown),
            }))
            .collect(),
        (Some("user"), Some(blocks)) => blocks
            .iter()
            .filter(|b| b["type"].as_str() == Some("tool_result"))
            .map(|b| SourceEvent::Result {
                id: b["tool_use_id"].as_str().unwrap_or_default().into(),
                is_error: b["is_error"].as_bool().unwrap_or(false),
                content: b["content"].clone(),
            })
            .collect(),
        (Some("result"), _) => vec![SourceEvent::End],
        _ => Vec::new(),
    }
}
/// Codex `exec --json` records (the pinned 0.172.0 shape; live proof
/// outstanding, `evals/wrappers.md`): completed `agent_message` items, and the
/// `mcp_tool_call` item lifecycle — the call at its first sighting, a later
/// sighting revising its arguments in place, its result at completion.
/// Every item record establishes `messages`; `turn.completed` is terminal.
/// Command execution and file changes are the CLI's own tools; reasoning,
/// plan, thread and turn-start records carry nothing.
pub fn codex_exec(v: &serde_json::Value) -> Vec<SourceEvent> {
    let item = &v["item"];
    let kind = v["type"].as_str();
    if kind == Some("turn.completed") {
        return vec![SourceEvent::End];
    }
    if !matches!(
        kind,
        Some("item.started" | "item.updated" | "item.completed")
    ) {
        return Vec::new();
    }
    let completed = kind == Some("item.completed");
    let mut out = vec![SourceEvent::Assistant];
    match item["type"].as_str() {
        Some("agent_message") if completed => out.extend(
            item["text"]
                .as_str()
                .map(|t| SourceEvent::Message(t.into())),
        ),
        Some("agent_message" | "reasoning" | "todo_list") => {}
        Some("mcp_tool_call") => {
            let id = item["id"].as_str().unwrap_or_default().to_string();
            out.push(SourceEvent::Call {
                id: id.clone(),
                server: item["server"].as_str().unwrap_or_default().into(),
                tool: item["tool"].as_str().unwrap_or_default().into(),
                arguments: item["arguments"].clone(),
            });
            if completed {
                let failed = !item["error"].is_null() || item["status"].as_str() == Some("failed");
                let content = match failed {
                    true => item["error"]["message"].clone(),
                    false => item["result"].clone(),
                };
                out.push(SourceEvent::Result {
                    id,
                    is_error: failed,
                    content,
                });
            }
        }
        Some("command_execution" | "file_change" | "web_search") => {
            out.push(SourceEvent::Builtin { id: None })
        }
        _ => out.push(SourceEvent::Unknown),
    }
    out
}

/// dsh 0.2.2-rc.1's private session JSONL, as the wrapper configures it
/// (`session-persistence-jsonl`, uncompressed, unpacked). The shape read
/// here is the pi-ai session record the configuration names, implemented
/// against that documented format and proved only offline with inert
/// stand-ins (`evals/wrappers.md`): `message` records whose `message` is an
/// assistant turn (`text` blocks, `toolCall` blocks with `id`, an
/// `mcp__<server>__<tool>` `name` and `arguments`; `thinking` dropped) or a
/// `toolResult` (`toolCallId`, `content`, `isError`). Every other record
/// (the session header, model changes) carries nothing. A session file has
/// no terminal record: completeness comes from the writer's observed exit,
/// which the runner records after reap ([`capture::dsh`]).
pub fn dsh_session(v: &serde_json::Value) -> Vec<SourceEvent> {
    let m = &v["message"];
    let blocks = m["content"].as_array();
    match (v["type"].as_str(), m["role"].as_str(), blocks) {
        (Some("message"), Some("assistant"), Some(blocks)) => {
            std::iter::once(SourceEvent::Assistant)
                .chain(blocks.iter().filter_map(|b| match b["type"].as_str() {
                    Some("text") => b["text"].as_str().map(|t| SourceEvent::Message(t.into())),
                    Some("toolCall") => {
                        let name = b["name"].as_str().unwrap_or_default();
                        let id = b["id"].as_str().filter(|i| !i.is_empty());
                        Some(match (claude_tool(name), id) {
                            (Some((server, tool)), Some(id)) => SourceEvent::Call {
                                id: id.into(),
                                server: server.into(),
                                tool: tool.into(),
                                arguments: b["arguments"].clone(),
                            },
                            (_, id) => SourceEvent::Builtin {
                                id: id.map(String::from),
                            },
                        })
                    }
                    Some("thinking") => None,
                    _ => Some(SourceEvent::Unknown),
                }))
                .collect()
        }
        (Some("message"), Some("toolResult"), _) => vec![SourceEvent::Result {
            id: m["toolCallId"].as_str().unwrap_or_default().into(),
            is_error: m["isError"].as_bool().unwrap_or(false),
            content: m["content"].clone(),
        }],
        (Some("message"), Some("user"), _) => Vec::new(),
        (Some("message"), _, _) => vec![SourceEvent::Unknown],
        _ => Vec::new(),
    }
}
/// One accepted checkpoint of a nested driver exchange (brokkr v0.15.2),
/// after protocol and identity validation. brokkr's documented checkpoint
/// carries a `step` and its facts in `data`; it documents no content field.
/// The tap recognizes only a checkpoint whose `data.event` is an object
/// holding the family's own native record, read by that family's direct
/// parser — a candidate shape, proved offline with an inert driver and
/// unproved live (`evals/wrappers.md`). Usage steps (`seat-turn`, the
/// session-final steps) and every other checkpoint carry nothing.
pub fn nested_checkpoint(
    family: &str,
    data: &serde_json::Map<String, serde_json::Value>,
) -> Vec<SourceEvent> {
    let Some(event) = data.get("event").filter(|e| e.is_object()) else {
        return Vec::new();
    };
    match family {
        "claude" => claude_stream(event),
        "codex" => codex_exec(event),
        _ => dsh_session(event),
    }
}
/// The source parser of a wrapper family on its direct route.
pub fn parser(family: &str) -> fn(&serde_json::Value) -> Vec<SourceEvent> {
    match family {
        "claude" => claude_stream,
        "codex" => codex_exec,
        _ => dsh_session,
    }
}

// ---------------------------------------------------------------- admission

/// Whether the shipped policy admits a route's projected observations into
/// a retained leaf: only a route whose pinned producer's source contract
/// has been proved live against the real signed-in CLI, recorded in
/// `evals/wrappers.md`. None has been (no paid or authenticated session ran
/// in the delivery that connected the capture), so every wrapper route
/// records `live_contract_unproved`. The decision reads the row's
/// harness-resolved profile alone: no child flag, environment or
/// self-reported version reaches it.
pub fn live_proved(source: SourceKind, route: Route) -> bool {
    // Add a (source, route) pair here only with its recorded live proof.
    let proved: [(SourceKind, Route); 0] = [];
    proved.contains(&(source, route))
}
/// Test equipment, seam builds alone (debug builds, which refuse every real
/// paid selection, `crate::wrappers::SEAM_BUILD`): the runner's own
/// environment may set this to `harness` so the offline proofs can retain
/// an inert child's projection through the normal retention path. A
/// release build never reads it, and the agent's closed environment never
/// carries it to the runner.
pub const HARNESS_ADMISSION_ENV: &str = "EVAL_TEST_TRANSCRIPT_ADMISSION";
/// The admission the runner applies: the shipped policy, or the
/// harness-only admission in a seam build.
pub fn admitted(source: SourceKind, route: Route) -> bool {
    live_proved(source, route) || harness_admission()
}
#[cfg(debug_assertions)]
fn harness_admission() -> bool {
    std::env::var(HARNESS_ADMISSION_ENV).as_deref() == Ok("harness")
}
#[cfg(not(debug_assertions))]
fn harness_admission() -> bool {
    false
}
/// The candidate transcript of `row`: its unobserved record, with each
/// started session's captured projection in its place when the route is
/// admitted. A session with no launch evidence stays `not_started`, one
/// with launch evidence and no capture keeps its lifecycle reason, and an
/// unadmitted route keeps `live_contract_unproved` whatever was captured.
pub fn observed(row: &TrialResult, captured: &[Option<Session>], admitted: bool) -> Transcript {
    let mut t = unobserved(row);
    if !admitted {
        return t;
    }
    for (i, s) in t.sessions.iter_mut().enumerate() {
        if lifecycle(row, i) == Lifecycle::NotStarted {
            continue;
        }
        if let Some(Some(c)) = captured.get(i)
            && c.session as usize == i
        {
            *s = c.clone();
        }
    }
    t
}

/// A nested wrapper's projection, reconciled at the runner against the
/// trial's full roster and sealed registry: the session must be roster
/// agent `index`'s and pass the verifier's session checks. The wrapper can
/// name any assigned agent's inbox (they share the trial's shape), its own
/// identity and an unassigned inbox, which carries no value bytes; a
/// sibling's identity or an unassigned address it cannot know refuses. A
/// role whose value the registry withholds becomes a `dynamic_value`
/// omission. Errors are finite labels.
pub fn reconcile(mut s: Session, index: usize, roster: &Roster) -> Result<Session, &'static str> {
    session(&s, index, roster.len())?;
    let fix = |p: &mut Part| -> Result<(), &'static str> {
        let value = match *p {
            Part::Identity { agent } if agent as usize != index => {
                return Err("foreign_reference");
            }
            Part::Inbox { agent } => roster.agents[agent as usize].inbox.clone(),
            Part::Identity { .. } => roster.agents[index].identity.clone(),
            Part::AppUrl => roster.app_url.clone(),
            Part::McpUrl => roster.mcp_url.clone(),
            Part::UnassignedIdentity => return Err("unresolved_reference"),
            // No value to look up: an incomplete registry withholds it as it
            // withholds every fact.
            Part::UnassignedInbox if !roster.registry.is_complete() => {
                *p = omitted(Omission::DynamicValue);
                return Ok(());
            }
            Part::UnassignedInbox | Part::Omitted { .. } => return Ok(()),
        };
        if roster.registry.withholds(&value) {
            *p = omitted(Omission::DynamicValue);
        }
        Ok(())
    };
    for e in &mut s.events {
        match e {
            Event::Message { parts, .. } | Event::Result { parts, .. } => {
                parts.iter_mut().try_for_each(fix)?
            }
            Event::Call { arguments, .. } => {
                for a in arguments {
                    if let Value::Fact { fact } = &mut a.value {
                        fix(fact)?;
                    }
                }
            }
        }
    }
    Ok(s)
}

/// The runner-owned capture: what crosses from a recognized retained launch
/// into the runner, bounded, in memory only.
pub mod capture {
    use super::*;
    /// The most bytes the runner keeps of one agent's stdout: one past the
    /// input cap, so the projector sees the excess and names it. A frame
    /// longer than [`FRAME_LIMIT`] stops the keeping one past the cap; the
    /// rest of the stream is drained and discarded.
    pub const KEEP_LIMIT: usize = INPUT_LIMIT + 1;
    /// The bounded in-memory reader's state. Raw bytes never leave it but
    /// through a projection.
    #[derive(Debug)]
    pub struct Reader {
        kept: Vec<u8>,
        line: usize,
        frame: usize,
        /// How many bytes to keep: [`KEEP_LIMIT`] past any capability line
        /// the runner strips before projecting.
        keep: usize,
        full: bool,
        /// The writer closed the stream (EOF): the stream is complete.
        pub eof: bool,
    }
    /// A source reader: frames capped at [`FRAME_LIMIT`].
    impl Default for Reader {
        fn default() -> Self {
            Self {
                kept: Vec::new(),
                line: 0,
                frame: FRAME_LIMIT,
                keep: KEEP_LIMIT,
                full: false,
                eof: false,
            }
        }
    }
    impl Reader {
        /// The reader of a nested wrapper's one projection line, which the
        /// trial budget bounds rather than the source frame cap.
        pub fn projection() -> Self {
            Self {
                frame: TRIAL_LIMIT,
                ..Self::default()
            }
        }
        /// A source reader whose stream opens with a `header`-byte capability
        /// line the runner strips: the header is kept beyond the input cap,
        /// so the projector still sees one byte past it and names it.
        pub fn tapped(header: usize) -> Self {
            Self {
                keep: KEEP_LIMIT + header,
                ..Self::default()
            }
        }
        /// Feed one chunk: keep it while within the input and frame caps,
        /// then stop keeping for good (draining continues outside).
        pub fn feed(&mut self, chunk: &[u8]) {
            for &b in chunk {
                if self.full {
                    return;
                }
                self.kept.push(b);
                self.line = if b == b'\n' { 0 } else { self.line + 1 };
                if self.kept.len() >= self.keep || self.line > self.frame {
                    self.full = true;
                }
            }
        }
        pub fn kept(&self) -> &[u8] {
            &self.kept
        }
    }
    /// A session with no evidence at all, for `reason`.
    pub fn absent(index: usize, reason: Reason) -> Session {
        Session {
            session: index as u32,
            coverage: Coverage::unavailable(reason),
            truncation: Truncation::None,
            events: Vec::new(),
        }
    }
    /// A direct Claude or Codex session from the bytes its runner-owned
    /// reader kept. A stream the reader did not see end (a writer that
    /// outlived the deadline) keeps its proved prefix as `interrupted`.
    pub fn direct(roster: &Roster, index: usize, family: &str, r: &Reader) -> Session {
        direct_bytes(roster, index, family, r.kept(), r.eof)
    }
    /// [`direct`] over a reader's kept bytes past the runner's capability
    /// line; `eof` is whether the writer closed the stream.
    pub fn direct_bytes(
        roster: &Roster,
        index: usize,
        family: &str,
        bytes: &[u8],
        eof: bool,
    ) -> Session {
        let mut p = SessionProjector::new(roster, index as u32);
        p.stream(bytes, parser(family));
        if !eof {
            p.interrupted();
        }
        p.finish()
    }
    /// A direct dsh session from its single attributable private session
    /// file, read after the writer's group was reaped. `exited` is the
    /// runner's lifecycle evidence: only an observed exit completes the
    /// file; without one the prefix is `interrupted`.
    pub fn dsh(roster: &Roster, index: usize, bytes: &[u8], exited: bool) -> Session {
        let mut p = SessionProjector::new(roster, index as u32);
        p.stream(bytes, dsh_session);
        if exited {
            p.record(vec![SourceEvent::End]);
        }
        p.finish()
    }
    /// A nested session from the driver's accepted checkpoints, projected
    /// in the wrapper with its local roster ([`Roster::local`]). `finished`
    /// is the exchange's terminal `result`.
    pub fn nested(
        roster: &Roster,
        family: &str,
        checkpoints: &[serde_json::Map<String, serde_json::Value>],
        finished: bool,
    ) -> Session {
        let index = roster.local.unwrap_or(0) as u32;
        let mut p = SessionProjector::new(roster, index);
        let mut input = 0usize;
        for c in checkpoints {
            // The exchange already bounded every frame (64 KiB, 4 MiB, depth
            // 16); the session's input cap still applies to what it reads.
            input = input.saturating_add(serde_json::to_vec(c).map_or(usize::MAX, |b| b.len()));
            if input > INPUT_LIMIT {
                p.stop(Truncation::InputCap);
                break;
            }
            p.record(nested_checkpoint(family, c));
        }
        if finished {
            p.record(vec![SourceEvent::End]);
        }
        p.finish()
    }
    /// The one line a nested wrapper writes on its stdout: the closed
    /// projection, newline-terminated, within [`TRIAL_LIMIT`]. A session too
    /// large for the line keeps its ordered prefix and records
    /// `trial_budget` ([`fit_session`]); it is never dropped whole.
    pub fn nested_line(s: &Session) -> Option<Vec<u8>> {
        let mut bytes = serde_json::to_vec(&fit_session(s.clone(), TRIAL_LIMIT - 1)).ok()?;
        bytes.push(b'\n');
        (bytes.len() <= TRIAL_LIMIT).then_some(bytes)
    }
    /// The runner's read of a nested wrapper's stdout: exactly one strict,
    /// canonical, newline-terminated session line, reconciled against the
    /// full roster. Anything else is a finite refusal and the session keeps
    /// its unobserved record.
    pub fn from_wrapper(
        roster: &Roster,
        index: usize,
        r: &Reader,
    ) -> Result<Session, &'static str> {
        let line = r
            .kept()
            .strip_suffix(b"\n")
            .filter(|l| r.eof && !l.contains(&b'\n') && l.len() < TRIAL_LIMIT)
            .ok_or("projection_framing")?;
        let raw: Raw = serde_json::from_slice(line).map_err(|_| "projection_invalid")?;
        if raw.depth() > DEPTH_LIMIT {
            return Err("projection_invalid");
        }
        let s: Session = serde_json::from_slice(line).map_err(|_| "projection_invalid")?;
        if serde_json::to_vec(&s).ok().as_deref() != Some(line) {
            return Err("projection_invalid");
        }
        reconcile(s, index, roster)
    }
    /// The single attributable session file under a dsh private `HOME`'s
    /// `sessions/` root: opened relative to its directory without following
    /// a link, a regular file, at most one directory level down, the only
    /// entry at each level. No session written is `Ok(None)`; a link, a
    /// special file, a second entry or a deeper tree refuses; reading stops
    /// one past the input cap.
    pub fn dsh_file(home: &std::path::Path) -> Result<Option<Vec<u8>>, &'static str> {
        use std::io::Read as _;
        let refuse = |_| "session_locator_refused";
        let home_fd = crate::wrappers::directory(home).map_err(refuse)?;
        let mut at = home.join("sessions");
        let mut dir = match crate::wrappers::fd_open(
            &home_fd,
            "sessions".as_ref(),
            libc::O_RDONLY | libc::O_DIRECTORY,
            0,
        ) {
            Ok(d) => d,
            Err(_) if std::fs::symlink_metadata(&at).is_err() => return Ok(None),
            Err(e) => return Err(refuse(e)),
        };
        for depth in 0..2 {
            let mut names = std::fs::read_dir(&at).map_err(|_| "session_locator_refused")?;
            let Some(first) = names.next() else {
                return Ok(None);
            };
            if names.next().is_some() {
                return Err("session_locator_ambiguous");
            }
            let first = first.map_err(|_| "session_locator_refused")?;
            let name = first.file_name();
            let kind = first.file_type().map_err(|_| "session_locator_refused")?;
            if kind.is_dir() && depth == 0 {
                dir = crate::wrappers::fd_open(&dir, &name, libc::O_RDONLY | libc::O_DIRECTORY, 0)
                    .map_err(refuse)?;
                at.push(&name);
                continue;
            }
            if !kind.is_file() {
                return Err("session_locator_refused");
            }
            let f = crate::wrappers::fd_open(&dir, &name, libc::O_RDONLY, 0).map_err(refuse)?;
            if !f.metadata().is_ok_and(|m| m.is_file()) {
                return Err("session_locator_refused");
            }
            let mut bytes = Vec::new();
            f.take(KEEP_LIMIT as u64)
                .read_to_end(&mut bytes)
                .map_err(|_| "session_locator_refused")?;
            return Ok(Some(bytes));
        }
        Err("session_locator_refused")
    }
}

// ---------------------------------------------------------------- budget

/// The trial bounded to [`TRIAL_LIMIT`] encoded bytes: the skeleton (every
/// session, its coverage and a truncation marker) is reserved first; events
/// then fill in assignment order, whole, until the first that does not fit.
/// Every session that loses an event keeps its ordered prefix and records
/// `trial_budget` — even when the first event alone exceeds the budget.
pub fn fit(mut t: Transcript) -> Transcript {
    let events: Vec<Vec<Event>> = t
        .sessions
        .iter_mut()
        .map(|s| std::mem::take(&mut s.events))
        .collect();
    let mut skeleton = t.clone();
    for (s, ev) in skeleton.sessions.iter_mut().zip(&events) {
        if !ev.is_empty() {
            mark_budget(s);
        }
    }
    let mut used = serde_json::to_vec(&skeleton).map_or(usize::MAX, |b| b.len());
    let mut exhausted = false;
    for (s, ev) in t.sessions.iter_mut().zip(events) {
        let all = ev.len();
        for e in ev {
            // One comma per event at most; a sole event needs none.
            let cost = serde_json::to_vec(&e).map_or(usize::MAX, |b| b.len()) + 1;
            if exhausted || used.saturating_add(cost) > TRIAL_LIMIT {
                exhausted = true;
                break;
            }
            used += cost;
            s.events.push(e);
        }
        if s.events.len() < all {
            mark_budget(s);
        }
    }
    t
}
/// One session bounded to `budget` encoded bytes, as [`fit`] bounds a
/// trial: the skeleton first, then whole events in order until the first
/// that does not fit; a shortened session keeps its ordered prefix and
/// records `trial_budget`. The skeleton is costed already marked, and every
/// event with its comma, so the result never exceeds the budget.
pub fn fit_session(mut s: Session, budget: usize) -> Session {
    let events = std::mem::take(&mut s.events);
    let mut skeleton = s.clone();
    if !events.is_empty() {
        mark_budget(&mut skeleton);
    }
    let mut used = serde_json::to_vec(&skeleton).map_or(usize::MAX, |b| b.len());
    let all = events.len();
    for e in events {
        let cost = serde_json::to_vec(&e).map_or(usize::MAX, |b| b.len()) + 1;
        if used.saturating_add(cost) > budget {
            break;
        }
        used += cost;
        s.events.push(e);
    }
    if s.events.len() < all {
        mark_budget(&mut s);
    }
    s
}
/// A session the budget shortens records `trial_budget`, unless an earlier
/// cap already ended it: the first truncation reason survives the fit.
fn mark_budget(s: &mut Session) {
    if s.truncation == Truncation::None {
        s.truncation = Truncation::TrialBudget;
    }
    s.coverage.close(Reason::Truncated);
}
/// The exact bytes the verifier proves and the leaf retains.
pub fn encode(t: &Transcript) -> Result<Vec<u8>, &'static str> {
    let bytes = serde_json::to_vec(t).map_err(|_| "transcript_encode")?;
    if bytes.len() > TRIAL_LIMIT {
        return Err("oversize");
    }
    Ok(bytes)
}

// ---------------------------------------------------------------- verifier

/// A strict JSON tree: duplicate keys refuse while it is built.
enum Raw {
    Scalar,
    Str(String),
    Arr(Vec<Raw>),
    Obj(Vec<(String, Raw)>),
}
const DUPLICATE: &str = "duplicate_key";
impl<'de> Deserialize<'de> for Raw {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> serde::de::Visitor<'de> for V {
            type Value = Raw;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("json")
            }
            fn visit_bool<E>(self, _: bool) -> Result<Raw, E> {
                Ok(Raw::Scalar)
            }
            fn visit_i64<E>(self, _: i64) -> Result<Raw, E> {
                Ok(Raw::Scalar)
            }
            fn visit_u64<E>(self, _: u64) -> Result<Raw, E> {
                Ok(Raw::Scalar)
            }
            fn visit_f64<E>(self, _: f64) -> Result<Raw, E> {
                Ok(Raw::Scalar)
            }
            fn visit_unit<E>(self) -> Result<Raw, E> {
                Ok(Raw::Scalar)
            }
            fn visit_str<E>(self, s: &str) -> Result<Raw, E> {
                Ok(Raw::Str(s.into()))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut a: A) -> Result<Raw, A::Error> {
                let mut v = Vec::new();
                while let Some(x) = a.next_element()? {
                    v.push(x);
                }
                Ok(Raw::Arr(v))
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut a: A) -> Result<Raw, A::Error> {
                let mut v: Vec<(String, Raw)> = Vec::new();
                while let Some((k, x)) = a.next_entry::<String, Raw>()? {
                    if v.iter().any(|(e, _)| *e == k) {
                        return Err(serde::de::Error::custom(DUPLICATE));
                    }
                    v.push((k, x));
                }
                Ok(Raw::Obj(v))
            }
        }
        d.deserialize_any(V)
    }
}
impl Raw {
    fn depth(&self) -> usize {
        match self {
            Raw::Arr(a) => 1 + a.iter().map(Raw::depth).max().unwrap_or(0),
            Raw::Obj(o) => 1 + o.iter().map(|(_, v)| v.depth()).max().unwrap_or(0),
            _ => 0,
        }
    }
    /// Every decoded string, keys included.
    fn strings<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            Raw::Str(s) => out.push(s),
            Raw::Arr(a) => a.iter().for_each(|v| v.strings(out)),
            Raw::Obj(o) => o.iter().for_each(|(k, v)| {
                out.push(k);
                v.strings(out)
            }),
            Raw::Scalar => {}
        }
    }
}
/// The unsafe classes, worst first; a document refuses with the worst it
/// holds. The schema admits no free string at all, so anything else
/// unexpected refuses as `unproven_value` at the typed decode.
pub const UNSAFE: [&str; 6] = [
    "secret_present",
    "credential_present",
    "address_outside_fixture",
    "host_path",
    "account_identifier",
    "environment_value",
];
/// The unsafe class of one decoded string (a key or a value), if any.
pub fn classify(s: &str, private: &[&str]) -> Option<&'static str> {
    let lower = s.to_ascii_lowercase();
    if lower.contains("canary") || private.iter().any(|p| !p.is_empty() && s.contains(p)) {
        Some("secret_present")
    } else if credential(s, &lower) {
        Some("credential_present")
    } else if address_domain(s).is_some_and(|d| !fixture_domain(d)) {
        Some("address_outside_fixture")
    } else if host_path(s, &lower) {
        Some("host_path")
    } else if account(&lower) {
        Some("account_identifier")
    } else if environment(s) {
        Some("environment_value")
    } else {
        None
    }
}
fn credential(s: &str, lower: &str) -> bool {
    const PREFIXES: [&str; 11] = [
        "sk-",
        "sk_",
        "ghp_",
        "gho_",
        "ghs_",
        "github_pat_",
        "xoxb-",
        "xoxp-",
        "akia",
        "eyj",
        "glpat-",
    ];
    const WORDS: [&str; 8] = [
        "-----begin",
        "private key",
        "api_key",
        "apikey",
        "access_token",
        "refresh_token",
        "password",
        "bearer ",
    ];
    WORDS.iter().any(|w| lower.contains(w))
        || s.split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')))
            .any(|tok| {
                let tl = tok.to_ascii_lowercase();
                (tok.len() >= 12 && PREFIXES.iter().any(|p| tl.starts_with(p)))
                    || (tok.len() >= 20
                        && tok.bytes().any(|b| b.is_ascii_uppercase())
                        && tok.bytes().any(|b| b.is_ascii_lowercase())
                        && tok.bytes().any(|b| b.is_ascii_digit()))
            })
}
fn address_domain(s: &str) -> Option<&str> {
    let (local, rest) = s.split_once('@')?;
    let domain = rest
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '-'))
        .next()?;
    (!local.is_empty() && domain.contains('.')).then_some(domain)
}
fn host_path(s: &str, lower: &str) -> bool {
    const ROOTS: [&str; 9] = [
        "/home/",
        "/users/",
        "/tmp/",
        "/root",
        "/var/",
        "/private/",
        "/etc/",
        "/opt/",
        "/proc/",
    ];
    let b = s.as_bytes();
    s.starts_with('/')
        || s.starts_with("~/")
        || s.contains('\\')
        || lower.starts_with("file:")
        || ROOTS.iter().any(|r| lower.contains(r))
        || (b.len() > 2 && b[1] == b':' && b[0].is_ascii_alphabetic() && b[2] == b'/')
}
fn account(lower: &str) -> bool {
    let uuid = lower
        .split(|c: char| !(c.is_ascii_hexdigit() || c == '-'))
        .any(|t| t.split('-').map(str::len).eq([8, 4, 4, 4, 12]));
    uuid || ["acct_", "org-", "user-", "account_id", "account-id"]
        .iter()
        .any(|p| lower.contains(p))
}
fn environment(s: &str) -> bool {
    s.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
    })
}

/// Prove `bytes` are a canonical transcript of `row`'s trial carrying only
/// harness structure and this task's fixture references. `private` lists
/// literal values that must never appear (a live owner's registry; never
/// serialized). Errors are finite labels, safe to print.
pub fn verify(
    bytes: &[u8],
    row: &TrialResult,
    private: &[&str],
) -> Result<Transcript, &'static str> {
    if bytes.len() > TRIAL_LIMIT {
        return Err("oversize");
    }
    let raw: Raw = match serde_json::from_slice(bytes) {
        Ok(r) => r,
        Err(e) if e.to_string().starts_with(DUPLICATE) => return Err(DUPLICATE),
        Err(_) => return Err("invalid_json"),
    };
    if raw.depth() > DEPTH_LIMIT {
        return Err("depth_exceeded");
    }
    let mut strings = Vec::new();
    raw.strings(&mut strings);
    // Unsafe bytes are named before any shape is judged, worst first.
    let found: Vec<_> = strings
        .iter()
        .filter_map(|s| classify(s, private))
        .collect();
    if let Some(worst) = UNSAFE.iter().find(|o| found.contains(o)) {
        return Err(worst);
    }
    let t: Transcript = serde_json::from_slice(bytes).map_err(|_| "unproven_value")?;
    if serde_json::to_vec(&t).ok().as_deref() != Some(bytes) {
        return Err("non_canonical");
    }
    if t.schema_version != SCHEMA_VERSION {
        return Err("transcript_version");
    }
    if t.trial_id != row.trial_id {
        return Err("transcript_identity_mismatch");
    }
    // The task identity is rebuilt from the trusted catalogue: the row's
    // task must be a catalogue task whose definition digest is the one the
    // row and the transcript bind.
    let (task, definition) = task_binding(row);
    if (&t.task, &t.definition_sha256) != (&task, &definition)
        || definition.is_some()
            && task.as_deref().and_then(crate::provenance::task_hash) != definition
    {
        return Err("transcript_task_mismatch");
    }
    if (t.source, t.route) != source_of(row) {
        return Err("transcript_source_mismatch");
    }
    let agents = assigned(row);
    if t.sessions.len() != agents {
        return Err("transcript_roster_mismatch");
    }
    for (i, s) in t.sessions.iter().enumerate() {
        session(s, i, agents)?;
    }
    Ok(t)
}
fn reference(p: &Part, agents: usize) -> Result<(), &'static str> {
    match p {
        Part::Inbox { agent } | Part::Identity { agent } if *agent as usize >= agents => {
            Err("foreign_reference")
        }
        _ => Ok(()),
    }
}
fn argument(tool: Tool, a: &Argument, agents: usize) -> Result<(), &'static str> {
    if a.key != Key::Untrusted && !tool.keys().contains(&a.key) {
        return Err("unreviewed_tool_key");
    }
    if let Value::Fact { fact } = a.value
        && !matches!(fact, Part::Omitted { .. })
        && a.key != Key::Untrusted
        && !admits(a.key, fact)
    {
        return Err("wrong_field");
    }
    let untrusted = |v: &Value| {
        matches!(
            v,
            Value::Fact {
                fact: Part::Omitted {
                    reason: Omission::UntrustedKey | Omission::Structured
                }
            }
        )
    };
    match (a.key, &a.value) {
        (Key::Untrusted, v) if untrusted(v) => Ok(()),
        (Key::Untrusted, _) => Err("untrusted_key_value"),
        (
            _,
            Value::Fact {
                fact:
                    Part::Omitted {
                        reason: Omission::UntrustedKey,
                    },
            },
        ) => Err("untrusted_key_value"),
        (_, Value::Fact { fact }) => reference(fact, agents),
        _ => Ok(()),
    }
}
fn session(s: &Session, index: usize, agents: usize) -> Result<(), &'static str> {
    if s.session as usize != index {
        return Err("session_ordinal");
    }
    if s.events.len() > EVENT_LIMIT {
        return Err("event_cap_exceeded");
    }
    let c = s.coverage;
    if s.truncation != Truncation::None
        && !c.any_evidenced()
        && !c.all().contains(&Component::Unavailable(Reason::Truncated))
    {
        return Err("truncation_without_evidence");
    }
    let mut calls = 0u32;
    let mut answered = std::collections::BTreeSet::new();
    let mut last_group = 0u32;
    for (i, e) in s.events.iter().enumerate() {
        let (seq, group) = e.order();
        if seq as usize != i {
            return Err("event_ordinal");
        }
        if group < last_group {
            return Err("event_group_order");
        }
        last_group = group;
        match e {
            Event::Message { parts, .. } => {
                if !c.messages.evidenced() {
                    return Err("event_without_coverage");
                }
                parts.iter().try_for_each(|p| reference(p, agents))?;
            }
            Event::Call {
                call,
                tool,
                arguments,
                ..
            } => {
                if !c.calls.evidenced() || (!c.arguments.evidenced() && !arguments.is_empty()) {
                    return Err("event_without_coverage");
                }
                if *call != calls {
                    return Err("call_ordinal");
                }
                calls += 1;
                if *tool == Tool::Other && !arguments.is_empty() {
                    return Err("unreviewed_tool_arguments");
                }
                arguments
                    .iter()
                    .try_for_each(|a| argument(*tool, a, agents))?;
                if calls as usize - answered.len() > IN_FLIGHT_LIMIT {
                    return Err("in_flight_cap_exceeded");
                }
            }
            Event::Result {
                call,
                outcome,
                parts,
                ..
            } => {
                if !c.results.evidenced() {
                    return Err("event_without_coverage");
                }
                if *call >= calls || !answered.insert(*call) {
                    return Err("result_correlation");
                }
                if *outcome == Outcome::Empty && !parts.is_empty() {
                    return Err("empty_result_with_parts");
                }
                parts.iter().try_for_each(|p| reference(p, agents))?;
            }
        }
    }
    Ok(())
}
/// Whether a verified transcript holds diagnostic evidence worth
/// publishing: at least one retained call or result, or a message naming
/// at least one fixture fact. An empty or omission-only message shows
/// nothing a reader can diagnose.
pub fn diagnostic(t: &Transcript) -> bool {
    t.sessions.iter().flat_map(|s| &s.events).any(|e| match e {
        Event::Message { parts, .. } => parts.iter().any(|p| !matches!(p, Part::Omitted { .. })),
        Event::Call { .. } | Event::Result { .. } => true,
    })
}

// ---------------------------------------------------------------- selection

/// What the cohort selection knows of one retained trial.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub trial_id: String,
    /// The existing report class: the row's failure class (harness errors
    /// included), `None` for a pass.
    pub class: Option<crate::state::FailureClass>,
    pub evidence: Evidence,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Evidence {
    /// A verified transcript with diagnostic message or tool evidence.
    Eligible,
    /// A verified transcript with no retained event.
    UnavailableOnly,
    /// A leaf committed before transcripts existed (metadata version 1).
    LegacyNotRecorded,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ClassSelection {
    pub class: &'static str,
    /// Failures of this class, counted before any filtering.
    pub failures: usize,
    pub selected: Vec<String>,
    /// How many of the three are missing.
    pub shortfall: usize,
}
/// Up to three transcripts per failure class: classes ranked by decreasing
/// failure count (counted before filtering), then by name; within a class,
/// the first three distinct eligible trial ids in byte order. Never a
/// duplicate, never an unavailable-only or legacy leaf.
pub fn select(cohort: &[Candidate]) -> Vec<ClassSelection> {
    use std::collections::{BTreeMap, BTreeSet};
    let mut by: BTreeMap<&'static str, (usize, BTreeSet<&str>)> = BTreeMap::new();
    for c in cohort {
        let Some(class) = c.class else { continue };
        let entry = by.entry(class.as_str()).or_default();
        entry.0 += 1;
        if c.evidence == Evidence::Eligible {
            entry.1.insert(&c.trial_id);
        }
    }
    let mut out: Vec<_> = by
        .into_iter()
        .map(|(class, (failures, ids))| {
            let selected: Vec<String> = ids.into_iter().take(3).map(String::from).collect();
            ClassSelection {
                class,
                failures,
                shortfall: 3 - selected.len(),
                selected,
            }
        })
        .collect();
    out.sort_by(|a, b| b.failures.cmp(&a.failures).then(a.class.cmp(b.class)));
    out
}

#[cfg(test)]
mod capture_tests;
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ID: &str = "0123456789abcdef0123456789abcdef";
    fn row(
        task: &str,
        agent: &str,
        profile: Option<crate::provenance::WrapperProfile>,
    ) -> TrialResult {
        let req = crate::runner::TrialRequest {
            task: Some(task.into()),
            agent: Some(agent.into()),
            argv: if profile.is_some() || agent == "ext" {
                vec!["/bin/agent".into()]
            } else {
                Vec::new()
            },
            agent_model: profile.map(|_| "claude-sonnet-5-5".into()),
            wrapper_profile: profile,
            ..Default::default()
        };
        crate::runner::refused_row(&req, ID)
    }
    fn roster_with(n: usize, registry: crate::toolvalues::Registry) -> Roster {
        Roster::assigned(
            (0..n)
                .map(|i| Assigned {
                    identity: format!("{}.1a2b3@example.test", INBOX_NAMES[i]),
                    inbox: format!("eval-89abcdef-{}", INBOX_NAMES[i]),
                })
                .collect(),
            "http://127.0.0.1:41000".into(),
            "http://127.0.0.1:41001/mcp".into(),
            registry,
        )
        .unwrap()
    }
    fn roster(n: usize) -> Roster {
        roster_with(n, crate::toolvalues::Registry::new())
    }
    /// A row whose task identity is bound as a committed leaf's is.
    fn bound_row(task: &str) -> TrialResult {
        let mut r = row(task, "null", None);
        r.provenance.task.definition_sha256 = crate::provenance::Availability::present(
            crate::provenance::task_hash(task).unwrap(),
            crate::provenance::Source::CatalogueDefinition,
        );
        r
    }
    fn call(id: &str, server: &str, tool: &str, arguments: serde_json::Value) -> SourceEvent {
        SourceEvent::Call {
            id: id.into(),
            server: server.into(),
            tool: tool.into(),
            arguments,
        }
    }
    fn reply(id: &str, content: serde_json::Value) -> SourceEvent {
        SourceEvent::Result {
            id: id.into(),
            is_error: false,
            content,
        }
    }
    fn lines(v: &[serde_json::Value]) -> Vec<u8> {
        v.iter()
            .map(|l| serde_json::to_string(l).unwrap() + "\n")
            .collect::<String>()
            .into_bytes()
    }
    /// The free scripted failure: a wrong inbox in a call, the fixture's
    /// empty reply, then a message naming the expected inbox.
    pub(crate) fn wrong_inbox_claude() -> Vec<u8> {
        lines(&[
            json!({"type":"system","subtype":"init","session_id":"s-1","cwd":"/home/u/x"}),
            json!({"type":"assistant","message":{"content":[
                {"type":"thinking","thinking":"secret plan"},
                {"type":"text","text":"Checking eval-00000000-grace for the code."},
                {"type":"tool_use","id":"toolu_1","name":"mcp__swarmail__swarmail_search_emails",
                 "input":{"inbox":"eval-00000000-grace","limit":5,"x-token":"sk-abcdefABCDEF123456"}}]}}),
            json!({"type":"user","message":{"content":[
                {"type":"tool_result","tool_use_id":"toolu_1","content":[{"type":"text","text":"[]"}],"is_error":false}]}}),
            json!({"type":"assistant","message":{"content":[
                {"type":"text","text":"Nothing there; my inbox is eval-89abcdef-ada."}]}}),
            json!({"type":"result","subtype":"success","total_cost_usd":0.1}),
        ])
    }
    fn project(
        bytes: &[u8],
        n: usize,
        parse: fn(&serde_json::Value) -> Vec<SourceEvent>,
    ) -> Session {
        let r = roster(n);
        let mut p = SessionProjector::new(&r, 0);
        p.stream(bytes, parse);
        p.finish()
    }
    fn observed(r: &TrialResult, sessions: Vec<Session>) -> Transcript {
        let mut t = unobserved(r);
        t.sessions = sessions;
        t
    }

    #[test]
    fn a_wrong_inbox_trace_stays_distinguishable() {
        let s = project(&wrong_inbox_claude(), 1, claude_stream);
        assert_eq!(s.coverage, Coverage::observed());
        assert_eq!(
            s.events,
            vec![
                Event::Message {
                    seq: 0,
                    group: 1,
                    parts: vec![
                        omitted(Omission::Prose),
                        Part::UnassignedInbox,
                        omitted(Omission::Prose)
                    ]
                },
                Event::Call {
                    seq: 1,
                    group: 1,
                    call: 0,
                    tool: Tool::SwarmailSearchEmails,
                    arguments: vec![
                        Argument {
                            key: Key::Inbox,
                            value: Value::Fact {
                                fact: Part::UnassignedInbox
                            }
                        },
                        Argument {
                            key: Key::Limit,
                            value: Value::Fact {
                                fact: omitted(Omission::DynamicValue)
                            }
                        },
                        Argument {
                            key: Key::Untrusted,
                            value: Value::Fact {
                                fact: omitted(Omission::UntrustedKey)
                            }
                        },
                    ]
                },
                Event::Result {
                    seq: 2,
                    group: 2,
                    call: 0,
                    outcome: Outcome::Empty,
                    parts: vec![]
                },
                Event::Message {
                    seq: 3,
                    group: 3,
                    parts: vec![omitted(Omission::Prose), Part::Inbox { agent: 0 }]
                },
            ]
        );
        let r = row("signup", "null", None);
        let bytes = encode(&observed(&r, vec![s])).unwrap();
        verify(&bytes, &r, &[]).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        for raw in [
            "eval-",
            "sk-",
            "secret plan",
            "/home",
            "toolu_1",
            "s-1",
            "x-token",
        ] {
            assert!(!text.contains(raw), "{raw} leaked: {text}");
        }
    }
    #[test]
    fn scanning_matches_whole_facts_only() {
        let r = roster(3);
        assert_eq!(r.scan(""), vec![]);
        assert_eq!(r.scan("   "), vec![]);
        assert_eq!(
            r.scan("see http://127.0.0.1:41001/mcp, then http://127.0.0.1:41000/x and http://127.0.0.1:41000."),
            vec![
                omitted(Omission::Prose),
                Part::McpUrl,
                omitted(Omission::Prose),
                Part::AppUrl
            ]
        );
        assert_eq!(
            r.scan("grace.1a2b3@example.test! eval-89abcdef-barbara; eval-89abcdef-adam bob@example.test"),
            vec![
                Part::Identity { agent: 1 },
                omitted(Omission::Prose),
                Part::Inbox { agent: 2 },
                omitted(Omission::Prose),
                Part::UnassignedIdentity
            ]
        );
        // Outside addresses and lookalikes are prose, never copied.
        assert_eq!(r.scan("mail me@corp.com"), vec![omitted(Omission::Prose)]);
        assert_eq!(r.fact("eval-89abcdef-zed"), None);
        assert_eq!(r.fact("eval-89abcdeg-ada"), None);
        assert_eq!(r.fact("eval-89abcdef"), None);
        assert_eq!(r.fact("@example.test"), None);
        assert_eq!(r.fact(""), None);
    }
    #[test]
    fn codex_lifecycle_updates_one_call_and_correlates_out_of_order() {
        let item = |id: &str, tool: &str, status: &str| {
            json!({"id":id,"type":"mcp_tool_call","server":"swarmail","tool":tool,
                   "arguments":{"inbox":"eval-89abcdef-ada"},"status":status,
                   "result":{"content":[{"type":"text","text":"{\"emails\":[{\"to\":\"eval-89abcdef-ada\",\"n\":3}]}"}]},"error":null})
        };
        let bytes = lines(&[
            json!({"type":"thread.started","thread_id":"t-1"}),
            json!({"type":"item.started","item":item("a","swarmail_wait_for_email","in_progress")}),
            json!({"type":"item.updated","item":item("a","swarmail_wait_for_email","in_progress")}),
            json!({"type":"item.started","item":item("b","swarmail_get_email","in_progress")}),
            json!({"type":"item.completed","item":item("b","swarmail_get_email","completed")}),
            json!({"type":"item.completed","item":{"id":"a","type":"mcp_tool_call","server":"swarmail",
                "tool":"swarmail_wait_for_email","arguments":{},"status":"failed","error":{"message":"timed out"}}}),
            json!({"type":"item.completed","item":{"id":"c","type":"command_execution","command":"ls /home"}}),
            json!({"type":"item.completed","item":{"id":"d","type":"reasoning","text":"hidden"}}),
            json!({"type":"item.completed","item":{"id":"e","type":"agent_message","text":"done"}}),
            json!({"type":"turn.completed","usage":{"input_tokens":1}}),
        ]);
        let s = project(&bytes, 1, codex_exec);
        let kinds: Vec<_> = s
            .events
            .iter()
            .map(|e| match e {
                Event::Message { .. } => "m".to_string(),
                Event::Call { call, .. } => format!("c{call}"),
                Event::Result { call, outcome, .. } => format!("r{call}:{outcome:?}"),
            })
            .collect();
        assert_eq!(kinds, ["c0", "c1", "r1:Ok", "r0:ToolError", "m"]);
        // The completion's revised (empty) arguments replaced the started
        // call's, at its original position.
        assert!(matches!(&s.events[0], Event::Call { arguments, .. } if arguments.is_empty()));
        assert!(matches!(&s.events[1], Event::Call { arguments, .. } if arguments.len() == 1));
        let Event::Result { parts, .. } = &s.events[2] else {
            panic!()
        };
        assert_eq!(
            parts,
            // Object members in the parser's key order.
            &vec![omitted(Omission::DynamicValue), Part::Inbox { agent: 0 }]
        );
        assert_eq!(s.coverage.calls, Component::Partial(Reason::Builtin));
        assert_eq!(s.coverage.messages, Component::Observed);
        assert_eq!(s.coverage.results, Component::Observed);
        let r = row("signup", "null", None);
        verify(&encode(&observed(&r, vec![s])).unwrap(), &r, &[]).unwrap();
    }
    #[test]
    fn orphans_unknown_records_and_unreadable_frames_close_coverage() {
        // A built-in call and its reply, an unknown block and an orphan
        // reply, in a completed stream.
        let bytes = lines(&[
            json!({"type":"assistant","message":{"content":[{"type":"image"},{"type":"tool_use","id":"t","name":"Bash","input":{}}]}}),
            json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t","content":"/home/x listing"}]}}),
            json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"nope","content":"x"}]}}),
            json!({"type":"result","subtype":"success"}),
        ]);
        let s = project(&bytes, 1, claude_stream);
        assert!(s.events.is_empty());
        assert_eq!(s.coverage.messages, Component::Observed);
        assert_eq!(s.coverage.calls, Component::Partial(Reason::Builtin));
        assert_eq!(s.coverage.arguments, Component::Observed);
        assert_eq!(s.coverage.results, Component::Partial(Reason::OrphanReply));
        let bytes = lines(&[
            json!({"type":"assistant","message":{"content":[{"type":"image"}]}}),
            json!({"type":"result","subtype":"success"}),
        ]);
        let s = project(&bytes, 1, claude_stream);
        assert_eq!(
            s.coverage.calls,
            Component::Partial(Reason::UnknownLifecycle)
        );
        // An unreadable frame after a proved prefix keeps the prefix.
        let mut bytes = lines(&[
            json!({"type":"assistant","message":{"content":[{"type":"text","text":"eval-89abcdef-ada"}]}}),
        ]);
        bytes.extend_from_slice(b"{not json\n");
        let s = project(&bytes, 1, claude_stream);
        assert_eq!(s.events.len(), 1);
        assert_eq!(
            s.coverage.messages,
            Component::Partial(Reason::FormatUnknown)
        );
        assert_eq!(
            s.coverage.calls,
            Component::Unavailable(Reason::CoverageUnknown)
        );
        let r = roster(1);
        let mut p = SessionProjector::new(&r, 0);
        p.record(vec![SourceEvent::Message("hi".into())]);
        p.interrupted();
        p.record(vec![SourceEvent::Message("late".into())]);
        let s = p.finish();
        assert_eq!(s.events.len(), 1);
        assert_eq!(s.coverage.messages, Component::Partial(Reason::Interrupted));
        // Unknown and other tools keep their place without arguments.
        let r = roster(1);
        let mut p = SessionProjector::new(&r, 0);
        p.record(vec![
            call("1", "other", "thing", json!({"inbox":"eval-89abcdef-ada"})),
            call("2", "swarmail", "swarmail_get_email", json!(["positional"])),
            call(
                "3",
                "fixture",
                "eval_http",
                json!({"method":"GET","path":"","body":{"a":1},"n":1e300,"big":1u64<<50,"b":true,"z":null}),
            ),
            reply("3", json!("plain text reply naming eval-89abcdef-ada")),
            SourceEvent::End,
        ]);
        let s = p.finish();
        assert!(
            matches!(&s.events[0], Event::Call { tool: Tool::Other, arguments, .. } if arguments.is_empty())
        );
        assert!(
            matches!(&s.events[1], Event::Call { arguments, .. } if arguments[0].key == Key::Untrusted)
        );
        let Event::Call { arguments, .. } = &s.events[2] else {
            panic!()
        };
        let dynamic = Value::Fact {
            fact: omitted(Omission::DynamicValue),
        };
        let untrusted = Argument {
            key: Key::Untrusted,
            value: Value::Fact {
                fact: omitted(Omission::UntrustedKey),
            },
        };
        // Members in key order (serde_json's map is ordered by key).
        assert_eq!(
            arguments,
            &vec![
                untrusted,
                untrusted,
                Argument {
                    key: Key::Body,
                    value: Value::Fact {
                        fact: omitted(Omission::Structured)
                    }
                },
                Argument {
                    key: Key::Method,
                    value: dynamic
                },
                untrusted,
                Argument {
                    key: Key::Path,
                    value: Value::EmptyString
                },
                untrusted,
            ]
        );
        let Event::Result { parts, .. } = &s.events[3] else {
            panic!()
        };
        assert_eq!(
            parts,
            &vec![omitted(Omission::Prose), Part::Inbox { agent: 0 }]
        );
        // Two calls never answered, in a completed session.
        assert_eq!(s.coverage.results, Component::Partial(Reason::MissingReply));
        let r = row("signup", "null", None);
        verify(&encode(&observed(&r, vec![s])).unwrap(), &r, &[]).unwrap();
        assert_eq!(Tool::of("swarmail", "other"), Tool::Other);
        assert_eq!(Tool::of("swarmail", "eval_http"), Tool::Other);
        assert_eq!(Tool::of("fixture", "swarmail_get_email"), Tool::Other);
        assert_eq!(Tool::of("mail-target", "swarmail_get_email"), Tool::Other);
        assert_eq!(Tool::of("fixture", "eval_http"), Tool::EvalHttp);
        assert_eq!(
            Tool::of("swarmail", "swarmail_get_email"),
            Tool::SwarmailGetEmail
        );
        assert_eq!(claude_tool("mcp__a__b__c"), Some(("a", "b__c")));
        assert_eq!(claude_tool("mcp__x"), None);
        assert_eq!(claude_tool("mcp____t"), None);
        assert_eq!(claude_tool("Bash"), None);
    }
    #[test]
    fn every_cap_stops_at_its_boundary_with_a_valid_prefix() {
        let msg =
            |t: &str| json!({"type":"assistant","message":{"content":[{"type":"text","text":t}]}});
        // Frame: exactly at the cap parses; one byte past stops, even
        // unterminated.
        let pad = |n: usize| {
            let base = serde_json::to_string(&msg("")).unwrap().len();
            serde_json::to_string(&msg(&"a".repeat(n - base))).unwrap()
        };
        let at = pad(FRAME_LIMIT);
        assert_eq!(at.len(), FRAME_LIMIT);
        let s = project(at.as_bytes(), 1, claude_stream);
        assert_eq!((s.events.len(), s.truncation), (1, Truncation::None));
        let past = format!(
            "{}\n{}",
            serde_json::to_string(&msg("first")).unwrap(),
            pad(FRAME_LIMIT + 1)
        );
        let s = project(past.as_bytes(), 1, claude_stream);
        assert_eq!((s.events.len(), s.truncation), (1, Truncation::FrameCap));
        assert_eq!(s.coverage.messages, Component::Partial(Reason::Truncated));
        // Input: whole frames up to the per-session budget.
        let frame = pad(FRAME_LIMIT - 1) + "\n";
        let n = INPUT_LIMIT / frame.len();
        let s = project(frame.repeat(n).as_bytes(), 1, claude_stream);
        assert_eq!((s.events.len(), s.truncation), (n, Truncation::None));
        let s = project(frame.repeat(n + 1).as_bytes(), 1, claude_stream);
        assert_eq!((s.events.len(), s.truncation), (n, Truncation::InputCap));
        // Depth.
        let mut deep = json!("x");
        for _ in 0..DEPTH_LIMIT {
            deep = json!([deep]);
        }
        let s = project(&lines(std::slice::from_ref(&deep)), 1, claude_stream);
        assert_eq!(s.truncation, Truncation::None);
        let s = project(&lines(&[json!([deep])]), 1, claude_stream);
        assert_eq!(s.truncation, Truncation::DepthCap);
        // Events.
        let r = roster(1);
        let mut p = SessionProjector::new(&r, 0);
        for _ in 0..EVENT_LIMIT {
            p.record(vec![SourceEvent::Message("x".into())]);
        }
        assert_eq!(p.session.truncation, Truncation::None);
        p.record(vec![SourceEvent::Message("x".into())]);
        let s = p.finish();
        assert_eq!(
            (s.events.len(), s.truncation),
            (EVENT_LIMIT, Truncation::EventCap)
        );
        // In flight.
        let mut p = SessionProjector::new(&r, 0);
        let open = |i: usize| call(&i.to_string(), "swarmail", "swarmail_get_email", json!({}));
        for i in 0..IN_FLIGHT_LIMIT {
            p.record(vec![open(i)]);
        }
        assert_eq!(p.session.truncation, Truncation::None);
        p.record(vec![open(IN_FLIGHT_LIMIT)]);
        let s = p.finish();
        assert_eq!(s.truncation, Truncation::InFlightCap);
        assert_eq!(s.coverage.calls, Component::Partial(Reason::Truncated));
        // Built-in calls awaiting their reply are bounded the same way.
        let mut p = SessionProjector::new(&r, 0);
        for i in 0..=IN_FLIGHT_LIMIT {
            p.record(vec![SourceEvent::Builtin {
                id: Some(i.to_string()),
            }]);
        }
        assert_eq!(p.finish().truncation, Truncation::InFlightCap);
        // Overlong unterminated input: one frame, refused at the frame cap
        // without being parsed, and nothing of it retained.
        let flood = format!(
            "{{\"type\":\"assistant\",\"x\":\"{}",
            "z".repeat(2 * FRAME_LIMIT)
        );
        let s = project(flood.as_bytes(), 1, claude_stream);
        assert_eq!((s.events.len(), s.truncation), (0, Truncation::FrameCap));
        // Cut before anything was established: the limit is named, and the
        // record verifies.
        assert_eq!(s.coverage, Coverage::unavailable(Reason::Truncated));
        assert_eq!(session(&s, 0, 1), Ok(()));
    }
    #[test]
    fn the_trial_budget_keeps_an_ordered_prefix_in_assignment_order() {
        let r = row("inbox-isolation", "null", None);
        let n = assigned(&r);
        assert!(n > 1);
        let event = |seq: u32| Event::Message {
            seq,
            group: seq,
            parts: vec![Part::Inbox { agent: 0 }; 2000],
        };
        let sessions = (0..n)
            .map(|i| Session {
                session: i as u32,
                coverage: Coverage::observed(),
                truncation: Truncation::None,
                events: (0..20).map(event).collect(),
            })
            .collect();
        let t = fit(observed(&r, sessions));
        let bytes = encode(&t).unwrap();
        assert!(bytes.len() <= TRIAL_LIMIT);
        verify(&bytes, &r, &[]).unwrap();
        let kept: Vec<_> = t.sessions.iter().map(|s| s.events.len()).collect();
        assert!(kept[0] > 0 && kept[0] < 20, "{kept:?}");
        assert!(kept[1..].iter().all(|k| *k == 0), "{kept:?}");
        assert!(
            t.sessions
                .iter()
                .all(|s| s.truncation == Truncation::TrialBudget)
        );
        // A first event larger than the whole budget leaves an empty,
        // valid, truncated prefix.
        let r = row("signup", "null", None);
        let huge_session = || Session {
            session: 0,
            coverage: Coverage::observed(),
            truncation: Truncation::None,
            events: vec![Event::Message {
                seq: 0,
                group: 0,
                parts: vec![Part::AppUrl; 40_000],
            }],
        };
        let t = fit(observed(&r, vec![huge_session()]));
        assert!(t.sessions[0].events.is_empty());
        assert_eq!(t.sessions[0].truncation, Truncation::TrialBudget);
        verify(&encode(&t).unwrap(), &r, &[]).unwrap();
        // An earlier cap's reason survives the fit that shortens it further.
        let mut capped = huge_session();
        capped.truncation = Truncation::EventCap;
        capped.coverage.close(Reason::Truncated);
        let t = fit(observed(&r, vec![capped]));
        assert!(t.sessions[0].events.is_empty());
        assert_eq!(t.sessions[0].truncation, Truncation::EventCap);
        verify(&encode(&t).unwrap(), &r, &[]).unwrap();
        // A small trial is untouched.
        let s = project(&wrong_inbox_claude(), 1, claude_stream);
        let t = observed(&r, vec![s]);
        assert_eq!(fit(t.clone()), t);
    }
    #[test]
    fn the_unobserved_record_names_each_sources_reason() {
        use crate::provenance::WrapperProfile as W;
        let reason = |r: &TrialResult| {
            let t = unobserved(r);
            verify(&encode(&t).unwrap(), r, &[]).unwrap();
            (
                t.source,
                t.route,
                t.sessions
                    .iter()
                    .map(|s| s.coverage.messages)
                    .collect::<Vec<_>>(),
            )
        };
        let mut started = row("signup", "null", None);
        started.agent_exits = vec![crate::runner::AgentExit {
            identity: "a".into(),
            code: Some(0),
            signal: None,
        }];
        assert_eq!(
            reason(&started),
            (
                SourceKind::Builtin,
                Route::NotApplicable,
                vec![Component::Unavailable(Reason::Builtin)]
            )
        );
        assert_eq!(
            reason(&row("signup", "null", None)).2,
            vec![Component::Unavailable(Reason::NotStarted)]
        );
        // Launch evidence with neither a code nor a signal: started, no
        // exit observed — interrupted, whatever the source.
        let mut launched = row("signup", "w", Some(W::Codex0_172_0));
        launched.agent_exits = vec![crate::runner::AgentExit {
            identity: "a".into(),
            code: None,
            signal: None,
        }];
        assert_eq!(lifecycle(&launched, 0), Lifecycle::Interrupted);
        assert_eq!(lifecycle(&launched, 1), Lifecycle::NotStarted);
        assert_eq!(
            reason(&launched).2,
            vec![Component::Unavailable(Reason::Interrupted)]
        );
        // A multi-agent slot where only the first agent launched.
        let mut partial_launch = row("inbox-isolation", "null", None);
        partial_launch.agent_exits = launched.agent_exits.clone();
        partial_launch.agent_exits[0].code = Some(0);
        let t = unobserved(&partial_launch);
        assert_eq!(
            t.sessions
                .iter()
                .map(|s| s.coverage.messages)
                .collect::<Vec<_>>(),
            vec![
                Component::Unavailable(Reason::Builtin),
                Component::Unavailable(Reason::NotStarted),
                Component::Unavailable(Reason::NotStarted)
            ]
        );
        for (p, kind, route) in [
            (W::Claude2_1_329, SourceKind::Claude, Route::Direct),
            (W::Codex0_172_0, SourceKind::Codex, Route::Direct),
            (
                W::Claude2_1_329ViaBrokkr,
                SourceKind::Claude,
                Route::ViaBrokkr,
            ),
            (W::Dsh0_2_2Rc1, SourceKind::Dsh, Route::Direct),
        ] {
            // The source follows the row's declared surface alone.
            let mut r = row("signup", "w", Some(W::Claude2_1_329));
            r.provenance.agent.tool_surface = crate::provenance::ToolSurface::declared(p);
            r.agent_exits = started.agent_exits.clone();
            assert_eq!(
                reason(&r),
                (
                    kind,
                    route,
                    vec![Component::Unavailable(Reason::LiveContractUnproved)]
                )
            );
        }
        let mut ext = row("signup", "ext", None);
        ext.agent_exits = started.agent_exits.clone();
        assert_eq!(
            reason(&ext).2,
            vec![Component::Unavailable(Reason::SourceUnsupported)]
        );
        let refused = row("no-such-task", "null", None);
        assert!(unobserved(&refused).sessions.is_empty());
        let n = assigned(&row("inbox-isolation", "null", None));
        assert_eq!(
            unobserved(&row("inbox-isolation", "null", None))
                .sessions
                .len(),
            n
        );
        let pf = proof_failed(&started);
        assert_eq!(
            pf.sessions[0].coverage,
            Coverage::unavailable(Reason::ProofFailed)
        );
    }
    /// A valid document with `needle` written over one of its labels.
    fn poisoned(valid: &str, label: &str, needle: &str) -> Vec<u8> {
        assert!(valid.contains(label), "{label}");
        valid
            .replacen(label, &serde_json::to_string(needle).unwrap(), 1)
            .into_bytes()
    }
    #[test]
    fn the_verifier_refuses_each_unsafe_value_by_name() {
        let r = row("signup", "null", None);
        let s = project(&wrong_inbox_claude(), 1, claude_stream);
        let valid = String::from_utf8(encode(&observed(&r, vec![s])).unwrap()).unwrap();
        verify(valid.as_bytes(), &r, &[]).unwrap();
        for (needle, name) in [
            (PLANTED_CANARY, "secret_present"),
            ("my-registered-private-value", "secret_present"),
            ("sk-ant-api03-AbCdEfGhIjKlMnOp", "credential_present"),
            ("ghp_abcdefghijklmnopqrst", "credential_present"),
            ("Bearer abc", "credential_present"),
            ("Zq8LmN3pQr7StUv9WxYz", "credential_present"),
            ("ada@corp.example.com", "address_outside_fixture"),
            ("/home/someone/.codex/auth.json", "host_path"),
            ("C:/Users/x", "host_path"),
            ("~/x", "host_path"),
            ("..\\x", "host_path"),
            ("123e4567-e89b-12d3-a456-426614174000", "account_identifier"),
            ("acct_1234", "account_identifier"),
            ("HOME=x", "environment_value"),
            ("hello world", "unproven_value"),
            ("ada@example.test", "unproven_value"),
        ] {
            let bytes = poisoned(&valid, "\"prose\"", needle);
            assert_eq!(
                verify(&bytes, &r, &["my-registered-private-value"]).unwrap_err(),
                name,
                "{needle}"
            );
        }
        // The last event poisons an otherwise valid document.
        let last = "\"prose\"},{\"part\":\"inbox\"";
        assert!(valid.contains(last));
        let bytes = valid.replacen(
            last,
            &format!("{PLANTED_CANARY:?}}},{{\"part\":\"inbox\""),
            1,
        );
        assert_eq!(
            verify(bytes.as_bytes(), &r, &[]).unwrap_err(),
            "secret_present"
        );
        // Keys are decoded and inspected too: an escaped key is its value.
        let at = "{\"part\":\"inbox\"";
        let bytes = valid.replacen(at, "{\"\\u002fhome\\u002fx\":1,\"part\":\"inbox\"", 1);
        assert_eq!(verify(bytes.as_bytes(), &r, &[]).unwrap_err(), "host_path");
        let bytes = valid.replacen(at, "{\"extra\":1,\"part\":\"inbox\"", 1);
        assert_eq!(
            verify(bytes.as_bytes(), &r, &[]).unwrap_err(),
            "unproven_value"
        );
        let bytes = valid.replacen(at, "{\"part\":\"app_url\",\"part\":\"inbox\"", 1);
        assert_eq!(
            verify(bytes.as_bytes(), &r, &[]).unwrap_err(),
            "duplicate_key"
        );
        // Worst first, whichever comes first in the bytes.
        let one = String::from_utf8(poisoned(&valid, "\"prose\"", "/tmp/x")).unwrap();
        let two = poisoned(&one, "\"prose\"", PLANTED_CANARY);
        assert_eq!(verify(&two, &r, &[]).unwrap_err(), "secret_present");
    }
    #[test]
    fn the_verifier_refuses_shape_identity_and_reference_faults() {
        let r = row("signup", "null", None);
        let s = project(&wrong_inbox_claude(), 1, claude_stream);
        let t = observed(&r, vec![s]);
        let valid = String::from_utf8(encode(&t).unwrap()).unwrap();
        let refuse = |bytes: &[u8]| verify(bytes, &r, &[]).unwrap_err();
        assert_eq!(refuse(b"{"), "invalid_json");
        assert_eq!(refuse(format!(" {valid}").as_bytes()), "non_canonical");
        assert_eq!(refuse(&vec![b' '; TRIAL_LIMIT + 1]), "oversize");
        let mut deep = "1".to_string();
        for _ in 0..=DEPTH_LIMIT {
            deep = format!("[{deep}]");
        }
        assert_eq!(refuse(deep.as_bytes()), "depth_exceeded");
        let edit = |f: &dyn Fn(&mut Transcript)| {
            let mut t = t.clone();
            f(&mut t);
            serde_json::to_vec(&t).unwrap()
        };
        assert_eq!(
            refuse(&edit(&|t| t.schema_version = 2)),
            "transcript_version"
        );
        assert_eq!(
            refuse(&edit(&|t| t.trial_id = "f".repeat(32))),
            "transcript_identity_mismatch"
        );
        assert_eq!(
            refuse(&edit(&|t| t.source = SourceKind::Claude)),
            "transcript_source_mismatch"
        );
        assert_eq!(
            refuse(&edit(&|t| t.sessions.push(t.sessions[0].clone()))),
            "transcript_roster_mismatch"
        );
        assert_eq!(
            refuse(&edit(&|t| t.sessions[0].session = 1)),
            "session_ordinal"
        );
        let ev = |f: &dyn Fn(&mut Vec<Event>)| edit(&|t| f(&mut t.sessions[0].events));
        let message = |group, parts| Event::Message {
            seq: 4,
            group,
            parts,
        };
        assert_eq!(
            refuse(&ev(&|e| e.push(message(3, vec![Part::Inbox { agent: 1 }])))),
            "foreign_reference"
        );
        assert_eq!(
            refuse(&ev(
                &|e| e.push(message(3, vec![Part::Identity { agent: 3 }]))
            )),
            "foreign_reference"
        );
        assert_eq!(refuse(&ev(&|e| e.swap(0, 3))), "event_ordinal");
        assert_eq!(
            refuse(&ev(&|e| e.push(message(0, vec![])))),
            "event_group_order"
        );
        let result = |call, outcome, parts| Event::Result {
            seq: 4,
            group: 4,
            call,
            outcome,
            parts,
        };
        assert_eq!(
            refuse(&ev(&|e| e.push(result(0, Outcome::Ok, vec![])))),
            "result_correlation"
        );
        assert_eq!(
            refuse(&ev(&|e| e.push(result(7, Outcome::Ok, vec![])))),
            "result_correlation"
        );
        let call = |call, tool, arguments| Event::Call {
            seq: 4,
            group: 4,
            call,
            tool,
            arguments,
        };
        let one = |key, value| vec![Argument { key, value }];
        let refusals = [
            (call(3, Tool::SwarmailGetEmail, vec![]), "call_ordinal"),
            (
                call(1, Tool::Other, one(Key::Id, Value::Null)),
                "unreviewed_tool_arguments",
            ),
            (
                call(1, Tool::SwarmailGetEmail, one(Key::Untrusted, Value::Null)),
                "untrusted_key_value",
            ),
            (
                call(
                    1,
                    Tool::SwarmailGetEmail,
                    one(
                        Key::Id,
                        Value::Fact {
                            fact: omitted(Omission::UntrustedKey),
                        },
                    ),
                ),
                "untrusted_key_value",
            ),
            (
                call(1, Tool::SwarmailGetEmail, one(Key::Inbox, Value::Null)),
                "unreviewed_tool_key",
            ),
            (
                call(
                    1,
                    Tool::SwarmailGetEmail,
                    one(
                        Key::Id,
                        Value::Fact {
                            fact: Part::Inbox { agent: 0 },
                        },
                    ),
                ),
                "wrong_field",
            ),
            (
                call(
                    1,
                    Tool::SwarmailSearchEmails,
                    one(Key::Inbox, Value::Fact { fact: Part::AppUrl }),
                ),
                "wrong_field",
            ),
            (
                call(
                    1,
                    Tool::SwarmailSearchEmails,
                    one(
                        Key::Inbox,
                        Value::Fact {
                            fact: Part::Inbox { agent: 2 },
                        },
                    ),
                ),
                "foreign_reference",
            ),
        ];
        for (event, name) in refusals {
            assert_eq!(refuse(&ev(&|e| e.push(event.clone()))), name);
        }
        let bytes = ev(&|e| {
            e.push(call(1, Tool::SwarmailGetEmail, vec![]));
            e.push(Event::Result {
                seq: 5,
                group: 5,
                call: 1,
                outcome: Outcome::Empty,
                parts: vec![Part::AppUrl],
            });
        });
        assert_eq!(refuse(&bytes), "empty_result_with_parts");
        let cov = |f: &dyn Fn(&mut Coverage)| edit(&|t| f(&mut t.sessions[0].coverage));
        let un = Component::Unavailable(Reason::SourceUnsupported);
        assert_eq!(refuse(&cov(&|c| c.messages = un)), "event_without_coverage");
        assert_eq!(refuse(&cov(&|c| c.calls = un)), "event_without_coverage");
        assert_eq!(
            refuse(&cov(&|c| c.arguments = un)),
            "event_without_coverage"
        );
        assert_eq!(refuse(&cov(&|c| c.results = un)), "event_without_coverage");
        let mut bare = unobserved(&r);
        bare.sessions[0].truncation = Truncation::EventCap;
        assert_eq!(
            refuse(&serde_json::to_vec(&bare).unwrap()),
            "truncation_without_evidence"
        );
        bare.sessions[0].truncation = Truncation::None;
        bare.sessions[0].coverage = Coverage::observed();
        bare.sessions[0].events = (0..=EVENT_LIMIT as u32)
            .map(|seq| Event::Message {
                seq,
                group: 0,
                parts: vec![],
            })
            .collect();
        assert_eq!(
            refuse(&serde_json::to_vec(&bare).unwrap()),
            "event_cap_exceeded"
        );
        // The same bytes under another task's row refuse.
        let multi = row("inbox-isolation", "null", None);
        assert_eq!(
            verify(valid.as_bytes(), &multi, &[]).unwrap_err(),
            "transcript_task_mismatch"
        );
    }
    #[test]
    fn selection_ranks_classes_and_takes_three_distinct_eligible_ids() {
        use crate::state::FailureClass as F;
        let c = |id: &str, class, evidence| Candidate {
            trial_id: id.repeat(32),
            class,
            evidence,
        };
        let cohort = vec![
            c("5", Some(F::WrongMessage), Evidence::Eligible),
            c("1", Some(F::WrongMessage), Evidence::Eligible),
            c("4", Some(F::WrongMessage), Evidence::Eligible),
            c("2", Some(F::WrongMessage), Evidence::Eligible),
            c("3", Some(F::WrongMessage), Evidence::UnavailableOnly),
            c("6", Some(F::GaveUp), Evidence::Eligible),
            c("7", Some(F::GaveUp), Evidence::LegacyNotRecorded),
            c("8", Some(F::GaveUp), Evidence::UnavailableOnly),
            c("9", Some(F::HarnessError), Evidence::Eligible),
            c("a", Some(F::HarnessError), Evidence::Eligible),
            c("b", Some(F::HarnessError), Evidence::Eligible),
            c("c", None, Evidence::Eligible),
        ];
        let summary: Vec<_> = select(&cohort)
            .iter()
            .map(|s| {
                let ids: String = s.selected.iter().map(|i| &i[..1]).collect();
                (s.class, s.failures, ids, s.shortfall)
            })
            .collect();
        assert_eq!(
            summary,
            vec![
                ("wrong_message", 5, "124".to_string(), 0),
                ("gave_up", 3, "6".to_string(), 2),
                ("harness_error", 3, "9ab".to_string(), 0),
            ]
        );
        // A duplicate id is one example, never two.
        let dup = vec![
            c("1", Some(F::Budget), Evidence::Eligible),
            c("1", Some(F::Budget), Evidence::Eligible),
        ];
        assert_eq!(select(&dup)[0].selected.len(), 1);
        assert_eq!(select(&dup)[0].shortfall, 2);
        assert!(select(&[]).is_empty());
    }
    #[test]
    fn coverage_is_established_only_by_recognized_source_evidence() {
        let unknown = Coverage::unavailable(Reason::CoverageUnknown);
        let init = json!({"type":"system","subtype":"init","session_id":"s","cwd":"/home/u"});
        let fin = json!({"type":"result","subtype":"success"});
        let text =
            |t: &str| json!({"type":"assistant","message":{"content":[{"type":"text","text":t}]}});
        let r = row("signup", "null", None);
        let check = |s: Session| {
            verify(&encode(&observed(&r, vec![s.clone()])).unwrap(), &r, &[]).unwrap();
            s
        };
        // Empty input, a generic init, a final-only stream: unknown.
        for bytes in [
            Vec::new(),
            lines(std::slice::from_ref(&init)),
            lines(std::slice::from_ref(&fin)),
        ] {
            let s = check(project(&bytes, 1, claude_stream));
            assert_eq!((s.coverage, s.events.len()), (unknown, 0));
        }
        let s = check(project(&lines(&[init.clone(), fin.clone()]), 1, codex_exec));
        assert_eq!(s.coverage, unknown);
        // A Codex turn with no item establishes nothing either.
        let s = check(project(
            &lines(&[
                json!({"type":"turn.started"}),
                json!({"type":"turn.completed"}),
            ]),
            1,
            codex_exec,
        ));
        assert_eq!(s.coverage, unknown);
        // A recognized assistant record and the terminal record: the
        // components with no event are observed empty.
        let s = check(project(
            &lines(&[init.clone(), text("done"), fin.clone()]),
            1,
            claude_stream,
        ));
        assert_eq!(s.coverage, Coverage::observed());
        assert_eq!(s.events.len(), 1);
        let thinking =
            json!({"type":"assistant","message":{"content":[{"type":"thinking","thinking":"x"}]}});
        let s = check(project(&lines(&[thinking, fin.clone()]), 1, claude_stream));
        assert_eq!((s.coverage, s.events.len()), (Coverage::observed(), 0));
        // A call whose reply never came, in a completed session.
        let tool_use = json!({"type":"assistant","message":{"content":[
            {"type":"tool_use","id":"u1","name":"mcp__swarmail__swarmail_get_email","input":{"id":"m-1"}}]}});
        let s = check(project(
            &lines(&[tool_use.clone(), fin.clone()]),
            1,
            claude_stream,
        ));
        assert_eq!(s.coverage.calls, Component::Observed);
        assert_eq!(s.coverage.results, Component::Partial(Reason::MissingReply));
        // The same without the terminal record: an interrupted prefix, and
        // results stay unknown (never observed empty).
        let s = check(project(&lines(&[tool_use]), 1, claude_stream));
        assert_eq!(s.coverage.calls, Component::Partial(Reason::Interrupted));
        assert_eq!(s.coverage.messages, Component::Partial(Reason::Interrupted));
        assert_eq!(
            s.coverage.results,
            Component::Unavailable(Reason::CoverageUnknown)
        );
        // A malformed suffix keeps the proved prefix.
        let mut bytes = lines(&[text("eval-89abcdef-ada")]);
        bytes.extend_from_slice(b"{\"type\":\"assistant\",\"message\"");
        let s = check(project(&bytes, 1, claude_stream));
        assert_eq!(s.events.len(), 1);
        assert_eq!(
            s.coverage.messages,
            Component::Partial(Reason::FormatUnknown)
        );
        assert_eq!(
            s.coverage.results,
            Component::Unavailable(Reason::CoverageUnknown)
        );
        // An observed empty reply is not a missing one.
        let s = check(project(&wrong_inbox_claude(), 1, claude_stream));
        assert!(
            matches!(&s.events[2], Event::Result { outcome: Outcome::Empty, parts, .. } if parts.is_empty())
        );
        assert_eq!(s.coverage.results, Component::Observed);
    }
    #[test]
    fn codex_revisions_apply_in_place_and_ids_stay_session_local() {
        let item = |id: &str, inbox: &str, status: &str| {
            json!({"id":id,"type":"mcp_tool_call","server":"swarmail","tool":"swarmail_search_emails",
                   "arguments":{"inbox":inbox},"status":status,"result":{"content":[{"type":"text","text":"[]"}]},"error":null})
        };
        let ada = "eval-89abcdef-ada";
        let wrong = "eval-00000000-grace";
        let stream = lines(&[
            json!({"type":"item.started","item":item("a", ada, "in_progress")}),
            // A revision: the same call, its argument changed.
            json!({"type":"item.updated","item":item("a", wrong, "in_progress")}),
            // A distinct id with identical arguments is a distinct call.
            json!({"type":"item.started","item":item("b", wrong, "in_progress")}),
            // Replies in reverse order of the calls.
            json!({"type":"item.completed","item":item("b", wrong, "completed")}),
            json!({"type":"item.completed","item":item("a", wrong, "completed")}),
            // A closed id seen again: an unknown lifecycle, no new call.
            json!({"type":"item.updated","item":item("a", ada, "in_progress")}),
            json!({"type":"turn.completed"}),
        ]);
        let s = project(&stream, 1, codex_exec);
        let shape: Vec<_> = s
            .events
            .iter()
            .map(|e| match e {
                Event::Call {
                    call,
                    group,
                    arguments,
                    ..
                } => format!("c{call}@{group}:{:?}", arguments[0].value),
                Event::Result { call, group, .. } => format!("r{call}@{group}"),
                Event::Message { .. } => "m".into(),
            })
            .collect();
        let unassigned = format!(
            "{:?}",
            Value::Fact {
                fact: Part::UnassignedInbox
            }
        );
        assert_eq!(
            shape,
            vec![
                format!("c0@0:{unassigned}"),
                format!("c1@2:{unassigned}"),
                // Each reply shares the group of the record that carried it.
                "r1@3".to_string(),
                "r0@4".to_string(),
            ]
        );
        assert_eq!(
            s.coverage.calls,
            Component::Partial(Reason::UnknownLifecycle)
        );
        assert_eq!(s.coverage.results, Component::Observed);
        // Three sessions reusing the same raw call id: three calls, each
        // session-local, no order implied between them.
        let r = row("inbox-isolation", "null", None);
        let roster = roster(3);
        let sessions: Vec<_> = (0..3)
            .map(|i| {
                let mut p = SessionProjector::new(&roster, i);
                p.stream(&stream, codex_exec);
                p.finish()
            })
            .collect();
        assert!(sessions.iter().all(|s| s.events == sessions[0].events));
        let t = observed(&r, sessions);
        verify(&encode(&t).unwrap(), &r, &[]).unwrap();
    }
    #[test]
    fn foreign_servers_keep_no_arguments_and_builtin_replies_are_no_orphans() {
        let stream = lines(&[
            json!({"type":"assistant","message":{"content":[
                {"type":"tool_use","id":"f1","name":"mcp__mail-target__swarmail_search_emails","input":{"inbox":"eval-89abcdef-ada"}},
                {"type":"tool_use","id":"b1","name":"Bash","input":{"command":"cat /home/u/.env"}},
                {"type":"tool_use","id":"s1","name":"mcp__swarmail__swarmail_search_emails","input":{"inbox":"eval-89abcdef-ada","id":"m-1"}}]}}),
            json!({"type":"user","message":{"content":[
                {"type":"tool_result","tool_use_id":"b1","content":"HOME=/home/u"},
                {"type":"tool_result","tool_use_id":"s1","content":"[]"},
                {"type":"tool_result","tool_use_id":"f1","content":"eval-89abcdef-ada"}]}}),
            json!({"type":"result"}),
        ]);
        let s = project(&stream, 1, claude_stream);
        let untrusted = Argument {
            key: Key::Untrusted,
            value: Value::Fact {
                fact: omitted(Omission::UntrustedKey),
            },
        };
        let inbox = Argument {
            key: Key::Inbox,
            value: Value::Fact {
                fact: Part::Inbox { agent: 0 },
            },
        };
        assert_eq!(
            s.events,
            vec![
                Event::Call {
                    seq: 0,
                    group: 0,
                    call: 0,
                    tool: Tool::Other,
                    arguments: vec![]
                },
                // `id` is no key of this tool's schema.
                Event::Call {
                    seq: 1,
                    group: 0,
                    call: 1,
                    tool: Tool::SwarmailSearchEmails,
                    arguments: vec![untrusted, inbox]
                },
                Event::Result {
                    seq: 2,
                    group: 1,
                    call: 1,
                    outcome: Outcome::Empty,
                    parts: vec![]
                },
                Event::Result {
                    seq: 3,
                    group: 1,
                    call: 0,
                    outcome: Outcome::Ok,
                    parts: vec![Part::Inbox { agent: 0 }]
                },
            ]
        );
        assert_eq!(s.coverage.results, Component::Observed);
        assert_eq!(s.coverage.calls, Component::Partial(Reason::Builtin));
        let r = row("signup", "null", None);
        let text = String::from_utf8(encode(&observed(&r, vec![s])).unwrap()).unwrap();
        assert!(!text.contains("HOME") && !text.contains("/home"), "{text}");
    }
    #[test]
    fn producer_numbers_never_survive_any_argument_shape() {
        let r = roster(1);
        let mut p = SessionProjector::new(&r, 0);
        p.record(vec![
            call(
                "1",
                "swarmail",
                "swarmail_search_emails",
                json!({"limit":5,"offset":-3,"since_ms":1.5,"inbox":true,"to":null,"from":"",
                       "subject":["a"],"id":123456789012u64}),
            ),
            call(
                "2",
                "swarmail",
                "swarmail_wait_for_email",
                json!({"count":1e300,"timeout_ms":{"x":1}}),
            ),
            call("3", "swarmail", "swarmail_get_email", json!(42)),
            call("4", "swarmail", "swarmail_get_email", json!("m-1")),
            call("5", "swarmail", "swarmail_get_email", json!(null)),
            call(
                "6",
                "swarmail",
                "swarmail_get_email",
                json!({"id":"eval-89abcdef-ada"}),
            ),
        ]);
        let s = p.finish();
        let args: Vec<Vec<Argument>> = s
            .events
            .iter()
            .map(|e| match e {
                Event::Call { arguments, .. } => arguments.clone(),
                _ => panic!(),
            })
            .collect();
        let dynamic = Value::Fact {
            fact: omitted(Omission::DynamicValue),
        };
        let structured = Value::Fact {
            fact: omitted(Omission::Structured),
        };
        let a = |key, value| Argument { key, value };
        let untrusted = a(
            Key::Untrusted,
            Value::Fact {
                fact: omitted(Omission::UntrustedKey),
            },
        );
        assert_eq!(
            args[0],
            vec![
                a(Key::From, Value::EmptyString),
                untrusted,
                a(Key::Inbox, Value::Bool { value: true }),
                a(Key::Limit, dynamic),
                a(Key::Offset, dynamic),
                a(Key::SinceMs, dynamic),
                a(Key::Subject, structured),
                a(Key::To, Value::Null),
            ]
        );
        assert_eq!(
            args[1],
            vec![a(Key::Count, dynamic), a(Key::TimeoutMs, structured)]
        );
        let scalar = vec![a(Key::Untrusted, structured)];
        assert_eq!(args[2], scalar);
        assert_eq!(args[3], scalar);
        assert!(args[4].is_empty());
        // A fixture fact in a field that cannot hold it is withheld.
        assert_eq!(args[5], vec![a(Key::Id, dynamic)]);
        let row = row("signup", "null", None);
        let bytes = encode(&observed(&row, vec![s])).unwrap();
        verify(&bytes, &row, &[]).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        for n in ["123456789012", "1.5", "1e300", ":-3", ":42"] {
            assert!(!text.contains(n), "{n}: {text}");
        }
        // A producer number rebound under a reviewed key, in any shape the
        // old schema had, refuses with a finite name.
        let at = "{\"key\":\"limit\",\"value\":{\"kind\":\"fact\",\"fact\":{\"part\":\"omitted\",\"reason\":\"dynamic_value\"}}}";
        assert!(text.contains(at), "{text}");
        for planted in [
            "{\"key\":\"limit\",\"value\":{\"kind\":\"integer\",\"value\":123456789012}}",
            "{\"key\":\"limit\",\"value\":123456789012}",
            "{\"key\":\"limit\",\"value\":{\"kind\":\"fact\",\"fact\":{\"part\":\"inbox\",\"agent\":123456789012}}}",
        ] {
            let bytes = text.replacen(at, planted, 1);
            let err = verify(bytes.as_bytes(), &row, &[]).unwrap_err();
            assert_eq!(err, "unproven_value", "{planted}");
        }
    }
    #[test]
    fn the_task_identity_is_bound_and_a_same_count_transplant_refuses() {
        let signup = bound_row("signup");
        let otp = bound_row("otp");
        assert_eq!(assigned(&signup), assigned(&otp));
        let t = unobserved(&signup);
        assert_eq!(t.task.as_deref(), Some("signup"));
        assert!(t.definition_sha256.is_some());
        verify(&encode(&t).unwrap(), &signup, &[]).unwrap();
        // The same trial id, the same agent count, another task.
        assert_eq!(
            verify(&encode(&unobserved(&otp)).unwrap(), &signup, &[]).unwrap_err(),
            "transcript_task_mismatch"
        );
        let edit = |f: &dyn Fn(&mut Transcript)| {
            let mut x = t.clone();
            f(&mut x);
            verify(&serde_json::to_vec(&x).unwrap(), &signup, &[]).unwrap_err()
        };
        assert_eq!(edit(&|x| x.task = None), "transcript_task_mismatch");
        assert_eq!(
            edit(&|x| x.definition_sha256 = Some("0".repeat(64))),
            "transcript_task_mismatch"
        );
        assert_eq!(
            edit(&|x| x.definition_sha256 = None),
            "transcript_task_mismatch"
        );
        // A row whose recorded digest is not its catalogue task's.
        let mut forged = signup.clone();
        forged.provenance.task.definition_sha256 = crate::provenance::Availability::present(
            crate::provenance::task_hash("otp").unwrap(),
            crate::provenance::Source::CatalogueDefinition,
        );
        assert_eq!(
            verify(&encode(&unobserved(&forged)).unwrap(), &forged, &[]).unwrap_err(),
            "transcript_task_mismatch"
        );
        // A refused row's arbitrary task text is never copied.
        let t = unobserved(&row("/home/someone/task", "null", None));
        assert_eq!((t.task, t.definition_sha256), (None, None));
    }
    #[test]
    fn the_private_registry_withholds_colliding_facts() {
        use crate::toolvalues::Registry;
        let wrong = "eval-00000000-grace";
        let ada = "eval-89abcdef-ada";
        // A live registry with the trial's bearer and the planted canary:
        // the wrong-inbox reference and the expected inbox still survive,
        // the canary never does.
        let mut live = Registry::new();
        live.register("bearer-7f3a9c2e5b8d1f4a6c0e");
        live.register(PLANTED_CANARY);
        let r = roster_with(1, live);
        assert_eq!(r.fact(wrong), Some(Part::UnassignedInbox));
        assert_eq!(r.fact(ada), Some(Part::Inbox { agent: 0 }));
        assert_eq!(
            r.scan(&format!("{PLANTED_CANARY} {ada}")),
            vec![omitted(Omission::Prose), Part::Inbox { agent: 0 }]
        );
        // A fact that collides with a registered literal is withheld.
        let mut collide = Registry::new();
        collide.register(ada);
        let r = roster_with(1, collide);
        assert_eq!(r.fact(ada), None);
        assert_eq!(r.scan(ada), vec![omitted(Omission::Prose)]);
        // An incomplete registry gives no provenance: nothing but omissions.
        let mut poisoned = Registry::new();
        poisoned.poison();
        let r = roster_with(1, poisoned);
        assert_eq!(r.fact(ada), None);
        assert_eq!(r.fact(wrong), None);
        assert_eq!(
            r.scan(&format!("{ada} {wrong}")),
            vec![omitted(Omission::Prose)]
        );
        // A roster is built from an actual assignment only.
        let bad = |inbox: &str| {
            Roster::assigned(
                vec![Assigned {
                    identity: "a@example.test".into(),
                    inbox: inbox.into(),
                }],
                String::new(),
                String::new(),
                Registry::new(),
            )
            .unwrap_err()
        };
        assert_eq!(bad("ada"), "roster_assignment");
        assert_eq!(bad("eval-89abcdef-grace"), "roster_assignment");
        assert_eq!(roster(3).len(), 3);
        assert!(!roster(1).is_empty());
    }
    #[test]
    fn eligibility_needs_a_fact_bearing_message_or_tool_evidence() {
        let r = row("signup", "null", None);
        let with = |parts: Vec<Part>| {
            let mut t = unobserved(&r);
            t.sessions[0].coverage = Coverage::observed();
            t.sessions[0].events = vec![Event::Message {
                seq: 0,
                group: 0,
                parts,
            }];
            t
        };
        assert!(!diagnostic(&unobserved(&r)));
        assert!(!diagnostic(&with(vec![])));
        assert!(!diagnostic(&with(vec![omitted(Omission::Prose)])));
        assert!(diagnostic(&with(vec![
            omitted(Omission::Prose),
            Part::UnassignedInbox
        ])));
        let mut t = with(vec![]);
        t.sessions[0].events.push(Event::Call {
            seq: 1,
            group: 1,
            call: 0,
            tool: Tool::Other,
            arguments: vec![],
        });
        assert!(diagnostic(&t));
    }
    #[test]
    fn the_verifier_bounds_calls_awaiting_their_reply() {
        let r = row("signup", "null", None);
        let doc = |n: u32, answer_first: bool| {
            let mut t = unobserved(&r);
            t.sessions[0].coverage = Coverage::observed();
            let mut events = Vec::new();
            for call in 0..n {
                let at = events.len() as u32;
                events.push(Event::Call {
                    seq: at,
                    group: at,
                    call,
                    tool: Tool::SwarmailClearAll,
                    arguments: vec![],
                });
                if answer_first && call == 0 {
                    events.push(Event::Result {
                        seq: at + 1,
                        group: at + 1,
                        call: 0,
                        outcome: Outcome::Ok,
                        parts: vec![],
                    });
                }
            }
            t.sessions[0].events = events;
            serde_json::to_vec(&t).unwrap()
        };
        let limit = IN_FLIGHT_LIMIT as u32;
        verify(&doc(limit, false), &r, &[]).unwrap();
        assert_eq!(
            verify(&doc(limit + 1, false), &r, &[]).unwrap_err(),
            "in_flight_cap_exceeded"
        );
        verify(&doc(limit + 1, true), &r, &[]).unwrap();
    }
}
