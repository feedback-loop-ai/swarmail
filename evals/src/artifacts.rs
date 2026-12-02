//! Detectable completion: metadata binds bytes and is published last.
use crate::{
    provenance::*,
    results,
    runner::TrialResult,
    state::Snapshot,
    tasks::{self, Outcome},
};
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
};
pub const PLAN_LIMIT: usize = 8 * 1024 * 1024;
pub const STATE_LIMIT: usize = 16 * 1024 * 1024;
pub const SMALL_LIMIT: usize = 64 * 1024;
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub path: String,
    pub length: u64,
    pub sha256: String,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum StateBinding {
    Present { file: Binding },
    Absent { reason: AbsentReason },
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AbsentReason {
    NotCaptured,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metadata {
    pub schema_version: u32,
    pub trial_id: String,
    pub result: Binding,
    pub state: StateBinding,
    pub diagnostics: Binding,
    /// A nested trial's usage companion (proposed 0138), committed in this
    /// same marker. Absent on every other leaf, so historical metadata keeps
    /// its exact bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Binding>,
    /// The trial's transcript companion (accepted 0143): required from
    /// metadata version 2, absent from every version-1 leaf, which keeps
    /// its exact bytes and reads as `legacy_not_recorded`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcript: Option<Binding>,
}
/// Who has authorized the transcript generation (decision 0143).
///
/// Metadata version 2 amends accepted 0063 §2, and its live capture amends
/// 0075 §4, 0083 §5 and 0137; under 0045 §8 only the operator accepts that,
/// and the operator accepted 0143 on 2026-12-02. Production is therefore
/// `Accepted`: every new leaf is version 2 with its bound transcript, and
/// every new matrix plan records [`EVIDENCE_GENERATION`]. `Pending` stays
/// as the explicit `*_under` contract the 2026-12-01 offline delivery ran
/// under (version-1 writes, version-2 evidence refused as
/// `transcript_integrity: unsupported_generation`, never grounds to spend
/// again), so its proofs keep exercising that refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Authority {
    Pending,
    Accepted,
}
/// The production authority: the operator accepted 0143 on 2026-12-02.
pub const AUTHORITY: Authority = Authority::Accepted;
/// The accepted metadata version (0063 §2): no transcript binding.
pub const METADATA_V1: u32 = 1;
/// The transcript generation's metadata version (accepted 0143): version 1
/// plus the bound transcript companion.
pub const METADATA_V2: u32 = 2;
/// The evidence generation a matrix plan created under accepted 0143
/// records (outside product identity): its leaves must carry metadata
/// version 2. A plan without one reads under its recorded contract.
pub const EVIDENCE_GENERATION: u32 = 2;
/// The refusal of evidence of the pending generation.
pub const UNSUPPORTED_GENERATION: &str = "transcript_integrity: unsupported_generation";
/// The evidence generation a plan created now records.
pub fn new_plan_generation(authority: Authority) -> Option<u32> {
    (authority == Authority::Accepted).then_some(EVIDENCE_GENERATION)
}
/// A committed leaf's transcript evidence.
#[derive(Debug, Clone, PartialEq)]
pub enum TranscriptEvidence {
    /// The bound companion, proved again at this read.
    Recorded(crate::transcript::Transcript),
    /// A version-1 leaf: committed before transcripts existed. Nothing is
    /// backfilled.
    LegacyNotRecorded,
}
pub fn generated_id(s: &str) -> bool {
    s.len() == 32
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
pub fn encode<T: Serialize>(v: &T, limit: usize) -> Result<Vec<u8>, String> {
    struct Bounded {
        bytes: Vec<u8>,
        limit: usize,
    }
    impl Write for Bounded {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if bytes.len() > self.limit.saturating_sub(self.bytes.len()) {
                return Err(std::io::Error::other("encoded size limit"));
            }
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut out = Bounded {
        bytes: Vec::new(),
        limit,
    };
    serde_json::to_writer(&mut out, v).map_err(|_| "serialization size limit")?;
    Ok(out.bytes)
}
/// Check each existing component before descending or creating a child.
pub fn ensure_root(root: &Path) -> Result<(), String> {
    let mut path = PathBuf::new();
    for c in root.components() {
        if matches!(c, std::path::Component::ParentDir) {
            return Err("parent path refused".into());
        }
        path.push(c);
        match std::fs::symlink_metadata(&path) {
            Ok(m) if m.is_dir() && !m.file_type().is_symlink() => {}
            Ok(_) => return Err("root component is not a regular directory".into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if let Err(e) = std::fs::create_dir(&path)
                    && e.kind() != std::io::ErrorKind::AlreadyExists
                {
                    return Err("directory creation failed".into());
                }
                let m = std::fs::symlink_metadata(&path).map_err(|_| "directory unavailable")?;
                if !m.is_dir() || m.file_type().is_symlink() {
                    return Err("root component is not a regular directory".into());
                }
            }
            Err(_) => return Err("root unavailable".into()),
        }
    }
    safe_root(root)
}
pub fn safe_root(root: &Path) -> Result<(), String> {
    let mut path = PathBuf::new();
    for c in root.components() {
        if matches!(c, std::path::Component::ParentDir) {
            return Err("parent path refused".into());
        }
        path.push(c);
        if std::fs::symlink_metadata(&path)
            .map_err(|_| "path unavailable")?
            .file_type()
            .is_symlink()
        {
            return Err("symlink refused".into());
        }
    }
    if !root.is_dir() {
        return Err("root not a directory".into());
    }
    Ok(())
}
/// Owner and permission bits of one directory entry, as the admission rule
/// for a symlinked ancestor sees them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ownership {
    pub(crate) uid: u32,
    pub(crate) mode: u32,
}
impl Ownership {
    fn of(m: &std::fs::Metadata) -> Self {
        use std::os::unix::fs::MetadataExt;
        Self {
            uid: m.uid(),
            mode: m.mode(),
        }
    }
    /// A group or other write bit that a sticky bit does not neutralise: in a
    /// root-owned sticky directory (`/private/tmp`) no other user can unlink
    /// or rename an entry they do not own, which is what the write-bit test
    /// stands for.
    fn replaceable(self) -> bool {
        self.mode & 0o022 != 0 && self.mode & 0o1000 == 0
    }
}
/// Whether a symlinked ancestor may be followed: the link, the directory that
/// holds it and the directory it resolves to must all be root's, and neither
/// directory may let group or other replace entries. Mode reasons come first
/// so an unprivileged test on a real filesystem reaches them.
pub(crate) fn admit_ancestor(
    link: Ownership,
    holder: Ownership,
    target: Ownership,
) -> Result<(), &'static str> {
    if holder.replaceable() {
        return Err("symlinked ancestor holder writable by group or other");
    }
    if target.replaceable() {
        return Err("symlinked ancestor target writable by group or other");
    }
    if link.uid != 0 {
        return Err("symlinked ancestor not owned by root");
    }
    if holder.uid != 0 {
        return Err("symlinked ancestor holder not owned by root");
    }
    if target.uid != 0 {
        return Err("symlinked ancestor target not owned by root");
    }
    Ok(())
}
const MAX_LINK_EXPANSIONS: usize = 40;
/// Resolve a supplied artifact or output root once, to its real path, without
/// creating anything. A symlinked ancestor is followed only when
/// `admit_ancestor` admits it (root-owned, not replaceable by group or other);
/// the root's own leaf, a `..` component and any other link refuse. Callers
/// bind the returned path and use only it afterwards; `ensure_root` and
/// `safe_root` still refuse every link they meet below it.
pub fn resolve_root(root: &Path) -> Result<PathBuf, String> {
    resolve_with(root, admit_ancestor)
}
fn resolve_with(
    root: &Path,
    admit: impl Fn(Ownership, Ownership, Ownership) -> Result<(), &'static str>,
) -> Result<PathBuf, String> {
    use std::{collections::VecDeque, ffi::OsString};
    fn names(p: &Path) -> Vec<OsString> {
        p.components().map(|c| c.as_os_str().to_owned()).collect()
    }
    // A `..` anywhere in what was supplied refuses before any link is judged.
    if root
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("parent path refused".into());
    }
    let mut queue: VecDeque<OsString> = names(root).into();
    let mut real = PathBuf::new();
    let mut expansions = 0;
    while let Some(name) = queue.pop_front() {
        if name == ".." {
            return Err("parent path refused".into());
        }
        if name == "." && !real.as_os_str().is_empty() {
            continue;
        }
        // An absolute name resets `real` to the root, as `push` does.
        let next = real.join(&name);
        match std::fs::symlink_metadata(&next) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => real = next,
            Err(_) => return Err("root unavailable".into()),
            Ok(m) if m.file_type().is_symlink() => {
                if queue.is_empty() {
                    return Err("symlink refused".into());
                }
                let holder_path = if real.as_os_str().is_empty() {
                    Path::new(".")
                } else {
                    real.as_path()
                };
                let holder = Ownership::of(
                    &std::fs::symlink_metadata(holder_path).map_err(|_| "root unavailable")?,
                );
                if holder.replaceable() {
                    return Err("symlinked ancestor holder writable by group or other".into());
                }
                let target = std::fs::metadata(&next)
                    .map_err(|_| "symlinked ancestor target unavailable")?;
                if !target.is_dir() {
                    return Err("symlinked ancestor target not a directory".into());
                }
                admit(Ownership::of(&m), holder, Ownership::of(&target))?;
                expansions += 1;
                if expansions > MAX_LINK_EXPANSIONS {
                    return Err("symlink loop refused".into());
                }
                let to = std::fs::read_link(&next)
                    .map_err(|_| "symlinked ancestor target unavailable")?;
                // The link is replaced by its target's components, each of
                // which re-enters this walk and is checked by the same rule.
                for n in names(&to).into_iter().rev() {
                    queue.push_front(n);
                }
            }
            Ok(m) if m.is_dir() => real = next,
            Ok(_) => return Err("root component is not a regular directory".into()),
        }
    }
    Ok(real)
}
pub fn read_file(root: &Path, name: &str, limit: usize) -> Result<Vec<u8>, String> {
    safe_root(root)?;
    if name.contains('/') || matches!(name, "." | "..") {
        return Err("invalid fixed filename".into());
    }
    use std::os::unix::fs::OpenOptionsExt;
    let path = root.join(name);
    if std::fs::symlink_metadata(&path)
        .map_err(|_| "file missing")?
        .file_type()
        .is_symlink()
    {
        return Err("symlink refused".into());
    }
    let mut f = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|_| "file unavailable")?;
    let meta = f.metadata().map_err(|_| "file metadata")?;
    if !meta.is_file() || meta.len() > limit as u64 {
        return Err("file type/size refused".into());
    }
    let mut bytes = Vec::new();
    (&mut f)
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "file read failed")?;
    if bytes.len() > limit {
        return Err("file grew beyond limit".into());
    }
    Ok(bytes)
}
pub fn publish(root: &Path, name: &str, bytes: &[u8]) -> Result<Binding, String> {
    safe_root(root)?;
    crate::runner::write_artifact_with(root, name, bytes, |f, b| f.write_all(b))?;
    Ok(Binding {
        path: name.into(),
        length: bytes.len() as u64,
        sha256: sha256(bytes),
    })
}
/// Retain a trial leaf under the production authority: metadata version 2
/// binding the transcript companion (accepted 0143). The candidate, when
/// the runner observed one, is budgeted and proved first; with none the
/// row's unobserved record is committed.
pub fn retain_trial(
    root: &Path,
    row: &TrialResult,
    snap: Option<&Snapshot>,
    usage: Option<&crate::usage::Companion>,
    transcript: Option<&crate::transcript::Transcript>,
) -> Result<(), String> {
    retain_with(root, row, snap, usage, transcript, AUTHORITY, publish)
}
/// [`retain_trial`] under an explicit authority, with an optional observed
/// transcript candidate. Under `Accepted` the leaf is version 2: the
/// candidate is budgeted and proved against the row before retention; a
/// candidate the proof refuses is discarded and a verified `proof_failed`
/// record is committed in its place, never the unsafe bytes; with no
/// candidate the row's unobserved record is committed. Under `Pending` the
/// leaf is version 1 and a candidate is refused.
pub fn retain_trial_under(
    root: &Path,
    row: &TrialResult,
    snap: Option<&Snapshot>,
    usage: Option<&crate::usage::Companion>,
    transcript: Option<&crate::transcript::Transcript>,
    authority: Authority,
) -> Result<(), String> {
    retain_with(root, row, snap, usage, transcript, authority, publish)
}
/// The exact transcript bytes a leaf commits for `row`: the budgeted
/// candidate if it proves, else the row's `proof_failed` record; with no
/// candidate, the row's unobserved record.
fn transcript_bytes(
    row: &TrialResult,
    candidate: Option<&crate::transcript::Transcript>,
) -> Result<Vec<u8>, String> {
    use crate::transcript as t;
    let proved = |c: t::Transcript| {
        t::encode(&t::fit(c)).and_then(|bytes| t::verify(&bytes, row, &[]).map(|_| bytes))
    };
    // A refused proof prints only its fixed label, never document bytes.
    match candidate {
        Some(c) => proved(c.clone()).or_else(|_| {
            eprintln!("swarmail-evals: transcript_proof_failed");
            proved(t::proof_failed(row))
        }),
        None => proved(t::unobserved(row)),
    }
    .map_err(|_| "transcript_unprovable".into())
}
/// Whether a row needs a companion: a scored row of a nested profile.
fn needs_usage(row: &TrialResult) -> bool {
    row.outcome != Outcome::HarnessError && crate::usage::nested_profile(row).is_some()
}
fn retain_with(
    root: &Path,
    row: &TrialResult,
    snap: Option<&Snapshot>,
    usage: Option<&crate::usage::Companion>,
    transcript: Option<&crate::transcript::Transcript>,
    authority: Authority,
    mut publish: impl FnMut(&Path, &str, &[u8]) -> Result<Binding, String>,
) -> Result<(), String> {
    if authority == Authority::Pending && transcript.is_some() {
        return Err("transcript authority pending".into());
    }
    if !generated_id(&row.trial_id) {
        return Err("invalid generated identity".into());
    }
    ensure_root(root)?;
    let out = crate::runner::create_private_artifact_dir(root, &row.trial_id)?;
    row.validate().map_err(|e| {
        if e.starts_with("schema_version ") {
            "result-version mismatch"
        } else {
            "invalid result"
        }
    })?;
    if let Some(s) = snap {
        crate::state::validate_publication(s)?;
        if s.trial_id != row.trial_id || row.task.as_deref() != Some(&s.task) {
            return Err("snapshot association mismatch".into());
        }
        tasks::validate_snapshot_structure(
            &tasks::find(&s.task).ok_or("unknown snapshot task")?,
            s,
        )
        .map_err(|_| "invalid snapshot structure")?;
    } else if row.outcome != Outcome::HarnessError {
        return Err("business result requires state".into());
    }
    match usage {
        Some(u) => u.validate(row)?,
        None if needs_usage(row) => return Err("usage companion missing".into()),
        None => {}
    }
    let transcript = match authority {
        Authority::Accepted => Some(transcript_bytes(row, transcript)?),
        Authority::Pending => None,
    };
    let result = publish(&out, "result.json", &encode(row, SMALL_LIMIT - 1)?)?;
    let state = match snap {
        Some(s) => StateBinding::Present {
            file: publish(&out, "state.json", &encode(s, STATE_LIMIT)?)?,
        },
        None => StateBinding::Absent {
            reason: AbsentReason::NotCaptured,
        },
    };
    // No child logs, arbitrary errors, paths, prompt data or panic text.
    let diagnostics = publish(
        &out,
        "diagnostics.log",
        if row.outcome == Outcome::HarnessError {
            b"harness_error\n"
        } else {
            b"trial_finished\n"
        },
    )?;
    // The companion is published after cleanup, before the one marker that
    // commits the leaf: a crash before the marker leaves no committed score.
    let usage = match usage {
        Some(u) => Some(publish(
            &out,
            crate::usage::COMPANION_FILE,
            &encode(u, SMALL_LIMIT)?,
        )?),
        None => None,
    };
    // The transcript, proved above, is the last companion before the marker.
    let transcript = match transcript {
        Some(bytes) => Some(publish(&out, crate::transcript::FILE, &bytes)?),
        None => None,
    };
    let meta = Metadata {
        schema_version: if transcript.is_some() {
            METADATA_V2
        } else {
            METADATA_V1
        },
        trial_id: row.trial_id.clone(),
        result,
        state,
        diagnostics,
        usage,
        transcript,
    };
    publish(&out, "metadata.json", &encode(&meta, SMALL_LIMIT)?)?;
    Ok(())
}
fn bound(root: &Path, b: &Binding, name: &str, limit: usize) -> Result<Vec<u8>, String> {
    if b.path != name || b.length > limit as u64 || !is_hash(&b.sha256) {
        return Err("invalid binding".into());
    }
    let bytes = read_file(root, name, limit)?;
    if bytes.len() as u64 != b.length || sha256(&bytes) != b.sha256 {
        return Err("byte binding mismatch".into());
    }
    Ok(bytes)
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlannedCell {
    pub trial_id: String,
    pub task: String,
    pub agent: String,
    pub fixture: FixtureInputs,
    pub coordinates: MatrixCoordinates,
    pub deadline_ms: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixPlan {
    pub schema_version: u32,
    pub matrix_id: String,
    pub master: FixtureInputs,
    #[serde(deserialize_with = "crate::provenance::cells")]
    pub tasks: Vec<String>,
    #[serde(deserialize_with = "crate::provenance::cells")]
    pub agents: Vec<String>,
    pub repetitions: u32,
    #[serde(deserialize_with = "crate::provenance::cells")]
    pub cells: Vec<PlannedCell>,
    /// A paid-baseline attempt's place in its run (proposed 0137): its one
    /// task and model by their run indices and the nominal repetitions its
    /// cells stand for, so each cell's coordinates and seed are its planned
    /// slot's. Absent for every other matrix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nominal: Option<Nominal>,
    /// The evidence generation its leaves must carry (accepted 0143):
    /// [`EVIDENCE_GENERATION`] on every plan created since the operator
    /// accepted 0143 (2026-12-02), absent on every earlier plan, whose
    /// leaves read under their recorded contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_generation: Option<u32>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Nominal {
    pub task_index: u64,
    pub agent_index: u64,
    pub repetitions: Vec<u32>,
}
impl Nominal {
    /// The coordinates of local cell `(ti, ai, ri)`: the run's for a nominal
    /// attempt, the matrix's own otherwise.
    pub fn coordinates(
        nominal: Option<&Self>,
        matrix_id: &str,
        master_seed: &str,
        (ti, ai, ri): (usize, usize, usize),
    ) -> MatrixCoordinates {
        let (task_index, agent_index, repetition_index) = match nominal {
            Some(n) => (n.task_index, n.agent_index, u64::from(n.repetitions[ri])),
            None => (ti as u64, ai as u64, ri as u64),
        };
        MatrixCoordinates {
            matrix_id: matrix_id.into(),
            master_seed: master_seed.into(),
            task_index,
            agent_index,
            repetition_index,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixIndex {
    pub schema_version: u32,
    pub matrix_id: String,
    pub plan: Binding,
    #[serde(deserialize_with = "crate::provenance::cells")]
    pub metadata: Vec<Binding>,
}

#[derive(Debug)]
pub struct ValidatedTrial {
    pub row: TrialResult,
    pub state: Option<Snapshot>,
    /// A nested trial's committed usage companion.
    pub usage: Option<crate::usage::Companion>,
    /// The leaf's transcript evidence, proved against its row at this read.
    pub transcript: TranscriptEvidence,
}
pub fn trial(root: &Path) -> Result<ValidatedTrial, String> {
    trial_under(root, AUTHORITY)
}
/// [`trial`] under an explicit authority: under `Pending`, a version-2
/// marker refuses as [`UNSUPPORTED_GENERATION`] before anything else of
/// the leaf is trusted.
pub fn trial_under(root: &Path, authority: Authority) -> Result<ValidatedTrial, String> {
    let meta: Metadata = decode(&read_file(root, "metadata.json", SMALL_LIMIT)?)
        .map_err(|_| "invalid metadata schema")?;
    if meta.schema_version == METADATA_V2 && authority == Authority::Pending {
        return Err(UNSUPPORTED_GENERATION.into());
    }
    if !matches!(meta.schema_version, METADATA_V1 | METADATA_V2) || !generated_id(&meta.trial_id) {
        return Err("metadata version/identity".into());
    }
    let record =
        results::read(&bound(root, &meta.result, "result.json", SMALL_LIMIT)?).map_err(|e| {
            if e.starts_with("schema_version ") {
                "result-version mismatch"
            } else {
                "invalid result"
            }
        })?;
    let row = record;
    if meta.trial_id != row.trial_id {
        return Err("result/metadata identity mismatch".into());
    }
    if row.provenance.task.catalogue_sha256 != catalogue_hash() {
        return Err("incompatible catalogue".into());
    }
    match (&row.task, &row.provenance.task.definition_sha256) {
        (Some(id), Availability::Present { value, .. }) if Some(value.clone()) == task_hash(id) => {
        }
        (
            _,
            Availability::Unavailable {
                reason: Reason::RequestInvalid,
            },
        ) if row.outcome == Outcome::HarnessError => {}
        _ => return Err("task definition mismatch".into()),
    }
    let state = match &meta.state {
        StateBinding::Present { file } => {
            let s: Snapshot = strict_snapshot(&bound(root, file, "state.json", STATE_LIMIT)?)
                .map_err(|_| "invalid snapshot")?;
            if s.trial_id != row.trial_id || row.task.as_deref() != Some(s.task.as_str()) {
                return Err("snapshot identity mismatch".into());
            }
            let task = tasks::find(&s.task).ok_or("unknown snapshot task")?;
            tasks::validate_snapshot_structure(&task, &s)
                .map_err(|_| "invalid snapshot structure")?;
            Some(s)
        }
        StateBinding::Absent { .. } => {
            if row.outcome != Outcome::HarnessError {
                return Err("missing state on business result".into());
            }
            None
        }
    };
    bound(root, &meta.diagnostics, "diagnostics.log", SMALL_LIMIT)?;
    let usage = match &meta.usage {
        Some(b) => {
            let u: crate::usage::Companion =
                decode(&bound(root, b, crate::usage::COMPANION_FILE, SMALL_LIMIT)?)
                    .map_err(|_| "invalid usage companion")?;
            u.validate(&row)?;
            Some(u)
        }
        None => {
            // An unbound companion is an orphan; a scored nested row needs one.
            if std::fs::symlink_metadata(root.join(crate::usage::COMPANION_FILE)).is_ok() {
                return Err("orphan usage companion".into());
            }
            if needs_usage(&row) {
                return Err("usage companion missing".into());
            }
            None
        }
    };
    let transcript = match (&meta.transcript, meta.schema_version) {
        (Some(b), METADATA_V2) => {
            // Every refusal of the companion, from its open to its content,
            // is one finite `transcript_integrity` reason.
            let bytes = bound(
                root,
                b,
                crate::transcript::FILE,
                crate::transcript::TRIAL_LIMIT,
            )
            .map_err(|e| format!("transcript_integrity: {}", integrity_reason(&e)))?;
            TranscriptEvidence::Recorded(
                crate::transcript::verify(&bytes, &row, &[])
                    .map_err(|e| format!("transcript_integrity: {e}"))?,
            )
        }
        (None, METADATA_V2) => return Err("transcript_integrity: missing".into()),
        (Some(_), _) => return Err("transcript_integrity: unexpected binding".into()),
        (None, _) => {
            // A version-1 leaf never held one: a transcript beside it is an
            // orphan, never legacy evidence.
            if std::fs::symlink_metadata(root.join(crate::transcript::FILE)).is_ok() {
                return Err("transcript_integrity: orphan".into());
            }
            TranscriptEvidence::LegacyNotRecorded
        }
    };
    Ok(ValidatedTrial {
        row,
        state,
        usage,
        transcript,
    })
}
/// The finite reason a bound companion read refuses for.
fn integrity_reason(e: &str) -> &'static str {
    match e {
        "file missing" => "file_missing",
        "symlink refused" => "symlink",
        "byte binding mismatch" => "binding_mismatch",
        "invalid binding" => "invalid_binding",
        "file type/size refused" => "file_type_or_size",
        _ => "unreadable",
    }
}
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum BusinessReplay {
    Scored { verdict: tasks::Verdict },
    Unscorable { reason: &'static str },
}
#[derive(Debug, Clone, Serialize)]
pub struct ReplayRow {
    pub schema_version: u32,
    pub trial_id: String,
    pub coordinates: Option<MatrixCoordinates>,
    pub original_result: TrialResult,
    pub business_replay: BusinessReplay,
}
impl ValidatedTrial {
    pub fn replay(self) -> ReplayRow {
        let verdict = self
            .row
            .task
            .as_deref()
            .and_then(tasks::find)
            .zip(self.state.as_ref())
            .and_then(|(t, s)| tasks::score(&t, s).ok());
        let business_replay = match verdict {
            Some(verdict) => BusinessReplay::Scored { verdict },
            None => BusinessReplay::Unscorable {
                reason: if self.state.is_none() {
                    "state_absent"
                } else {
                    "state_ineligible"
                },
            },
        };
        ReplayRow {
            schema_version: 1,
            trial_id: self.row.trial_id.clone(),
            coordinates: self.row.provenance.matrix.clone(),
            original_result: self.row,
            business_replay,
        }
    }
}

pub fn validate_plan(plan: &MatrixPlan) -> Result<(), String> {
    validate_plan_under(plan, AUTHORITY)
}
/// [`validate_plan`] under an explicit authority: under `Pending` a plan
/// that records an evidence generation refuses as
/// [`UNSUPPORTED_GENERATION`].
pub fn validate_plan_under(plan: &MatrixPlan, authority: Authority) -> Result<(), String> {
    if plan.evidence_generation.is_some() && authority == Authority::Pending {
        return Err(UNSUPPORTED_GENERATION.into());
    }
    plan.master.validate()?;
    let count = plan
        .tasks
        .len()
        .checked_mul(plan.agents.len())
        .and_then(|n| n.checked_mul(plan.repetitions as usize))
        .ok_or("product overflow")?;
    if plan.schema_version != 1
        || !generated_id(&plan.matrix_id)
        || plan.tasks.is_empty()
        || plan.agents.is_empty()
        || plan.repetitions == 0
        || plan
            .evidence_generation
            .is_some_and(|g| g != EVIDENCE_GENERATION)
        || count > 4096
        || count != plan.cells.len()
        || plan.nominal.as_ref().is_some_and(|n| {
            plan.tasks.len() != 1
                || plan.agents.len() != 1
                || n.repetitions.len() != plan.repetitions as usize
                || n.repetitions.windows(2).any(|w| w[0] >= w[1])
        })
    {
        return Err("invalid matrix dimensions/version".into());
    }
    let mut labels = std::collections::HashSet::new();
    for label in &plan.agents {
        if label.is_empty() || label.len() > 1024 || !labels.insert(label) {
            return Err("invalid agent labels".into());
        }
    }
    let mut ids = std::collections::HashSet::new();
    for (i, c) in plan.cells.iter().enumerate() {
        let ti = i / (plan.agents.len() * plan.repetitions as usize);
        let ai = (i / plan.repetitions as usize) % plan.agents.len();
        let ri = i % plan.repetitions as usize;
        let expected = Nominal::coordinates(
            plan.nominal.as_ref(),
            &plan.matrix_id,
            &plan.master.seed,
            (ti, ai, ri),
        );
        if c.task != plan.tasks[ti]
            || tasks::find(&c.task).is_none()
            || c.agent != plan.agents[ai]
            || c.coordinates != expected
            || c.fixture.seed != expected.cell_seed(&c.task, &c.agent)?
            || c.fixture.fixture_time != plan.master.fixture_time
            || !generated_id(&c.trial_id)
            || !ids.insert(&c.trial_id)
            || c.deadline_ms == 0
            || c.deadline_ms > tasks::MAX_DEADLINE_MS
        {
            return Err("invalid cell identity/inputs/order".into());
        }
        c.fixture.validate()?;
    }
    Ok(())
}
/// A leaf without a transcript under a plan that requires one is a
/// downgrade: the binding was stripped, refused by name.
pub fn downgrade(plan: &MatrixPlan, v: &ValidatedTrial) -> Result<(), String> {
    if plan.evidence_generation.is_some() && v.transcript == TranscriptEvidence::LegacyNotRecorded {
        return Err("transcript_integrity: downgraded leaf".into());
    }
    Ok(())
}
/// Accepted 0143: neither a verified `proof_failed` record nor an old
/// format supplies paid retry authority, unscored slots included. A paid
/// ledger asks this of every unscored leaf before the slot may stay
/// outstanding, and refuses by name. A legacy leaf still reads under its
/// original contract for report, replay and check; only the retry is refused.
pub fn retry_authority(v: &ValidatedTrial) -> Result<(), String> {
    match &v.transcript {
        TranscriptEvidence::Recorded(t) if t.failed_proof() => {
            Err("transcript_proof_failed: an unscored slot holds no retry authority".into())
        }
        TranscriptEvidence::LegacyNotRecorded => Err(
            "transcript_legacy_not_recorded: an unscored legacy slot holds no retry authority"
                .into(),
        ),
        TranscriptEvidence::Recorded(_) => Ok(()),
    }
}
pub fn matches_cell(row: &TrialResult, c: &PlannedCell) -> Result<(), String> {
    row.validate().map_err(|e| {
        if e.starts_with("schema_version ") {
            "result-version mismatch"
        } else {
            "invalid result"
        }
    })?;
    if row.trial_id != c.trial_id
        || row.task.as_deref() != Some(&c.task)
        || row.agent.as_deref() != Some(&c.agent)
        || row.provenance.fixture != c.fixture
        || row.provenance.matrix.as_ref() != Some(&c.coordinates)
        || row.provenance.limits.agent_deadline_ms
            != Availability::present(c.deadline_ms, Source::ResolvedInput)
    {
        return Err("wrong cell result".into());
    }
    Ok(())
}
pub fn matrix(root: &Path) -> Result<Vec<ReplayRow>, String> {
    Ok(matrix_trials(root, AUTHORITY)?
        .into_iter()
        .map(ValidatedTrial::replay)
        .collect())
}
/// Every committed leaf of a matrix, in plan order, validated in one walk
/// of the bound plan bytes: the index, its bound plan, each leaf's bound
/// marker, its cell, its generation and its usage owner.
pub fn matrix_trials(root: &Path, authority: Authority) -> Result<Vec<ValidatedTrial>, String> {
    let index: MatrixIndex =
        decode(&read_file(root, "matrix.json", PLAN_LIMIT)?).map_err(|_| "invalid matrix index")?;
    let plan: MatrixPlan = decode(&bound(root, &index.plan, "matrix-plan.json", PLAN_LIMIT)?)
        .map_err(|_| "invalid matrix plan")?;
    validate_plan_under(&plan, authority)?;
    if index.schema_version != 1
        || index.matrix_id != plan.matrix_id
        || index.metadata.len() != plan.cells.len()
    {
        return Err("invalid index dimensions/identity".into());
    }
    let trials = root.join("trials");
    safe_root(&trials)?;
    let mut out = Vec::new();
    let mut owners = UsageOwners::default();
    for (c, b) in plan.cells.iter().zip(&index.metadata) {
        if b.path != format!("trials/{}/metadata.json", c.trial_id) {
            return Err("invalid metadata path".into());
        }
        let trial_root = trials.join(&c.trial_id);
        let mut relative = b.clone();
        relative.path = "metadata.json".into();
        bound(&trial_root, &relative, "metadata.json", SMALL_LIMIT)?;
        let v = trial_under(&trial_root, authority)?;
        matches_cell(&v.row, c)?;
        downgrade(&plan, &v)?;
        owners.claim(v.usage.as_ref())?;
        out.push(v);
    }
    Ok(out)
}
/// The driver attempts the committed companions of one read own: a session
/// attempt claimed by two leaves is a duplicate owner, refused.
#[derive(Default)]
pub struct UsageOwners(std::collections::BTreeSet<String>);
impl UsageOwners {
    pub fn claim(&mut self, usage: Option<&crate::usage::Companion>) -> Result<(), String> {
        for attempt in usage.into_iter().flat_map(|u| u.attempts()) {
            if !self.0.insert(attempt.to_string()) {
                return Err("duplicate usage owner".into());
            }
        }
        Ok(())
    }
}
/// The committed usage companions of a report's nested rows, read from the
/// retained leaves under `root` (a trial, matrix or baseline artifact root,
/// searched to a fixed depth without following links). Every scored nested
/// row must resolve to exactly one committed leaf whose row is the supplied
/// one and whose companion validates; a missing, mismatched or
/// duplicate-owner companion refuses the report, never a journal fill.
pub fn companions(root: &Path, rows: &[TrialResult]) -> Result<crate::usage::Companions, String> {
    let wanted: std::collections::BTreeSet<&str> = rows
        .iter()
        .filter(|r| crate::usage::nested_profile(r).is_some())
        .map(|r| r.trial_id.as_str())
        .collect();
    let mut leaves = std::collections::BTreeMap::new();
    let mut stack = vec![(resolve_root(root)?, 0usize)];
    let mut visited = 0usize;
    while let Some((dir, depth)) = stack.pop() {
        for entry in std::fs::read_dir(&dir).map_err(|_| "usage root unreadable")? {
            visited += 1;
            if visited > 1_000_000 {
                return Err("usage root too large".into());
            }
            let entry = entry.map_err(|_| "usage root unreadable")?;
            if !entry.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let name = entry.file_name();
            match name.to_str() {
                Some(id) if wanted.contains(id) => {
                    if leaves.insert(id.to_string(), entry.path()).is_some() {
                        return Err("duplicate usage owner".into());
                    }
                }
                _ if depth < 4 => stack.push((entry.path(), depth + 1)),
                _ => {}
            }
        }
    }
    let mut owners = UsageOwners::default();
    let mut out = crate::usage::Companions::new();
    for row in rows {
        let Some(leaf) = leaves.get(&row.trial_id) else {
            if needs_usage(row) {
                return Err("usage companion missing".into());
            }
            continue;
        };
        let v = trial(leaf)?;
        if v.row != *row {
            return Err("usage row mismatch".into());
        }
        owners.claim(v.usage.as_ref())?;
        if let Some(u) = v.usage {
            out.insert(row.trial_id.clone(), u);
        }
    }
    Ok(out)
}
pub fn metadata_binding(root: &Path, id: &str) -> Result<Binding, String> {
    if !generated_id(id) {
        return Err("invalid identity".into());
    }
    let bytes = read_file(&root.join("trials").join(id), "metadata.json", SMALL_LIMIT)?;
    Ok(Binding {
        path: format!("trials/{id}/metadata.json"),
        length: bytes.len() as u64,
        sha256: sha256(&bytes),
    })
}
pub fn replay_exit(rows: &[ReplayRow]) -> i32 {
    if rows.iter().any(|r|matches!(r.business_replay,BusinessReplay::Unscorable{..})) {2}
    else if rows.iter().any(|r|matches!(&r.business_replay,BusinessReplay::Scored{verdict} if verdict.outcome!=Outcome::Pass)) {1}
    else {0}
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A temporary artifact root by its real path. These tests name real
    /// paths directly so they do not depend on the symlinked-ancestor rule
    /// they are not about (macOS's temporary directory lives under /var, a
    /// symlink to /private/var); below the root every link still refuses.
    /// It is also made 0700: `tempdir` follows the umask, and a link held in a
    /// group-writable directory would refuse for the holder's mode before the
    /// reason the test is about.
    fn artifact_root(dir: &tempfile::TempDir) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::canonicalize(dir.path()).unwrap()
    }
    #[test]
    fn every_publication_stage_refuses_without_a_completion_marker() {
        let req = crate::runner::TrialRequest {
            task: Some("signup".into()),
            agent: Some("null".into()),
            ..Default::default()
        };
        let row = crate::runner::refused_row(&req, &"0".repeat(32));
        let snap = Snapshot {
            schema_version: crate::state::SNAPSHOT_SCHEMA,
            trial_id: row.trial_id.clone(),
            task: "signup".into(),
            frozen: true,
            identities: vec![crate::state::IdentityState {
                identity: "a@example.test".into(),
                inbox: "a".into(),
                role: crate::state::Role::Agent,
                facts: Default::default(),
            }],
            deliveries: vec![],
            events: vec![],
        };
        // The transcript stage exists only under the accepted generation,
        // production's authority; a pending authority never publishes one.
        let stages = |a: Authority| {
            [
                "result.json",
                "state.json",
                "diagnostics.log",
                crate::transcript::FILE,
                "metadata.json",
            ]
            .into_iter()
            .filter(move |s| a == Authority::Accepted || *s != crate::transcript::FILE)
            .map(move |s| (a, s))
        };
        for (authority, stage) in stages(Authority::Pending).chain(stages(Authority::Accepted)) {
            let dir = tempfile::tempdir().unwrap();
            let root = artifact_root(&dir);
            let mut injected = false;
            let mut seen = Vec::new();
            let r = retain_with(
                &root,
                &row,
                Some(&snap),
                None,
                None,
                authority,
                |root, name, bytes| {
                    seen.push(name.to_string());
                    if name == stage {
                        injected = true;
                        return Err("injected write failure".into());
                    }
                    publish(root, name, bytes)
                },
            );
            if authority == Authority::Pending {
                assert!(!seen.iter().any(|n| n == crate::transcript::FILE));
            }
            assert!(r.is_err());
            assert!(injected, "{stage} injection was not reached");
            assert_eq!(r.unwrap_err(), "injected write failure");
            assert!(!root.join(&row.trial_id).join("metadata.json").exists());
        }
        // A nested leaf adds the usage companion, published after cleanup
        // and before the marker: a failure at it, or at the marker after
        // it, leaves no committed leaf.
        let nested = crate::runner::TrialRequest {
            task: Some("signup".into()),
            agent: Some("claude-nested".into()),
            argv: vec!["/bin/agent".into()],
            agent_model: Some("claude-sonnet-5-5".into()),
            wrapper_profile: Some(crate::provenance::WrapperProfile::Claude2_1_329ViaBrokkr),
            ..Default::default()
        };
        let row = crate::runner::refused_row(&nested, &"1".repeat(32));
        let usage = crate::usage::Companion::new(
            &row,
            vec![crate::usage::Session {
                agent: 0,
                attempt_id: "attempt-1".into(),
                disposition: "completed".into(),
                facts: crate::usage::Facts::unavailable(crate::usage::Reason::NoSessionFinal),
            }],
        )
        .expect("a nested row has a companion");
        for (authority, stage) in [
            (Authority::Pending, crate::usage::COMPANION_FILE),
            (Authority::Pending, "metadata.json"),
            (Authority::Accepted, crate::usage::COMPANION_FILE),
            (Authority::Accepted, crate::transcript::FILE),
            (Authority::Accepted, "metadata.json"),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let root = artifact_root(&dir);
            let mut seen = Vec::new();
            let r = retain_with(
                &root,
                &row,
                None,
                Some(&usage),
                None,
                authority,
                |root, name, bytes| {
                    seen.push(name.to_string());
                    if name == stage {
                        return Err("injected write failure".into());
                    }
                    publish(root, name, bytes)
                },
            );
            assert_eq!(r.unwrap_err(), "injected write failure");
            assert!(
                seen.iter().any(|n| n == crate::usage::COMPANION_FILE),
                "{seen:?}"
            );
            assert!(!root.join(&row.trial_id).join("metadata.json").exists());
            assert!(trial_under(&root.join(&row.trial_id), authority).is_err());
        }
        let dir = tempfile::tempdir().unwrap();
        let root = artifact_root(&dir);
        retain_trial(&root, &row, None, Some(&usage), None).unwrap();
        assert_eq!(trial(&root.join(&row.trial_id)).unwrap().usage, Some(usage));
    }
    fn transcript_row(id: char) -> TrialResult {
        let req = crate::runner::TrialRequest {
            task: Some("signup".into()),
            agent: Some("null".into()),
            ..Default::default()
        };
        crate::runner::refused_row(&req, &id.to_string().repeat(32))
    }
    #[test]
    fn production_writes_version_two_and_the_pending_contract_still_refuses() {
        use crate::transcript as t;
        // The operator accepted 0143 on 2026-12-02.
        assert_eq!(AUTHORITY, Authority::Accepted);
        assert_eq!(new_plan_generation(AUTHORITY), Some(EVIDENCE_GENERATION));
        assert_eq!(new_plan_generation(Authority::Pending), None);
        let row = transcript_row('2');
        let dir = tempfile::tempdir().unwrap();
        let root = artifact_root(&dir);
        retain_trial(&root, &row, None, None, None).unwrap();
        let leaf = root.join(&row.trial_id);
        let meta: Metadata = decode(&std::fs::read(leaf.join("metadata.json")).unwrap()).unwrap();
        assert_eq!(meta.schema_version, METADATA_V2);
        assert_eq!(meta.transcript.as_ref().unwrap().path, t::FILE);
        let v = trial(&leaf).unwrap();
        assert_eq!(
            v.transcript,
            TranscriptEvidence::Recorded(t::unobserved(&row))
        );
        // An unavailable-only record is retained but never exported.
        assert_eq!(
            export_transcript(&leaf).unwrap_err(),
            "transcript_unavailable"
        );
        // The pending contract the offline delivery ran under still refuses
        // that generation by name, and writes the version-1 leaf.
        assert_eq!(
            trial_under(&leaf, Authority::Pending).unwrap_err(),
            UNSUPPORTED_GENERATION
        );
        let candidate = t::unobserved(&row);
        assert!(
            retain_trial_under(
                &root,
                &transcript_row('3'),
                None,
                None,
                Some(&candidate),
                Authority::Pending
            )
            .is_err()
        );
        assert!(!root.join("3".repeat(32)).exists());
        // A version-1 leaf (written before acceptance) reads under its
        // original contract as `legacy_not_recorded`, never backfilled.
        let v1 = transcript_row('4');
        retain_trial_under(&root, &v1, None, None, None, Authority::Pending).unwrap();
        let legacy = root.join(&v1.trial_id);
        let meta: Metadata = decode(&std::fs::read(legacy.join("metadata.json")).unwrap()).unwrap();
        assert_eq!(meta.schema_version, METADATA_V1);
        assert!(!legacy.join(t::FILE).exists());
        assert_eq!(
            trial(&legacy).unwrap().transcript,
            TranscriptEvidence::LegacyNotRecorded
        );
        assert_eq!(
            export_transcript(&legacy).unwrap_err(),
            "legacy_not_recorded"
        );
        let mut plan = MatrixPlan {
            schema_version: 1,
            matrix_id: "3".repeat(32),
            master: row.provenance.fixture.clone(),
            tasks: vec![],
            agents: vec![],
            repetitions: 1,
            cells: vec![],
            nominal: None,
            evidence_generation: Some(EVIDENCE_GENERATION),
        };
        assert_eq!(
            validate_plan_under(&plan, Authority::Pending).unwrap_err(),
            UNSUPPORTED_GENERATION
        );
        assert_ne!(validate_plan(&plan).unwrap_err(), UNSUPPORTED_GENERATION);
        plan.evidence_generation = None;
        assert_ne!(validate_plan(&plan).unwrap_err(), UNSUPPORTED_GENERATION);
    }
    #[test]
    fn version_two_commits_before_the_marker_and_refuses_integrity_faults() {
        use crate::transcript as t;
        let accepted = Authority::Accepted;
        let row = transcript_row('2');
        let dir = tempfile::tempdir().unwrap();
        let root = artifact_root(&dir);
        retain_trial_under(&root, &row, None, None, None, accepted).unwrap();
        let leaf = root.join(&row.trial_id);
        let v = trial_under(&leaf, accepted).unwrap();
        assert_eq!(
            v.transcript,
            TranscriptEvidence::Recorded(t::unobserved(&row))
        );
        let meta: Metadata = decode(&std::fs::read(leaf.join("metadata.json")).unwrap()).unwrap();
        assert_eq!(meta.schema_version, METADATA_V2);
        // Unavailable-only evidence verifies but is never published.
        assert_eq!(
            export_transcript_under(&leaf, accepted).unwrap_err(),
            "transcript_unavailable"
        );
        let rewrite = |meta: &Metadata| {
            std::fs::write(
                leaf.join("metadata.json"),
                encode(meta, SMALL_LIMIT).unwrap(),
            )
            .unwrap()
        };
        let read = || trial_under(&leaf, accepted).unwrap_err();
        let committed = std::fs::read(leaf.join(t::FILE)).unwrap();
        // Byte faults on the companion: each one finite reason.
        std::fs::write(leaf.join(t::FILE), b"{}").unwrap();
        assert_eq!(read(), "transcript_integrity: binding_mismatch");
        std::fs::remove_file(leaf.join(t::FILE)).unwrap();
        assert_eq!(read(), "transcript_integrity: file_missing");
        std::os::unix::fs::symlink(leaf.join("result.json"), leaf.join(t::FILE)).unwrap();
        assert_eq!(read(), "transcript_integrity: symlink");
        std::fs::remove_file(leaf.join(t::FILE)).unwrap();
        std::fs::create_dir(leaf.join(t::FILE)).unwrap();
        assert_eq!(read(), "transcript_integrity: file_type_or_size");
        std::fs::remove_dir(leaf.join(t::FILE)).unwrap();
        std::fs::write(leaf.join(t::FILE), &committed).unwrap();
        let mut m = meta.clone();
        m.transcript.as_mut().unwrap().path = "result.json".into();
        rewrite(&m);
        assert_eq!(read(), "transcript_integrity: invalid_binding");
        // A swapped companion (another trial's, rebound) refuses on content.
        let other = transcript_row('5');
        let swapped = t::encode(&t::unobserved(&other)).unwrap();
        std::fs::write(leaf.join(t::FILE), &swapped).unwrap();
        let mut m = meta.clone();
        let b = m.transcript.as_mut().unwrap();
        b.length = swapped.len() as u64;
        b.sha256 = sha256(&swapped);
        rewrite(&m);
        assert_eq!(read(), "transcript_integrity: transcript_identity_mismatch");
        std::fs::write(leaf.join(t::FILE), &committed).unwrap();
        // A version-2 marker without its binding, a version-1 marker with
        // one, and a version-1 marker beside an orphan file all refuse.
        let mut m = meta.clone();
        m.transcript = None;
        rewrite(&m);
        assert_eq!(read(), "transcript_integrity: missing");
        m.schema_version = METADATA_V1;
        m.transcript = meta.transcript.clone();
        rewrite(&m);
        assert_eq!(read(), "transcript_integrity: unexpected binding");
        m.transcript = None;
        rewrite(&m);
        assert_eq!(read(), "transcript_integrity: orphan");
        // A version-1 leaf as committed before this change: legacy.
        std::fs::remove_file(leaf.join(t::FILE)).unwrap();
        let legacy = trial_under(&leaf, accepted).unwrap();
        assert_eq!(legacy.transcript, TranscriptEvidence::LegacyNotRecorded);
        assert_eq!(legacy.row, row);
        assert_eq!(
            export_transcript_under(&leaf, accepted).unwrap_err(),
            "legacy_not_recorded"
        );
        let mut plan = MatrixPlan {
            schema_version: 1,
            matrix_id: "3".repeat(32),
            master: row.provenance.fixture.clone(),
            tasks: vec![],
            agents: vec![],
            repetitions: 1,
            cells: vec![],
            nominal: None,
            evidence_generation: None,
        };
        downgrade(&plan, &legacy).unwrap();
        plan.evidence_generation = Some(EVIDENCE_GENERATION);
        assert_eq!(
            downgrade(&plan, &legacy).unwrap_err(),
            "transcript_integrity: downgraded leaf"
        );
        downgrade(&plan, &v).unwrap();
        plan.evidence_generation = Some(EVIDENCE_GENERATION + 1);
        assert!(validate_plan_under(&plan, accepted).is_err());
    }
    #[test]
    fn an_observed_candidate_is_proved_or_replaced_never_retained_unsafe() {
        use crate::transcript as t;
        let accepted = Authority::Accepted;
        let row = transcript_row('4');
        let mut good = t::unobserved(&row);
        good.sessions[0].coverage = t::Coverage::observed();
        good.sessions[0].events = vec![t::Event::Message {
            seq: 0,
            group: 0,
            parts: vec![t::Part::Inbox { agent: 0 }],
        }];
        let dir = tempfile::tempdir().unwrap();
        let root = artifact_root(&dir);
        retain_trial_under(&root, &row, None, None, Some(&good), accepted).unwrap();
        let leaf = root.join(&row.trial_id);
        let bytes = export_transcript_under(&leaf, accepted).unwrap();
        assert_eq!(bytes, std::fs::read(leaf.join(t::FILE)).unwrap());
        assert_eq!(bytes, t::encode(&good).unwrap());
        let mut out = Vec::new();
        publish_transcript(&leaf, accepted, &mut out).unwrap();
        assert_eq!(out, bytes);
        let mut out = Vec::new();
        assert_eq!(
            publish_transcript(&leaf, Authority::Pending, &mut out).unwrap_err(),
            UNSUPPORTED_GENERATION
        );
        assert!(out.is_empty());
        // A candidate naming another roster's agent fails the proof: the
        // committed record is the verified `proof_failed` one.
        let mut bad = good.clone();
        bad.sessions[0].events[0] = t::Event::Message {
            seq: 0,
            group: 0,
            parts: vec![t::Part::Inbox { agent: 2 }],
        };
        let row2 = transcript_row('5');
        bad.trial_id = row2.trial_id.clone();
        retain_trial_under(&root, &row2, None, None, Some(&bad), accepted).unwrap();
        let v = trial_under(&root.join(&row2.trial_id), accepted).unwrap();
        assert_eq!(
            v.transcript,
            TranscriptEvidence::Recorded(t::proof_failed(&row2))
        );
    }
    #[test]
    fn exclusive_destinations_and_symlinked_roots_are_never_reused() {
        let owner = tempfile::tempdir().unwrap();
        let dir = artifact_root(&owner);
        let req = crate::runner::TrialRequest {
            task: Some("signup".into()),
            agent: Some("null".into()),
            ..Default::default()
        };
        let row = crate::runner::refused_row(&req, &"0".repeat(32));
        retain_trial(&dir, &row, None, None, None).unwrap();
        let before = read_file(&dir.join(&row.trial_id), "metadata.json", SMALL_LIMIT).unwrap();
        assert!(retain_trial(&dir, &row, None, None, None).is_err());
        assert_eq!(
            read_file(&dir.join(&row.trial_id), "metadata.json", SMALL_LIMIT).unwrap(),
            before
        );
        let link = dir.join("linked");
        std::os::unix::fs::symlink(&dir, &link).unwrap();
        assert_eq!(
            resolve_root(&link.join("must-not-create")).unwrap_err(),
            "symlinked ancestor not owned by root"
        );
        assert!(ensure_root(&link.join("must-not-create")).is_err());
        assert!(!dir.join("must-not-create").exists());
        assert!(read_file(&dir, "../metadata.json", SMALL_LIMIT).is_err());
    }
    fn own(uid: u32, mode: u32) -> Ownership {
        Ownership { uid, mode }
    }
    #[test]
    fn ancestor_admission_is_a_pure_rule_over_owner_and_mode() {
        let dir = own(0, 0o40755);
        let link = own(0, 0o120777);
        // Both accepting arms: a plain root-owned target, and a root-owned
        // sticky 1777 target such as macOS's /private/tmp.
        assert_eq!(admit_ancestor(link, dir, dir), Ok(()));
        assert_eq!(admit_ancestor(link, dir, own(0, 0o41777)), Ok(()));
        for (link, holder, target, reason) in [
            (
                link,
                own(0, 0o40775),
                dir,
                "symlinked ancestor holder writable by group or other",
            ),
            (
                link,
                own(0, 0o40757),
                dir,
                "symlinked ancestor holder writable by group or other",
            ),
            (
                link,
                dir,
                own(0, 0o40777),
                "symlinked ancestor target writable by group or other",
            ),
            (
                link,
                dir,
                own(1000, 0o40775),
                "symlinked ancestor target writable by group or other",
            ),
            (
                own(1000, 0o120777),
                dir,
                dir,
                "symlinked ancestor not owned by root",
            ),
            (
                link,
                own(1000, 0o40755),
                dir,
                "symlinked ancestor holder not owned by root",
            ),
            (
                link,
                dir,
                own(1000, 0o40755),
                "symlinked ancestor target not owned by root",
            ),
            // The sticky bit exempts only the write-bit test, never ownership.
            (
                link,
                own(1000, 0o41777),
                dir,
                "symlinked ancestor holder not owned by root",
            ),
            (
                link,
                dir,
                own(1000, 0o41777),
                "symlinked ancestor target not owned by root",
            ),
        ] {
            assert_eq!(admit_ancestor(link, holder, target), Err(reason));
        }
    }
    #[test]
    fn symlink_free_roots_resolve_to_themselves_and_create_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let base = artifact_root(&dir);
        let absent = base.join("a").join("b");
        let first = resolve_root(&absent).unwrap();
        assert_eq!(first, absent);
        assert_eq!(resolve_root(&absent).unwrap(), first);
        assert_eq!(resolve_root(&base).unwrap(), base);
        assert!(!base.join("a").exists(), "resolution creates nothing");
        assert_eq!(
            resolve_root(Path::new("relative/absent")).unwrap(),
            Path::new("relative/absent")
        );
        assert_eq!(resolve_root(Path::new(".")).unwrap(), Path::new("."));
        for refused in [
            Path::new("../x").to_path_buf(),
            base.join("..").join("x"),
            base.join("a").join("..").join("x"),
        ] {
            assert_eq!(resolve_root(&refused).unwrap_err(), "parent path refused");
        }
        let file = base.join("file");
        std::fs::write(&file, b"x").unwrap();
        assert_eq!(
            resolve_root(&file.join("child")).unwrap_err(),
            "root component is not a regular directory"
        );
        assert!(!base.join("a").exists());
    }
    fn mkdir(path: &Path, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir(path).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    }
    #[test]
    fn symlinked_ancestors_resolve_only_when_root_owned_and_unswappable() {
        use std::os::unix::fs::symlink;
        let owner = tempfile::tempdir().unwrap();
        let base = artifact_root(&owner);
        let real = base.join("real");
        mkdir(&real, 0o700);
        // A same-uid link is never admitted: its owner could swap it.
        let held = base.join("held");
        symlink(&real, &held).unwrap();
        for rest in [Path::new("out"), Path::new("out/deeper")] {
            assert_eq!(
                resolve_root(&held.join(rest)).unwrap_err(),
                "symlinked ancestor not owned by root"
            );
        }
        assert!(!real.join("out").exists(), "nothing under the target");
        // A two-hop chain refuses at its first link.
        let hop = base.join("hop");
        symlink(&held, &hop).unwrap();
        assert_eq!(
            resolve_root(&hop.join("out")).unwrap_err(),
            "symlinked ancestor not owned by root"
        );
        // A link held in a directory group or other can write to.
        let shared = base.join("shared");
        mkdir(&shared, 0o770);
        symlink(&real, shared.join("link")).unwrap();
        assert_eq!(
            resolve_root(&shared.join("link").join("out")).unwrap_err(),
            "symlinked ancestor holder writable by group or other"
        );
        // A link whose target directory group or other can write to.
        let open_target = base.join("open-target");
        mkdir(&open_target, 0o770);
        symlink(&open_target, base.join("to-open")).unwrap();
        assert_eq!(
            resolve_root(&base.join("to-open").join("out")).unwrap_err(),
            "symlinked ancestor target writable by group or other"
        );
        assert!(!open_target.join("out").exists());
        // Dangling, and not a directory.
        symlink(base.join("absent"), base.join("dangling")).unwrap();
        assert_eq!(
            resolve_root(&base.join("dangling").join("out")).unwrap_err(),
            "symlinked ancestor target unavailable"
        );
        let file = base.join("file");
        std::fs::write(&file, b"x").unwrap();
        symlink(&file, base.join("to-file")).unwrap();
        assert_eq!(
            resolve_root(&base.join("to-file").join("out")).unwrap_err(),
            "symlinked ancestor target not a directory"
        );
        // The root's own leaf is never a link, whoever owns it.
        assert_eq!(resolve_root(&held).unwrap_err(), "symlink refused");
        assert_eq!(
            resolve_root(&base.join("held").join("..").join("x")).unwrap_err(),
            "parent path refused"
        );
        assert!(!base.join("x").exists());
        // Root-owned acceptance on this host, where it has such a link.
        let unique = format!(
            "swarmail-evals-probe-{}",
            base.file_name().unwrap().to_string_lossy()
        );
        let candidate = ["/tmp", "/var", "/etc", "/bin", "/sbin", "/lib", "/lib64"]
            .into_iter()
            .map(Path::new)
            .find(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink()));
        let Some(link) = candidate else {
            eprintln!(
                "no root-owned symlinked ancestor exists on this host; acceptance \
                 is proven by the predicate table and the macOS tests"
            );
            return;
        };
        let probe = link.join(&unique);
        match resolve_root(&probe) {
            Ok(real) => {
                eprintln!("root-owned symlinked ancestor {link:?} accepted");
                assert_eq!(real, std::fs::canonicalize(link).unwrap().join(&unique));
            }
            Err(reason) => {
                eprintln!("symlinked ancestor {link:?} refused: {reason}");
                assert!(reason.starts_with("symlinked ancestor "), "{reason}");
            }
        }
        assert!(!probe.exists(), "resolution creates nothing");
    }
    #[test]
    fn an_admitted_link_is_replaced_by_its_target_and_checked_again() {
        use std::os::unix::fs::symlink;
        let permissive = |_: Ownership, _: Ownership, _: Ownership| Ok(());
        let owner = tempfile::tempdir().unwrap();
        let base = artifact_root(&owner);
        mkdir(&base.join("real"), 0o700);
        // Relative targets resolve against the directory holding the link.
        symlink("real", base.join("rel")).unwrap();
        assert_eq!(
            resolve_with(&base.join("rel").join("out"), permissive).unwrap(),
            base.join("real").join("out")
        );
        // Absolute targets restart at the root.
        symlink(base.join("real"), base.join("abs")).unwrap();
        assert_eq!(
            resolve_with(&base.join("abs").join("out"), permissive).unwrap(),
            base.join("real").join("out")
        );
        // A link inside a target is judged by the same rule.
        mkdir(&base.join("real").join("sub"), 0o700);
        symlink("sub", base.join("real").join("inner")).unwrap();
        symlink("real/inner", base.join("chain")).unwrap();
        assert_eq!(
            resolve_with(&base.join("chain").join("out"), permissive).unwrap(),
            base.join("real").join("sub").join("out")
        );
        let strict = |l, h, t| admit_ancestor(l, h, t);
        assert_eq!(
            resolve_with(&base.join("chain").join("out"), strict).unwrap_err(),
            "symlinked ancestor not owned by root"
        );
        // `..` inside a target refuses, and so does a leaf link.
        symlink("real/../real", base.join("dots")).unwrap();
        assert_eq!(
            resolve_with(&base.join("dots").join("out"), permissive).unwrap_err(),
            "parent path refused"
        );
        assert_eq!(
            resolve_with(&base.join("rel"), permissive).unwrap_err(),
            "symlink refused"
        );
        // Relative supplied paths resolve against the working directory.
        let held = base.join("rel-held");
        symlink("real", &held).unwrap();
        assert_eq!(
            resolve_with(Path::new("./nowhere/out"), permissive).unwrap(),
            Path::new("./nowhere/out")
        );
        // The expansion bound: 40 links resolve, 41 refuse.
        for (levels, ok) in [(40, true), (41, false)] {
            let mut at = base.join(format!("deep-{levels}"));
            mkdir(&at, 0o700);
            let mut supplied = at.clone();
            for i in 0..levels {
                let next = at.join(format!("r{i}"));
                mkdir(&next, 0o700);
                symlink(format!("r{i}"), at.join(format!("l{i}"))).unwrap();
                supplied.push(format!("l{i}"));
                at = next;
            }
            supplied.push("out");
            let r = resolve_with(&supplied, permissive);
            if ok {
                assert!(r.unwrap().ends_with("out"));
            } else {
                assert_eq!(r.unwrap_err(), "symlink loop refused");
            }
        }
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn macos_tmp_resolves_through_its_root_owned_link_and_retains_there() {
        use std::os::unix::fs::MetadataExt;
        let unique = format!("swarmail-evals-{}", generated_name());
        let named = Path::new("/tmp").join(&unique);
        let real = resolve_root(&named).unwrap();
        assert_eq!(real, Path::new("/private/tmp").join(&unique));
        let req = crate::runner::TrialRequest {
            task: Some("signup".into()),
            agent: Some("null".into()),
            ..Default::default()
        };
        let id = "1".repeat(32);
        let row = crate::runner::refused_row(&req, &id);
        let result = retain_trial(&real, &row, None, None, None);
        let seen = real.join(&id).join("metadata.json");
        let through = named.join(&id).join("metadata.json");
        let same = std::fs::metadata(&seen).and_then(|a| {
            std::fs::metadata(&through).map(|b| (a.dev(), a.ino()) == (b.dev(), b.ino()))
        });
        let _ = std::fs::remove_dir_all(&real);
        assert!(result.is_ok(), "retain under {real:?}: {result:?}");
        assert!(
            same.unwrap(),
            "same file through both spellings of {real:?}"
        );
    }
    #[cfg(target_os = "macos")]
    fn generated_name() -> String {
        let dir = tempfile::tempdir().unwrap();
        dir.path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned()
    }
}

// The historical bare-state reader retains its nullable-field tolerance.
// New envelopes require every key while constructing the same Snapshot type.
#[derive(Deserialize)]
#[serde(remote = "crate::state::Event", deny_unknown_fields)]
struct EventWire {
    seq: u64,
    #[serde(deserialize_with = "nullable")]
    claimed: Option<String>,
    #[serde(deserialize_with = "nullable")]
    flow: Option<crate::state::Flow>,
    action: String,
    accepted: bool,
    #[serde(deserialize_with = "nullable")]
    category: Option<crate::state::FailureClass>,
}
#[derive(Deserialize)]
struct EventItem(#[serde(with = "EventWire")] crate::state::Event);
fn strict_events<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<crate::state::Event>, D::Error> {
    Ok(Vec::<EventItem>::deserialize(d)?
        .into_iter()
        .map(|e| e.0)
        .collect())
}
#[derive(Deserialize)]
#[serde(remote = "Snapshot", deny_unknown_fields)]
struct SnapshotWire {
    schema_version: u32,
    trial_id: String,
    task: String,
    frozen: bool,
    identities: Vec<crate::state::IdentityState>,
    deliveries: Vec<crate::state::Delivery>,
    #[serde(deserialize_with = "strict_events")]
    events: Vec<crate::state::Event>,
}
fn strict_snapshot(bytes: &[u8]) -> Result<Snapshot, String> {
    depth(bytes)?;
    let mut d = serde_json::Deserializer::from_slice(bytes);
    let s = SnapshotWire::deserialize(&mut d).map_err(|_| "invalid retained snapshot")?;
    d.end().map_err(|_| "trailing snapshot data")?;
    Ok(s)
}

/// All generated matrix/trial leaves share the existing private publication
/// primitive. `trials` holds the retained leaves; `slots` holds the brokkr
/// mode's per-trial request and result files (decision 0119); `transcripts`
/// holds the report's selected value-bearing transcripts (0119 §4).
pub fn create_private_dir(root: &Path, name: &str) -> Result<PathBuf, String> {
    safe_root(root)?;
    if !matches!(name, "trials" | "slots" | "transcripts") && !generated_id(name) {
        return Err("invalid_generated_identity".into());
    }
    crate::runner::create_private_artifact_dir(root, name)
}

/// The one leaf's transcript, proved and ready to emit: the exact bytes the
/// metadata binds, read once, verified against the leaf's row and roster.
/// Refusals are finite labels; nothing of the document travels in them.
pub fn export_transcript(leaf: &Path) -> Result<Vec<u8>, String> {
    export_transcript_under(leaf, AUTHORITY)
}
/// [`export_transcript`] under an explicit authority.
pub fn export_transcript_under(leaf: &Path, authority: Authority) -> Result<Vec<u8>, String> {
    let v = trial_under(leaf, authority)?;
    match v.transcript {
        TranscriptEvidence::LegacyNotRecorded => Err("legacy_not_recorded".into()),
        TranscriptEvidence::Recorded(t) if !crate::transcript::diagnostic(&t) => {
            Err("transcript_unavailable".into())
        }
        // The verifier proved the bytes canonical: this encoding is them.
        TranscriptEvidence::Recorded(t) => crate::transcript::encode(&t).map_err(String::from),
    }
}
/// `publish-transcript --trial-dir LEAF`: write the proved bytes to `out`
/// only after the proof passes; otherwise return the named refusal and
/// write nothing.
pub fn publish_transcript(
    trial_dir: &Path,
    authority: Authority,
    out: &mut impl std::io::Write,
) -> Result<(), String> {
    let bytes = resolve_root(trial_dir).and_then(|r| export_transcript_under(&r, authority))?;
    out.write_all(&bytes)
        .and_then(|()| out.flush())
        .map_err(|_| "stdout_write".into())
}
/// The cohort's selection candidates: every committed leaf under `root`,
/// either a matrix root (validated in one walk of its bound plan, which
/// also supplies the candidates) or a `trial --artifacts-dir` root whose
/// children are leaves. A leaf that fails its read refuses the cohort; it
/// never drops out silently.
pub fn transcript_cohort(root: &Path) -> Result<Vec<crate::transcript::Candidate>, String> {
    transcript_cohort_under(root, AUTHORITY)
}
/// [`transcript_cohort`] under an explicit authority.
pub fn transcript_cohort_under(
    root: &Path,
    authority: Authority,
) -> Result<Vec<crate::transcript::Candidate>, String> {
    use crate::transcript::{Candidate, Evidence};
    let root = resolve_root(root)?;
    let trials: Vec<ValidatedTrial> = if root.join("matrix.json").exists() {
        matrix_trials(&root, authority)?
    } else {
        safe_root(&root)?;
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&root).map_err(|_| "cohort root unreadable")? {
            let entry = entry.map_err(|_| "cohort root unreadable")?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| "unexpected entry")?;
            if !generated_id(&name) || !entry.file_type().is_ok_and(|t| t.is_dir()) {
                return Err("unexpected entry".into());
            }
            names.push(name);
            if names.len() > 4096 {
                return Err("cohort too large".into());
            }
        }
        names.sort();
        names
            .into_iter()
            .map(|n| trial_under(&root.join(n), authority))
            .collect::<Result<_, _>>()?
    };
    Ok(trials
        .into_iter()
        .map(|v| {
            let evidence = match &v.transcript {
                TranscriptEvidence::LegacyNotRecorded => Evidence::LegacyNotRecorded,
                TranscriptEvidence::Recorded(t) if crate::transcript::diagnostic(t) => {
                    Evidence::Eligible
                }
                TranscriptEvidence::Recorded(_) => Evidence::UnavailableOnly,
            };
            Candidate {
                trial_id: v.row.trial_id.clone(),
                class: (v.row.outcome != Outcome::Pass)
                    .then_some(v.row.failure_class)
                    .flatten(),
                evidence,
            }
        })
        .collect())
}
