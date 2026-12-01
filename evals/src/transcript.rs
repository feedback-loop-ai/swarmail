//! Fixture-proven trial transcripts (issue #391; proposed decision 0143).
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
//! Live sources: decision 0143 is *proposed*. Its launch exception (a
//! runner-owned stdout reader on direct Claude/Codex launches, the dsh
//! session reader and the nested driver handoff) amends accepted rulings
//! and waits for the operator (0045 §8). Until then every agent session of
//! a wrapper profile is recorded as typed `unavailable` with the reason
//! `launch_exception_pending`; the projector and its pinned-shape parsers
//! are exercised offline only.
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
    /// Decision 0143's launch exception is not accepted yet.
    LaunchExceptionPending,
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
/// One argument value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Value {
    Fact { fact: Part },
    Integer { value: i64 },
    Bool { value: bool },
    Null,
    EmptyString,
}
/// The largest integer argument retained; larger ones may be identifiers.
pub const INTEGER_LIMIT: u64 = 1 << 40;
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
impl Tool {
    /// A tool by its bare or `mcp__<server>__`-qualified name.
    pub fn of(name: &str) -> Self {
        let bare = match name.strip_prefix("mcp__") {
            Some(rest) => rest.split_once("__").map_or(rest, |(_, t)| t),
            None => name,
        };
        match serde_json::from_value(serde_json::Value::String(bare.into())) {
            Ok(Tool::Other) | Err(_) => Tool::Other,
            Ok(t) => t,
        }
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
    pub source: SourceKind,
    pub route: Route,
    pub sessions: Vec<Session>,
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
/// Whether roster agent `index` of `row` ever ran to an exit.
fn started(row: &TrialResult, index: usize) -> bool {
    row.agent_exits
        .get(index)
        .is_some_and(|e| e.code.is_some() || e.signal.is_some())
}
/// The record of a trial whose sources were not observed: one session per
/// assigned agent, in assignment order, each typed `unavailable` with its
/// reason. This is every live trial's transcript until 0143 is accepted.
pub fn unobserved(row: &TrialResult) -> Transcript {
    let (source, route) = source_of(row);
    let reason = match source {
        SourceKind::Builtin => Reason::Builtin,
        SourceKind::External | SourceKind::None => Reason::SourceUnsupported,
        SourceKind::Claude | SourceKind::Codex | SourceKind::Dsh => Reason::LaunchExceptionPending,
    };
    Transcript {
        schema_version: SCHEMA_VERSION,
        trial_id: row.trial_id.clone(),
        source,
        route,
        sessions: (0..assigned(row))
            .map(|i| Session {
                session: i as u32,
                coverage: Coverage::unavailable(if started(row, i) {
                    reason
                } else {
                    Reason::NotStarted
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
#[derive(Debug, Clone)]
pub struct Roster {
    pub agents: Vec<Assigned>,
    pub app_url: String,
    pub mcp_url: String,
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
    /// The role of an exact value, if it is a whole fixture fact.
    pub fn fact(&self, value: &str) -> Option<Part> {
        if value.is_empty() {
            return None;
        }
        if value == self.mcp_url {
            return Some(Part::McpUrl);
        }
        if value == self.app_url {
            return Some(Part::AppUrl);
        }
        for (i, a) in self.agents.iter().enumerate() {
            if value == a.identity {
                return Some(Part::Identity { agent: i as u8 });
            }
            if value == a.inbox {
                return Some(Part::Inbox { agent: i as u8 });
            }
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
    Message(String),
    Call {
        id: String,
        tool: String,
        arguments: serde_json::Value,
    },
    /// A tool the CLI runs itself (a shell, an editor): not retained.
    Builtin,
    Result {
        id: String,
        is_error: bool,
        content: serde_json::Value,
    },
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
/// One session's bounded projection.
pub struct SessionProjector<'a> {
    roster: &'a Roster,
    session: Session,
    in_flight: std::collections::BTreeMap<String, u32>,
    calls: u32,
    group: u32,
    input: usize,
    stopped: bool,
}
impl<'a> SessionProjector<'a> {
    pub fn new(roster: &'a Roster, session: u32) -> Self {
        Self {
            roster,
            session: Session {
                session,
                coverage: Coverage::observed(),
                truncation: Truncation::None,
                events: Vec::new(),
            },
            in_flight: Default::default(),
            calls: 0,
            group: 0,
            input: 0,
            stopped: false,
        }
    }
    /// Stop at the first exceeded limit: every component keeps its proved
    /// prefix and names the limit; later input is drained, never parsed.
    fn stop(&mut self, why: Truncation) {
        if !self.stopped {
            self.stopped = true;
            self.session.truncation = why;
            self.session.coverage.close(Reason::Truncated);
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
    fn event(&mut self, group: u32, e: SourceEvent) {
        match e {
            SourceEvent::Message(text) => {
                let parts = self.roster.scan(&text);
                self.push(|seq| Event::Message { seq, group, parts });
            }
            SourceEvent::Builtin => partial(&mut self.session.coverage.calls, Reason::Builtin),
            SourceEvent::Unknown => {
                partial(&mut self.session.coverage.calls, Reason::UnknownLifecycle)
            }
            SourceEvent::Call {
                id,
                tool,
                arguments,
            } => {
                // A second sighting of an in-flight call is an update to
                // that call, never a new one.
                if self.in_flight.contains_key(&id) {
                    return;
                }
                if self.in_flight.len() >= IN_FLIGHT_LIMIT {
                    return self.stop(Truncation::InFlightCap);
                }
                let tool = Tool::of(&tool);
                let arguments = match tool {
                    Tool::Other => Vec::new(),
                    _ => self.arguments(&arguments),
                };
                let call = self.calls;
                if self.push(|seq| Event::Call {
                    seq,
                    group,
                    call,
                    tool,
                    arguments,
                }) {
                    self.calls += 1;
                    self.in_flight.insert(id, call);
                }
            }
            SourceEvent::Result {
                id,
                is_error,
                content,
            } => {
                let Some(call) = self.in_flight.get(&id).copied() else {
                    return partial(&mut self.session.coverage.results, Reason::OrphanReply);
                };
                let (outcome, parts) = self.result(is_error, &content);
                if self.push(|seq| Event::Result {
                    seq,
                    group,
                    call,
                    outcome,
                    parts,
                }) {
                    self.in_flight.remove(&id);
                }
            }
        }
    }
    fn value(&self, v: &serde_json::Value) -> Value {
        use serde_json::Value as J;
        let omit = |reason| Value::Fact {
            fact: omitted(reason),
        };
        match v {
            J::Null => Value::Null,
            J::Bool(b) => Value::Bool { value: *b },
            J::Number(n) => match n.as_i64() {
                Some(value) if value.unsigned_abs() <= INTEGER_LIMIT => Value::Integer { value },
                _ => omit(Omission::DynamicValue),
            },
            J::String(s) if s.is_empty() => Value::EmptyString,
            J::String(s) => self
                .roster
                .fact(s)
                .map_or(omit(Omission::DynamicValue), |fact| Value::Fact { fact }),
            J::Array(_) | J::Object(_) => omit(Omission::Structured),
        }
    }
    fn arguments(&self, args: &serde_json::Value) -> Vec<Argument> {
        let untrusted = |reason| Argument {
            key: Key::Untrusted,
            value: Value::Fact {
                fact: omitted(reason),
            },
        };
        let Some(map) = args.as_object() else {
            return match args {
                serde_json::Value::Null => Vec::new(),
                _ => vec![untrusted(Omission::Structured)],
            };
        };
        map.iter()
            .map(|(k, v)| {
                match serde_json::from_value::<Key>(serde_json::Value::String(k.clone())) {
                    Ok(key) if key != Key::Untrusted => Argument {
                        key,
                        value: self.value(v),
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
    /// The session as observed so far.
    pub fn finish(self) -> Session {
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

/// Claude Code's `--output-format stream-json` records (the pinned 2.1.329
/// shape, offline only until 0143 is accepted): assistant `text` and
/// `tool_use` blocks, user `tool_result` blocks. Init, thinking, result and
/// diagnostic records carry nothing.
pub fn claude_stream(v: &serde_json::Value) -> Vec<SourceEvent> {
    let blocks = v["message"]["content"].as_array();
    match (v["type"].as_str(), blocks) {
        (Some("assistant"), Some(blocks)) => blocks
            .iter()
            .filter_map(|b| match b["type"].as_str() {
                Some("text") => b["text"].as_str().map(|t| SourceEvent::Message(t.into())),
                Some("tool_use") => {
                    let name = b["name"].as_str().unwrap_or_default();
                    let id = b["id"].as_str().unwrap_or_default();
                    Some(if name.starts_with("mcp__") && !id.is_empty() {
                        SourceEvent::Call {
                            id: id.into(),
                            tool: name.into(),
                            arguments: b["input"].clone(),
                        }
                    } else {
                        SourceEvent::Builtin
                    })
                }
                Some("thinking" | "redacted_thinking") => None,
                _ => Some(SourceEvent::Unknown),
            })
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
        _ => Vec::new(),
    }
}
/// Codex `exec --json` records (the pinned 0.172.0 shape, offline only
/// until 0143 is accepted): completed `agent_message` items, and the
/// `mcp_tool_call` item lifecycle (a call at its first sighting, its result
/// at completion). Command execution and file changes are the CLI's own
/// tools; reasoning, plan and turn records carry nothing.
pub fn codex_exec(v: &serde_json::Value) -> Vec<SourceEvent> {
    let item = &v["item"];
    let lifecycle = matches!(
        v["type"].as_str(),
        Some("item.started" | "item.updated" | "item.completed")
    );
    let completed = v["type"].as_str() == Some("item.completed");
    if !lifecycle {
        return Vec::new();
    }
    match item["type"].as_str() {
        Some("agent_message") if completed => item["text"]
            .as_str()
            .map(|t| vec![SourceEvent::Message(t.into())])
            .unwrap_or_default(),
        Some("agent_message" | "reasoning" | "todo_list") => Vec::new(),
        Some("mcp_tool_call") => {
            let id = item["id"].as_str().unwrap_or_default().to_string();
            let call = SourceEvent::Call {
                id: id.clone(),
                tool: format!(
                    "mcp__{}__{}",
                    item["server"].as_str().unwrap_or_default(),
                    item["tool"].as_str().unwrap_or_default()
                ),
                arguments: item["arguments"].clone(),
            };
            if !completed {
                return vec![call];
            }
            let failed = !item["error"].is_null() || item["status"].as_str() == Some("failed");
            let content = match failed {
                true => item["error"]["message"].clone(),
                false => item["result"].clone(),
            };
            vec![
                call,
                SourceEvent::Result {
                    id,
                    is_error: failed,
                    content,
                },
            ]
        }
        Some("command_execution" | "file_change" | "web_search") => vec![SourceEvent::Builtin],
        _ => vec![SourceEvent::Unknown],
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
fn mark_budget(s: &mut Session) {
    s.truncation = Truncation::TrialBudget;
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
fn argument(a: &Argument, agents: usize) -> Result<(), &'static str> {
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
        (_, Value::Integer { value }) if value.unsigned_abs() > INTEGER_LIMIT => {
            Err("integer_range")
        }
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
    if s.truncation != Truncation::None && !c.any_evidenced() {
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
                arguments.iter().try_for_each(|a| argument(a, agents))?;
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
/// publishing: at least one retained message, call or result.
pub fn diagnostic(t: &Transcript) -> bool {
    t.sessions.iter().any(|s| !s.events.is_empty())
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
    fn roster(n: usize) -> Roster {
        Roster {
            agents: (0..n)
                .map(|i| Assigned {
                    identity: format!("{}.1a2b3@example.test", INBOX_NAMES[i]),
                    inbox: format!("eval-89abcdef-{}", INBOX_NAMES[i]),
                })
                .collect(),
            app_url: "http://127.0.0.1:41000".into(),
            mcp_url: "http://127.0.0.1:41001/mcp".into(),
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
                            value: Value::Integer { value: 5 }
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
        let r = row("signup", "null", None);
        verify(&encode(&observed(&r, vec![s])).unwrap(), &r, &[]).unwrap();
    }
    #[test]
    fn orphans_unknown_records_and_unreadable_frames_close_coverage() {
        let bytes = lines(&[
            json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"nope","content":"x"}]}}),
            json!({"type":"assistant","message":{"content":[{"type":"image"},{"type":"tool_use","id":"t","name":"Bash","input":{}}]}}),
        ]);
        let s = project(&bytes, 1, claude_stream);
        assert_eq!(s.coverage.results, Component::Partial(Reason::OrphanReply));
        assert_eq!(
            s.coverage.calls,
            Component::Partial(Reason::UnknownLifecycle)
        );
        let s = project(b"{\"type\":\"assistant\"\n{not json\n", 1, claude_stream);
        assert_eq!(
            s.coverage.messages,
            Component::Partial(Reason::FormatUnknown)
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
            SourceEvent::Call {
                id: "1".into(),
                tool: "mcp__other__thing".into(),
                arguments: json!({"inbox":"eval-89abcdef-ada"}),
            },
            SourceEvent::Call {
                id: "2".into(),
                tool: "swarmail_get_email".into(),
                arguments: json!(["positional"]),
            },
            SourceEvent::Call {
                id: "3".into(),
                tool: "eval_http".into(),
                arguments: json!({"method":"GET","path":"","body":{"a":1},"n":1e300,"big":1u64<<50,"b":true,"z":null}),
            },
            SourceEvent::Result {
                id: "3".into(),
                is_error: false,
                content: json!("plain text reply naming eval-89abcdef-ada"),
            },
        ]);
        let s = p.finish();
        assert!(
            matches!(&s.events[0], Event::Call { tool: Tool::Other, arguments, .. } if arguments.is_empty())
        );
        assert!(
            matches!(&s.events[1], Event::Call { arguments, .. } if arguments[0].key == Key::Untrusted)
        );
        let Event::Result { parts, .. } = &s.events[3] else {
            panic!()
        };
        assert_eq!(
            parts,
            &vec![omitted(Omission::Prose), Part::Inbox { agent: 0 }]
        );
        let r = row("signup", "null", None);
        verify(&encode(&observed(&r, vec![s])).unwrap(), &r, &[]).unwrap();
        assert_eq!(Tool::of("mcp__swarmail__other"), Tool::Other);
        assert_eq!(Tool::of("other"), Tool::Other);
        assert_eq!(Tool::of("mcp__x"), Tool::Other);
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
        let call = |i: usize| SourceEvent::Call {
            id: i.to_string(),
            tool: "swarmail_get_email".into(),
            arguments: json!({}),
        };
        for i in 0..IN_FLIGHT_LIMIT {
            p.record(vec![call(i)]);
        }
        assert_eq!(p.session.truncation, Truncation::None);
        p.record(vec![call(IN_FLIGHT_LIMIT)]);
        assert_eq!(p.finish().truncation, Truncation::InFlightCap);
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
        let huge = Session {
            session: 0,
            coverage: Coverage::observed(),
            truncation: Truncation::None,
            events: vec![Event::Message {
                seq: 0,
                group: 0,
                parts: vec![Part::AppUrl; 40_000],
            }],
        };
        let t = fit(observed(&r, vec![huge]));
        assert!(t.sessions[0].events.is_empty());
        assert_eq!(t.sessions[0].truncation, Truncation::TrialBudget);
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
                    vec![Component::Unavailable(Reason::LaunchExceptionPending)]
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
                call(
                    1,
                    Tool::SwarmailGetEmail,
                    one(Key::Id, Value::Integer { value: 1 << 41 }),
                ),
                "integer_range",
            ),
            (
                call(
                    1,
                    Tool::SwarmailGetEmail,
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
        // The same bytes under another task's roster refuse.
        let multi = row("inbox-isolation", "null", None);
        assert_eq!(
            verify(valid.as_bytes(), &multi, &[]).unwrap_err(),
            "transcript_roster_mismatch"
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
}
