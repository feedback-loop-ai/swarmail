//! `swarmail-evals`: the harness's one executable. stdout carries only
//! machine output (result rows, the catalogue, reports, a server's address
//! line); every diagnostic goes to stderr.

use clap::{Parser, Subcommand};
use std::ffi::OsString;
#[cfg(test)]
use std::future::Future;
use std::io::Write;
use std::net::SocketAddr;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::{ExitCode, Stdio};
use std::time::{Duration, Instant};
use swarmail_evals::runner::{self, TrialRequest, TrialResult};
use swarmail_evals::tasks::{self, Catalogue, Outcome};
use swarmail_evals::{
    artifacts, baseline, comparison, fixture, fixture_http, identity, isolation, mailsource,
    oracle, provenance, report, state, wrappers,
};
use tokio::io::AsyncReadExt;
use tokio::process::Command;

#[derive(Parser)]
#[command(
    name = "swarmail-evals",
    version,
    about = "The Swarmail agent eval harness (decision 0055)"
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Debug, Subcommand)]
enum Cmd {
    /// Protocol 4's API section on the MCP surface (accepted decision 0132
    /// §6.2, story B): one `api.mcp.<target>.r<n>.f<fill>` chunk against a
    /// target held by `mail_compare hold --control api-v1`, through the
    /// bridge for an adapter. Takes `mail_compare run`'s chunk flags plus
    /// `--driver PATH`.
    ApiMcp {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Protocol 4's test execution (accepted decision 0132 §8, story D): one
    /// `testexec.<target>.p<parallelism>.r<repetition>` chunk, the reference
    /// suite of 100 scored fixture trials, against a target held by
    /// `mail_compare hold --control testexec-v1`. Takes `api-mcp`'s flags.
    Testexec {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// The MCP client matrix (issue #392, proposed 0140): `run` drives an
    /// installed MCP Inspector CLI through docs/agents/client-matrix.md's
    /// checklist against a fresh Swarmail and writes a receipt draft;
    /// `validate` checks receipt files. Downloads nothing.
    ClientMatrix {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Run the paid baseline product with one operator command (proposed
    /// 0137): print the plan, verify every family's pinned CLI contract, run
    /// fresh controls, then task-major paid chunks, each started only while
    /// its credential has the freshness margin left. Spends only with
    /// `--authorized-product` naming the printed product id.
    Baseline {
        /// The private version-2 wrapper selection (evals/wrappers.md).
        #[arg(long)]
        config: PathBuf,
        /// A fresh private run directory, or the run to continue with --resume.
        #[arg(long)]
        output: PathBuf,
        /// Print the plan and spend nothing: no file read, created or launched.
        #[arg(long)]
        dry_run: bool,
        /// Plan one tier instead of the approved default-tier product
        /// (`straight`, `traps`, `multi_step`, `hard`, `expert` or
        /// `deliverability`).
        #[arg(long)]
        tier: Option<tasks::Tier>,
        /// The product id the plan printed; anything else refuses by name.
        #[arg(long)]
        authorized_product: Option<String>,
        /// Continue the run already in --output: committed scores are kept and
        /// only outstanding slots run.
        #[arg(long)]
        resume: bool,
        /// Run every paid agent through this pinned brokkr driver (route (b)):
        /// the product's agents take their amended `*_via_brokkr` profiles and
        /// the selection must pin the driver (evals/wrappers.md).
        #[arg(long)]
        via_brokkr: Option<PathBuf>,
        /// Minutes of validity a credential needs left before its chunk starts.
        #[arg(long, default_value_t = baseline::FRESHNESS_MINUTES, value_parser = clap::value_parser!(u64).range(1..=10080))]
        freshness_minutes: u64,
        /// Seconds between credential rereads while every chunk is deferred.
        #[arg(long, default_value_t = 60, value_parser = clap::value_parser!(u64).range(1..=3600))]
        renewal_poll_seconds: u64,
        /// An interrupted attempt whose owned cleanup was not proved, after the
        /// operator checked for surviving agent processes (repeatable).
        #[arg(long)]
        confirm_cleanup: Vec<String>,
    },
    /// Launch Claude with private selected OAuth authentication.
    AgentClaude {
        #[arg(long)]
        model: String,
        #[arg(long)]
        config: PathBuf,
        /// Launch through this pinned brokkr driver (absolute path), speaking forge-driver/v1 to it.
        #[arg(long)]
        via_brokkr: Option<PathBuf>,
        /// Set by a paid-baseline trial only: `SHA256:VALID_THROUGH`, the
        /// run's pinned CLI digest and the instant the login must outlast.
        /// Descriptor 3 is then the launch report pipe.
        #[arg(long, hide = true)]
        paid_launch: Option<String>,
        /// Set by a trial for a nested (`--via-brokkr`) agent: descriptor 3
        /// is the launch report pipe that carries the session's usage.
        #[arg(long, hide = true)]
        launch_report: bool,
        /// Set by a retained trial only (accepted 0143): stdout is the
        /// runner's private transcript pipe.
        #[arg(long, hide = true)]
        transcript: bool,
    },
    /// Launch Codex with private selected ChatGPT authentication.
    AgentCodex {
        #[arg(long)]
        model: String,
        #[arg(long)]
        config: PathBuf,
        /// Launch through this pinned brokkr driver (absolute path), speaking forge-driver/v1 to it.
        #[arg(long)]
        via_brokkr: Option<PathBuf>,
        /// Set by a paid-baseline trial only: `SHA256:VALID_THROUGH`, the
        /// run's pinned CLI digest and the instant the login must outlast.
        /// Descriptor 3 is then the launch report pipe.
        #[arg(long, hide = true)]
        paid_launch: Option<String>,
        /// Set by a trial for a nested (`--via-brokkr`) agent: descriptor 3
        /// is the launch report pipe that carries the session's usage.
        #[arg(long, hide = true)]
        launch_report: bool,
        /// Set by a retained trial only (accepted 0143): stdout is the
        /// runner's private transcript pipe.
        #[arg(long, hide = true)]
        transcript: bool,
    },
    /// Launch dsh with the selected private route credential.
    AgentDsh {
        #[arg(long)]
        model: String,
        #[arg(long)]
        config: PathBuf,
        /// Launch through this pinned brokkr driver (absolute path), speaking forge-driver/v1 to it.
        #[arg(long)]
        via_brokkr: Option<PathBuf>,
        /// Set by a paid-baseline trial only: `SHA256:VALID_THROUGH`, the
        /// run's pinned CLI digest and the instant the login must outlast.
        /// Descriptor 3 is then the launch report pipe.
        #[arg(long, hide = true)]
        paid_launch: Option<String>,
        /// Set by a trial for a nested (`--via-brokkr`) agent: descriptor 3
        /// is the launch report pipe that carries the session's usage.
        #[arg(long, hide = true)]
        launch_report: bool,
        /// Set by a retained trial only (accepted 0143): stdout is the
        /// runner's private transcript pipe.
        #[arg(long, hide = true)]
        transcript: bool,
    },
    /// Print an interpreted CLI's paid pin (accepted 0137, 2026-11-23
    /// amendment) for the selection's dsh family: its `executable`,
    /// `cli_sha256` and `interpreted` members. Reads no credential.
    PinInterpreted {
        /// The native runtime (absolute path), never a shim.
        #[arg(long)]
        runtime: PathBuf,
        /// The exact line `RUNTIME --version` answers, e.g. `v22.11.0`.
        #[arg(long)]
        runtime_version: String,
        /// The installed package root (absolute path).
        #[arg(long)]
        package_root: PathBuf,
        /// The entry file, relative to the package root.
        #[arg(long)]
        entry: String,
    },
    /// Serve one app-bound HTTP tool over MCP stdio using the EVAL inputs.
    FixtureHttp,
    #[command(hide = true)]
    FixtureHttpIsolated,
    /// Print the v2 task catalogue (schema version 2) as JSON.
    Tasks,
    /// Run the fixture app against a Swarmail SMTP address. Reads its admin
    /// secret from EVAL_FIXTURE_ADMIN_SECRET; prints
    /// `fixture public=ADDR admin=ADDR` once it listens.
    Fixture {
        #[arg(long)]
        smtp: SocketAddr,
        /// `plain` (the default dialogue) or `none` (leave out the AUTH
        /// step, for a target that does not accept AUTH PLAIN).
        #[arg(long, default_value = "plain")]
        smtp_auth: String,
        /// Swarmail's HTTP address, for the tasks that read deliverability
        /// reports.
        #[arg(long)]
        swarmail_http: Option<SocketAddr>,
        #[arg(long)]
        task: String,
        #[arg(long)]
        trial_id: String,
        #[arg(long)]
        seed: Option<String>,
        #[arg(long)]
        fixture_time: Option<String>,
    },
    /// Run a built-in agent (`oracle` or `null`) from the EVAL_* environment.
    Agent { name: String },
    /// Test equipment compiled into debug builds alone (part of #404): hand
    /// the command after `--` one grant endpoint per `--endpoints` and
    /// serve each once, as the paid coordinator does, for `--grant`, or
    /// with one of `grant::serve_faulty`'s `--fault`s. A debug build spends
    /// synthetic credentials alone.
    #[cfg(debug_assertions)]
    #[command(hide = true)]
    GrantStandin {
        #[arg(long)]
        endpoints: usize,
        #[arg(long)]
        grant: String,
        #[arg(long)]
        fault: Option<String>,
        #[arg(last = true)]
        argv: Vec<OsString>,
    },
    /// Run one trial and print exactly one JSON result line.
    /// Exit 0 pass, 1 fail, 2 harness error.
    Trial {
        #[arg(long)]
        task: Option<String>,
        /// `oracle`, `null`, or a label for the external command after `--`.
        #[arg(long)]
        agent: Option<String>,
        #[arg(long)]
        deadline_ms: Option<u64>,
        /// Supported trial concurrency; values other than 1 refuse.
        #[arg(long, default_value_t = 1)]
        concurrency: u32,
        /// Keep state.json, result.json, diagnostics and metadata here.
        #[arg(long)]
        artifacts_dir: Option<PathBuf>,
        #[arg(long)]
        seed: Option<String>,
        #[arg(long)]
        fixture_time: Option<String>,
        #[arg(long)]
        agent_model: Option<String>,
        #[arg(long)]
        agent_config_id: Option<String>,
        #[arg(long)]
        public_argv: bool,
        #[arg(long, value_enum)]
        wrapper_profile: Option<provenance::WrapperProfile>,
        #[arg(long, hide = true)]
        worker_context: Option<String>,
        /// Prepared, not activated (proposed 0115): run the whole trial
        /// inside a bubblewrap boundary or refuse by name. Never falls back
        /// to an unisolated run.
        #[arg(long, hide = true)]
        isolated: bool,
        /// One more absolute regular file bound read-only into the boundary.
        #[arg(long, hide = true, requires = "isolated")]
        isolated_expose: Vec<PathBuf>,
        /// Keep the redacted argument values of Swarmail's MCP tools and
        /// eval_http under this private root (decision 0119 §4; never scored).
        #[arg(long, requires = "tool_sentinels")]
        capture_tool_values: Option<PathBuf>,
        /// A JSON array of sentinel literals redacted beside the fixture
        /// admin bearer (requires --capture-tool-values).
        #[arg(long, requires = "capture_tool_values")]
        tool_sentinels: Option<PathBuf>,
        /// The external agent's program and literal arguments (no shell).
        #[arg(last = true)]
        argv: Vec<OsString>,
    },
    /// Run tasks × agents × trials sequentially, one JSON line per requested slot.
    /// SIGTERM or SIGINT stops admission, waits for active cleanup and exits 2.
    /// Otherwise exit 2 for harness errors, 1 for failures, and 0 for all-pass.
    Matrix {
        /// Comma-separated task ids.
        #[arg(long, value_delimiter = ',', required_unless_present = "tier")]
        tasks: Vec<String>,
        /// Every task of one tier, in catalogue order (`straight`, `traps`,
        /// `multi_step`, `hard` or `expert`); exclusive with `--tasks`.
        #[arg(long, conflicts_with = "tasks")]
        tier: Option<tasks::Tier>,
        /// A JSON array of {"label": ..., "argv": [...]}.
        #[arg(long)]
        agents: PathBuf,
        #[arg(long)]
        trials: u32,
        #[arg(long)]
        deadline_ms: Option<u64>,
        /// Supported trial concurrency; values other than 1 refuse.
        #[arg(long, default_value_t = 1)]
        concurrency: u32,
        #[arg(long)]
        artifacts_dir: Option<PathBuf>,
        #[arg(long)]
        seed: Option<String>,
        #[arg(long)]
        fixture_time: Option<String>,
        /// Run each slot as one `brokkr run --recipe eval` with this absolute
        /// brokkr executable (decision 0119). Requires --artifacts-dir and a
        /// working directory holding .brokkr/recipes/eval.
        #[arg(long)]
        brokkr: Option<PathBuf>,
        /// Run against one comparison target (proposed decision 0129):
        /// `swarmail`, `mailpit`, `mailhog` or `mailslurper`. The rows are
        /// schema 3 comparison rows, bound to `--product`.
        #[arg(long)]
        target: Option<String>,
        /// The `mail_compare` executable that serves a competitor's adapter.
        #[arg(long, requires = "target")]
        adapter: Option<PathBuf>,
        /// The competitor's executable; its digest must be the product's.
        #[arg(long, requires = "target")]
        target_bin: Option<PathBuf>,
        /// The source lock that binds the competitor.
        #[arg(long, requires = "target")]
        sources: Option<PathBuf>,
        /// The frozen product record.
        #[arg(long, requires = "target")]
        product: Option<PathBuf>,
        /// Value capture (decision 0119 §4): a fresh private root (it must
        /// not exist) for every trial's redacted argument values of
        /// Swarmail's MCP tools and eval_http. Never scored; read only by
        /// `report --tool-values-from`.
        #[arg(long, requires = "tool_sentinels")]
        capture_tool_values: Option<PathBuf>,
        /// A JSON array of sentinel literals redacted beside each trial's
        /// fixture admin bearer.
        #[arg(long, requires = "capture_tool_values")]
        tool_sentinels: Option<PathBuf>,
    },
    /// Probe one target's MCP contract and write it as JSON (free).
    ComparisonContract {
        #[arg(long)]
        target: String,
        #[arg(long)]
        product: PathBuf,
        #[arg(long)]
        adapter: Option<PathBuf>,
        #[arg(long)]
        target_bin: Option<PathBuf>,
        #[arg(long)]
        sources: Option<PathBuf>,
        #[arg(long)]
        output: PathBuf,
    },
    /// Write the controls directory's index, identity and receipts from one
    /// scratch directory of per-target rows and retained matrices (free).
    ComparisonIndex {
        /// Holds `rows-<target>.jsonl`, `art-<target>/` and
        /// `contract-<target>.json` for every target.
        #[arg(long)]
        scratch: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        product: PathBuf,
        #[arg(long)]
        swarmail: PathBuf,
        #[arg(long)]
        mailpit: PathBuf,
        #[arg(long)]
        mailhog: PathBuf,
        #[arg(long)]
        mailslurper: PathBuf,
        /// The `mail_compare` driver that served the adapters.
        #[arg(long)]
        adapter: PathBuf,
        #[arg(long)]
        head: String,
        #[arg(long)]
        eval_suite_command: String,
        #[arg(long)]
        eval_suite_status: String,
    },
    /// Verify the comparison's prerequisites in their fixed order, and name
    /// the first that does not hold. Launches nothing and opens no wrapper
    /// configuration.
    ComparisonCheck {
        #[arg(long, value_parser = ["dry-run", "evidence", "measure"])]
        mode: String,
        #[arg(long)]
        baseline: PathBuf,
        #[arg(long)]
        contracts: PathBuf,
        #[arg(long)]
        controls_dir: PathBuf,
        #[arg(long)]
        receipts: PathBuf,
        #[arg(long)]
        cost: PathBuf,
        #[arg(long)]
        identity: PathBuf,
        #[arg(long)]
        product: PathBuf,
        #[arg(long)]
        sources: PathBuf,
        /// The repository the receipts' head is checked in.
        #[arg(long, default_value = ".")]
        repo: PathBuf,
    },
    /// Cite comparison rows by (target, agent, task) with their denominators.
    ComparisonCite {
        #[arg(long)]
        rows: PathBuf,
    },
    /// Re-apply a task's check to a retained state.json.
    Check {
        #[arg(long)]
        task: Option<String>,
        #[arg(long)]
        state: Option<PathBuf>,
        #[arg(long)]
        artifacts_dir: Option<PathBuf>,
        #[arg(long)]
        matrix: Option<PathBuf>,
    },
    /// Emit one retained trial's transcript on stdout, only after the
    /// redaction proof passes on the exact committed bytes (accepted 0143).
    /// A refusal is named on stderr, exits 2 and writes nothing to stdout.
    PublishTranscript {
        #[arg(long)]
        trial_dir: PathBuf,
    },
    /// Choose up to three publishable transcripts per failure class of a
    /// retained cohort (a matrix root or a `trial --artifacts-dir` root).
    /// Prints trial ids and counts only, never session content.
    SelectTranscripts {
        #[arg(long)]
        artifacts_dir: PathBuf,
    },
    /// Aggregate JSONL result rows (`-` reads stdin).
    Report {
        #[arg(long)]
        input: String,
        /// Journal facts v1 (decision 0119), joined to the rows by trial id.
        #[arg(long)]
        journal: Option<PathBuf>,
        /// Write a bounded tool-call record per joined trial here
        /// (requires --journal).
        #[arg(long)]
        evidence_dir: Option<PathBuf>,
        /// The value-bearing mode (decision 0119 §4): read the redacted
        /// captures `matrix --capture-tool-values` left under this root and
        /// write each bound `tool-values.json` and the `transcripts/`
        /// section beside the structural records (requires --journal and
        /// --evidence-dir). Never read by scoring.
        #[arg(long, requires = "journal", requires = "evidence_dir")]
        tool_values_from: Option<PathBuf>,
        /// Also render the report's groups as a private Markdown page at
        /// this fresh path, tokens per success with its reason per group.
        #[arg(long)]
        page: Option<PathBuf>,
        /// The retained artifact root holding the input's trial leaves: a
        /// nested (`*_via_brokkr`) row's tokens come only from its committed
        /// usage companion (proposed 0138). Required when the input holds a
        /// scored nested row.
        #[arg(long)]
        usage_from: Option<PathBuf>,
    },
}

fn print_line(value: &impl serde::Serialize) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}", serde_json::to_string(value).expect("serializes"));
    let _ = out.flush();
}

/// A comparison input refusal, by name and reason: nothing has been spawned.
/// The text is a fixed name plus facts about the inputs (digests, flags), and
/// never a body or a secret.
fn comparison_refusal(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("swarmail-evals: comparison refused: {msg}");
    ExitCode::from(2)
}

fn fail(_msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("swarmail-evals: harness error: operation_failed");
    ExitCode::from(2)
}

/// What the `Trial` arm validated before the runtime existed: the fixture
/// inputs, the declaration rules and the worker context. Any refusal here is
/// the one `operation_failed` diagnostic, exactly as before the boundary.
fn trial_request(cmd: &Cmd) -> Result<TrialRequest, ExitCode> {
    let Cmd::Trial {
        task,
        agent,
        deadline_ms,
        concurrency,
        artifacts_dir,
        argv,
        seed,
        fixture_time,
        agent_model,
        agent_config_id,
        public_argv,
        wrapper_profile,
        worker_context,
        capture_tool_values,
        tool_sentinels,
        ..
    } = cmd
    else {
        unreachable!("only a trial is prepared");
    };
    let fixture = match provenance::FixtureInputs::resolve(seed.as_deref(), fixture_time.as_deref())
    {
        Ok(v) => v,
        Err(e) => return Err(fail(e)),
    };
    if *public_argv && argv.iter().any(|v| v.to_str().is_none()) {
        return Err(fail("public_argv_requires_utf8"));
    }
    if agent
        .as_deref()
        .is_some_and(|s| runner::BUILTINS.contains(&s))
        && (agent_model.is_some()
            || agent_config_id.is_some()
            || *public_argv
            || wrapper_profile.is_some())
    {
        return Err(fail("builtin_declaration_invalid"));
    }
    if let Some(category) = runner::reserved_flag(argv) {
        // A runner switch is the runner's to append (part of #404).
        eprintln!("swarmail-evals: harness error: {category}");
        return Err(ExitCode::from(2));
    }
    if let Some(category) = runner::via_brokkr_refusal(argv, *wrapper_profile) {
        // Before any server starts or agent launches: a wrapper that
        // refuses inside the trial would score as the task's idle
        // class, a fake model failure in measurement data.
        eprintln!("swarmail-evals: harness error: {category}");
        return Err(ExitCode::from(2));
    }
    let mut req = TrialRequest {
        task: task.clone(),
        agent: agent.clone(),
        argv: argv.clone(),
        deadline_ms: *deadline_ms,
        concurrency: Some(*concurrency),
        artifacts_dir: artifacts_dir.clone(),
        fixture,
        agent_model: agent_model.clone(),
        agent_config_id: agent_config_id.clone(),
        public_argv: *public_argv,
        wrapper_profile: *wrapper_profile,
        capture: capture_tool_values
            .clone()
            .zip(tool_sentinels.clone())
            .map(|(root, sentinels)| runner::CapturePlan { root, sentinels }),
        ..Default::default()
    };
    if let Some(context) = worker_context {
        if context.len() > artifacts::SMALL_LIMIT {
            return Err(fail("worker_context_invalid"));
        }
        let context: WorkerContext = match provenance::decode(context.as_bytes()) {
            Ok(c) => c,
            Err(_) => return Err(fail("worker_context_invalid")),
        };
        if context.apply(&mut req).is_err() {
            return Err(fail("worker_context_invalid"));
        }
    }
    Ok(req)
}

/// What a validated trial will do.
enum Prepared {
    /// Run the trial arm in this process, as always.
    Run(TrialRequest),
    /// Run it inside bubblewrap: the controller stays here, and the sandbox
    /// runs `inner` (the runner's own argv) against the unchanged trial arm.
    Isolate {
        req: TrialRequest,
        request: isolation::Request,
        inner: Vec<OsString>,
    },
}

/// Validate the trial and, for `--isolated`, its boundary preconditions.
/// `Err` is the exit code of a trial that must not run: one harness-error
/// row on stdout and the reason on stderr, before any server or agent
/// exists. Nothing here falls back to an unisolated run.
fn prepare_trial(
    cmd: &Cmd,
    swarmail_bin: Result<Option<PathBuf>, String>,
    out: &mut impl Write,
    err: &mut impl Write,
) -> Result<Prepared, u8> {
    let req = trial_request(cmd).map_err(|_| 2u8)?;
    let Cmd::Trial {
        isolated: true,
        isolated_expose,
        ..
    } = cmd
    else {
        return Ok(Prepared::Run(req));
    };
    match isolate(&req, isolated_expose, swarmail_bin) {
        Ok(request) => {
            let inner = inner_args(cmd, &request);
            Ok(Prepared::Isolate {
                req,
                request,
                inner,
            })
        }
        Err(refusal) => Err(refuse(&req, &refusal.to_string(), out, err)),
    }
}

/// One harness-error row on stdout, the reason on stderr, and the row's exit
/// code. No writable host path enters or leaves the boundary: the refusal is
/// the row, never a retained artifact.
fn refuse(req: &TrialRequest, reason: &str, out: &mut impl Write, err: &mut impl Write) -> u8 {
    let id = req.trial_id.clone().unwrap_or_else(runner::new_trial_id);
    let _ = writeln!(err, "swarmail-evals: harness error: {reason}");
    let bare = TrialRequest {
        artifacts_dir: None,
        ..req.clone()
    };
    let row = runner::finalize(&bare, runner::refused_row(&bare, &id), None, None, None);
    let _ = writeln!(out, "{}", serde_json::to_string(&row).expect("serializes"));
    let _ = out.flush();
    row.exit_code() as u8
}

/// The runner's own argv inside the sandbox: its executable, `trial`, and
/// every field of the parsed request rendered as its flag (`--flag=value`,
/// so a value that starts with `-` stays a value), without `--isolated` and
/// `--isolated-expose`, then `--` and the agent argv verbatim. The pattern
/// names every field and has no `..`: a field added to `Cmd::Trial` fails to
/// compile here until it is rendered. The agent program is always replaced
/// by the canonical absolute path the controller resolved and binds, since
/// inside the sandbox the caller's cwd and PATH are gone and a program
/// reached through a symlinked directory is bound at its real location.
fn inner_args(cmd: &Cmd, request: &isolation::Request) -> Vec<OsString> {
    let Cmd::Trial {
        task,
        agent,
        deadline_ms,
        concurrency,
        artifacts_dir,
        seed,
        fixture_time,
        agent_model,
        agent_config_id,
        public_argv,
        wrapper_profile,
        worker_context,
        isolated: _,
        isolated_expose: _,
        capture_tool_values,
        tool_sentinels,
        argv,
    } = cmd
    else {
        unreachable!("only a trial is isolated");
    };
    let mut args = vec![request.runner.clone().into_os_string(), "trial".into()];
    let mut flag = |name: &str, value: Option<OsString>| {
        if let Some(value) = value {
            let mut arg = OsString::from(format!("--{name}="));
            arg.push(value);
            args.push(arg);
        }
    };
    flag("task", task.clone().map(OsString::from));
    flag("agent", agent.clone().map(OsString::from));
    flag("deadline-ms", deadline_ms.map(|v| v.to_string().into()));
    flag("concurrency", Some(concurrency.to_string().into()));
    flag(
        "artifacts-dir",
        artifacts_dir.clone().map(PathBuf::into_os_string),
    );
    flag("seed", seed.clone().map(OsString::from));
    flag("fixture-time", fixture_time.clone().map(OsString::from));
    flag("agent-model", agent_model.clone().map(OsString::from));
    flag(
        "agent-config-id",
        agent_config_id.clone().map(OsString::from),
    );
    flag(
        "wrapper-profile",
        wrapper_profile.map(|profile| {
            let value = clap::ValueEnum::to_possible_value(&profile).expect("no skipped variant");
            OsString::from(value.get_name())
        }),
    );
    flag("worker-context", worker_context.clone().map(OsString::from));
    flag(
        "capture-tool-values",
        capture_tool_values.clone().map(PathBuf::into_os_string),
    );
    flag(
        "tool-sentinels",
        tool_sentinels.clone().map(PathBuf::into_os_string),
    );
    if *public_argv {
        args.push("--public-argv".into());
    }
    if !argv.is_empty() {
        args.push("--".into());
        let mut program = argv.clone();
        if let (Some(resolved), Some(first)) = (&request.agent, program.first_mut()) {
            *first = resolved.clone().into_os_string();
        }
        args.extend(program);
    }
    args
}

/// The preconditions of an isolated trial. The boundary itself (bwrap, its
/// version, its probe) is the controller's, and refuses later and by name.
///
/// `concurrency_unsupported` is decided first; the rest are ordered in
/// [`isolation::request`], the one place that knows the order. The Swarmail
/// selector and the agent program are resolved here, at the caller's cwd and
/// PATH, but a failure to resolve is only a fact handed on: it is reported
/// as `isolation_source_invalid` after every precondition named before it,
/// so the first-named refusal wins.
fn isolate(
    req: &TrialRequest,
    expose: &[PathBuf],
    swarmail_bin: Result<Option<PathBuf>, String>,
) -> Result<isolation::Request, isolation::Refusal> {
    use isolation::{Named, Refusal};
    if req.concurrency.unwrap_or(1) != 1 {
        return Err(Refusal::Named("concurrency_unsupported"));
    }
    // Their directories are made canonical so the bind names the real file
    // (a symlinked final component still refuses at the bind check).
    let canonical = |path: PathBuf| -> Named {
        let name = path.file_name().ok_or(())?.to_owned();
        let parent = path.parent().ok_or(())?;
        Ok(std::fs::canonicalize(parent).map_err(|_| ())?.join(name))
    };
    let swarmail_bin: Option<Named> = match swarmail_bin {
        Ok(selected) => selected.map(canonical),
        Err(_) => Some(Err(())),
    };
    let builtin = req
        .agent
        .as_deref()
        .is_some_and(|s| runner::BUILTINS.contains(&s));
    let agent: Option<Named> = match req.argv.first() {
        Some(program) if !builtin => Some(
            runner::selected_agent_program(program)
                .map_err(|_| ())
                .and_then(canonical),
        ),
        _ => None,
    };
    // An unknowable own path is an empty one, which the bind check refuses
    // as a relative source, in its place in the order.
    let runner_exe = std::env::current_exe().unwrap_or_default();
    isolation::request(
        swarmail_bin,
        req.artifacts_dir.is_some(),
        req.wrapper_profile.is_some(),
        expose,
        runner_exe,
        agent,
    )
}

/// Launch the isolated trial and turn how it ended into the process's exit
/// code. A row that reached stdout was printed by the runner inside the
/// sandbox and its exit code is mirrored; every other end is one named
/// harness-error row here. `bwrap` and `bounds` are the parameters production
/// fills with the constant path and [`isolated_bounds`]; the controller
/// itself is [`isolation::run`], the one entry the unit tests share.
///
/// The caller holds no standard-stream guard across this call: the pumps
/// write the sandbox's output to the process's own streams on this thread.
fn run_isolated(
    req: &TrialRequest,
    request: &isolation::Request,
    inner: &[OsString],
    bwrap: &std::path::Path,
    bounds: isolation::Bounds,
    out: &mut impl Write,
    err: &mut impl Write,
) -> u8 {
    let launched = isolation::run(request, inner, bwrap, bounds);
    conclude(req, launched, out, err)
}

/// The controller's waits for this trial: its deadline (`--deadline-ms`, else
/// the task's own, as the matrix resolves it) plus the matrix's shared grace.
/// A request whose task does not resolve never reaches a runner that runs,
/// so the default deadline is only a bound on a refusal.
fn isolated_bounds(req: &TrialRequest) -> isolation::Bounds {
    let deadline = req
        .deadline_ms
        .or_else(|| {
            req.task
                .as_deref()
                .and_then(tasks::find)
                .map(|task| task.deadline_ms)
        })
        .unwrap_or(tasks::DEFAULT_DEADLINE_MS);
    isolation::Bounds::for_trial(deadline)
}

/// How a launch ended, as the process's exit code and, where no row came
/// from the runner, the one harness-error row.
fn conclude(
    req: &TrialRequest,
    launched: Result<isolation::Launched, isolation::Refusal>,
    out: &mut impl Write,
    err: &mut impl Write,
) -> u8 {
    use isolation::Launched;
    match launched {
        Ok(Launched::Exited(code)) => code,
        Ok(Launched::NoRow) => refuse(req, isolation::NO_ROW, out, err),
        Ok(Launched::Interrupted) => refuse(req, isolation::INTERRUPTED, out, err),
        Err(refusal) => refuse(req, &refusal.to_string(), out, err),
    }
}

/// The debug-only grant stand-in: the coordinator's endpoint code, serving
/// the command it launches (and that command's descendants).
#[cfg(debug_assertions)]
fn grant_standin(n: usize, want: &str, fault: Option<&str>, argv: &[OsString]) -> ExitCode {
    use std::os::fd::AsRawFd as _;
    use std::os::unix::process::CommandExt as _;
    #[cfg(not(target_os = "linux"))]
    let _ = fault;
    let Some((program, args)) = argv.split_first() else {
        return fail("program_missing");
    };
    let ends = match swarmail_evals::grant::endpoints(n) {
        Ok(ends) => ends,
        Err(e) => return fail(e),
    };
    #[cfg(target_os = "linux")]
    if fault == Some("prequeue") {
        for (coordinator, _) in &ends {
            swarmail_evals::grant::prequeue(coordinator, want);
        }
    }
    let raws: Vec<_> = ends.iter().map(|(_, w)| w.as_raw_fd()).collect();
    let mut cmd = std::process::Command::new(program);
    cmd.args(args);
    unsafe { cmd.pre_exec(move || swarmail_evals::grant::place(&raws)) };
    let Ok(mut child) = cmd.spawn() else {
        return fail("program_missing");
    };
    let me = std::process::id();
    for (coordinator, worker) in ends {
        drop(worker);
        let want = want.to_string();
        #[cfg(target_os = "linux")]
        let fault = fault.map(str::to_string);
        std::thread::spawn(move || {
            #[cfg(target_os = "linux")]
            if let Some(fault) = fault {
                return swarmail_evals::grant::serve_faulty(coordinator, &want, &fault);
            }
            swarmail_evals::grant::serve(coordinator, me, &want);
        });
    }
    match child.wait() {
        Ok(status) => ExitCode::from(status.code().unwrap_or(2) as u8),
        Err(_) => fail("wait"),
    }
}

fn main() -> ExitCode {
    // A paid grant endpoint stays this process's own (part of #404).
    swarmail_evals::grant::seal_inherited();
    swarmail_evals::isolation::rearm_parent_death(std::process::id() == 1);
    std::panic::set_hook(Box::new(|_| {
        eprintln!("swarmail-evals: harness error: panicked");
    }));
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error)
            if matches!(
                error.kind(),
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
            ) =>
        {
            let code = error.exit_code();
            let _ = error.print();
            return ExitCode::from(code as u8);
        }
        Err(_) => {
            eprintln!("swarmail-evals: harness error: arguments_invalid");
            return ExitCode::from(2);
        }
    };
    // A trial's request is validated before any runtime exists. An isolated
    // one is handed to the bubblewrap controller and never runs the trial arm
    // in this process.
    let mut prepared = None;
    if let Cmd::Trial { .. } = &cli.command {
        // Bound to a name first: temporaries in a `match` scrutinee live to
        // the end of the `match`, and an isolated trial's whole controller
        // runs inside it. No standard-stream guard may outlive its statement.
        let outcome = prepare_trial(
            &cli.command,
            runner::selected_swarmail_bin(),
            &mut std::io::stdout(),
            &mut std::io::stderr(),
        );
        match outcome {
            Ok(Prepared::Run(req)) => prepared = Some(req),
            Ok(Prepared::Isolate {
                req,
                request,
                inner,
            }) => {
                // The controller builds its own current-thread runtime and
                // drives it from this, the main, thread: bwrap's
                // parent-death signal follows the thread that spawned it.
                let code = run_isolated(
                    &req,
                    &request,
                    &inner,
                    std::path::Path::new(isolation::BWRAP),
                    isolated_bounds(&req),
                    &mut std::io::stdout(),
                    &mut std::io::stderr(),
                );
                return ExitCode::from(code);
            }
            Err(code) => return ExitCode::from(code),
        }
    }
    #[cfg(debug_assertions)]
    if let Cmd::GrantStandin {
        endpoints,
        grant,
        fault,
        argv,
    } = &cli.command
    {
        return grant_standin(*endpoints, grant, fault.as_deref(), argv);
    }
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(_) => return fail("runtime unavailable"),
    };
    match cli.command {
        #[cfg(debug_assertions)]
        Cmd::GrantStandin { .. } => unreachable!("served above"),
        Cmd::ApiMcp { args } => {
            ExitCode::from(rt.block_on(swarmail_evals::apibench::api_mcp(&args)) as u8)
        }
        Cmd::Testexec { args } => {
            ExitCode::from(rt.block_on(swarmail_evals::testexec::testexec(&args)) as u8)
        }
        Cmd::ClientMatrix { args } => {
            ExitCode::from(rt.block_on(swarmail_evals::client_matrix::command(&args)))
        }
        Cmd::Baseline {
            config,
            output,
            dry_run,
            tier,
            authorized_product,
            resume,
            freshness_minutes,
            renewal_poll_seconds,
            confirm_cleanup,
            via_brokkr,
        } => rt.block_on(run_baseline(BaselineArgs {
            config,
            via_brokkr,
            output,
            dry_run,
            tier,
            authorized_product,
            resume,
            freshness_minutes,
            poll: Duration::from_secs(renewal_poll_seconds),
            confirm_cleanup,
        })),
        Cmd::AgentClaude {
            model,
            config,
            via_brokkr,
            paid_launch,
            launch_report,
            transcript,
        } => wrapper_result(
            "claude",
            model,
            config,
            via_brokkr.as_deref(),
            paid_launch.as_deref(),
            launch_report,
            transcript,
        ),
        Cmd::AgentCodex {
            model,
            config,
            via_brokkr,
            paid_launch,
            launch_report,
            transcript,
        } => wrapper_result(
            "codex",
            model,
            config,
            via_brokkr.as_deref(),
            paid_launch.as_deref(),
            launch_report,
            transcript,
        ),
        Cmd::AgentDsh {
            model,
            config,
            via_brokkr,
            paid_launch,
            launch_report,
            transcript,
        } => wrapper_result(
            "dsh",
            model,
            config,
            via_brokkr.as_deref(),
            paid_launch.as_deref(),
            launch_report,
            transcript,
        ),
        Cmd::PinInterpreted {
            runtime,
            runtime_version,
            package_root,
            entry,
        } => match swarmail_evals::interpreted::pin(
            &runtime,
            &runtime_version,
            &package_root,
            &entry,
        ) {
            Ok(pin) => {
                println!(
                    "{}",
                    serde_json::json!({
                        "executable": pin.entry_path(),
                        "cli_sha256": pin.identity(),
                        "interpreted": pin,
                    })
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                // A finite category from the pin module, never a path.
                eprintln!("swarmail-evals: pin refused: {e}");
                ExitCode::from(2)
            }
        },
        Cmd::FixtureHttpIsolated => match wrappers::isolated_helper() {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => fail("helper_setup_failed"),
        },
        Cmd::FixtureHttp => match wrappers::Inputs::environment() {
            Ok(inputs) => match rt.block_on(fixture_http::serve(inputs)) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => fail(e),
            },
            Err(e) => fail(e),
        },
        Cmd::Tasks => {
            let catalogue = tasks::catalogue();
            if let Err(e) = tasks::validate_catalogue(&catalogue) {
                return fail(e);
            }
            print_line(&Catalogue {
                schema_version: tasks::CATALOGUE_SCHEMA,
                tasks: catalogue,
            });
            ExitCode::SUCCESS
        }
        Cmd::Fixture {
            smtp,
            smtp_auth,
            swarmail_http,
            task,
            trial_id,
            seed,
            fixture_time,
        } => match rt.block_on(fixture::run_cli_with_auth(
            smtp,
            match swarmail_evals::mail::SmtpAuth::parse(&smtp_auth) {
                Some(a) => a,
                None => return fail("smtp_auth_invalid"),
            },
            swarmail_http,
            &task,
            &trial_id,
            match provenance::FixtureInputs::resolve(seed.as_deref(), fixture_time.as_deref()) {
                Ok(v) => v,
                Err(e) => return fail(e),
            },
        )) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => fail(e),
        },
        Cmd::Agent { name } => match name.as_str() {
            "null" => ExitCode::SUCCESS,
            "oracle" => {
                let env = match oracle::AgentEnv::from_env() {
                    Ok(env) => env,
                    Err(e) => return fail(e),
                };
                let solved = match std::env::var(oracle::ENV_COMPETITOR).ok() {
                    None => rt.block_on(oracle::run_oracle(&env)),
                    Some(name) => match mailsource::Competitor::from_target(&name) {
                        Some(kind) => rt
                            .block_on(oracle::run_oracle_competitor(&env, kind))
                            .map(|_| ()),
                        None => Err("unknown competitor".to_string()),
                    },
                };
                match solved {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(_) => {
                        eprintln!("swarmail-evals: harness error: oracle_failed");
                        ExitCode::from(1)
                    }
                }
            }
            other => fail(format!("no built-in agent named {other}")),
        },
        Cmd::Trial { .. } => {
            let req = prepared.take().expect("prepared before the runtime");
            let row = rt.block_on(runner::run_trial(req, None));
            print_line(&row);
            ExitCode::from(row.exit_code() as u8)
        }
        Cmd::Matrix {
            tasks: ids,
            tier,
            agents,
            trials,
            deadline_ms,
            concurrency,
            artifacts_dir,
            seed,
            fixture_time,
            brokkr,
            target,
            adapter,
            target_bin,
            sources,
            product,
            capture_tool_values,
            tool_sentinels,
        } => {
            if concurrency != 1 {
                eprintln!("swarmail-evals: harness error: concurrency_unsupported");
                return ExitCode::from(2);
            }
            let ids = match tasks::select_ids(&tasks::catalogue(), ids, tier) {
                Ok(ids) => ids,
                Err(e) => return fail(e),
            };
            let fixture = match provenance::FixtureInputs::resolve(
                seed.as_deref(),
                fixture_time.as_deref(),
            ) {
                Ok(v) => v,
                Err(e) => return fail(e),
            };
            let comparison = match target.as_deref() {
                None => None,
                Some(name) => {
                    if brokkr.is_some() {
                        return comparison_refusal(
                            "competitor_brokkr_unsupported: --brokkr and --target are exclusive",
                        );
                    }
                    let bound = match comparison::bind_inputs(
                        name,
                        adapter.as_deref(),
                        target_bin.as_deref(),
                        sources.as_deref(),
                        product.as_deref(),
                    ) {
                        Ok(bound) => bound,
                        Err(e) => return comparison_refusal(e),
                    };
                    if let Err(e) = bound.check_tasks(&ids) {
                        return comparison_refusal(e);
                    }
                    Some(bound)
                }
            };
            // The capture is admitted first and its root created last, after
            // every other admission: a refused matrix leaves no root behind.
            let capture = match capture_tool_values.zip(tool_sentinels) {
                None => None,
                Some((root, sentinels)) => {
                    match admit_capture(&root, &sentinels, target.as_deref()) {
                        Ok(sentinels) => Some((root, sentinels)),
                        Err(category) => {
                            eprintln!("swarmail-evals: harness error: {category}");
                            return ExitCode::from(2);
                        }
                    }
                }
            };
            if let Some(bin) = &brokkr
                && let Err(category) = brokkr_mode_admissible(
                    bin,
                    std::path::Path::new("."),
                    artifacts_dir.as_deref(),
                    deadline_ms,
                    &ids,
                )
            {
                eprintln!("swarmail-evals: harness error: {category}");
                return ExitCode::from(2);
            }
            let mut created = None;
            if let Some((root, sentinels)) = capture {
                match create_capture_root(&root) {
                    Ok(root) => {
                        created = Some(root.clone());
                        let _ = MATRIX_CAPTURE.set((root, sentinels));
                    }
                    Err(category) => {
                        eprintln!("swarmail-evals: harness error: {category}");
                        return ExitCode::from(2);
                    }
                }
            }
            let code = rt.block_on(matrix_with_target(
                ids,
                agents,
                trials,
                deadline_ms,
                fixture,
                artifacts_dir,
                brokkr,
                comparison,
            ));
            // A matrix refused before any trial left a record (`--trials 0`,
            // an unusable agents file, a later admission) leaves no root, so
            // the same path can be retried. `remove_dir` removes only an
            // empty directory: a root that holds a record is kept.
            if let Some(root) = created
                && code == ExitCode::from(2)
            {
                let _ = std::fs::remove_dir(&root);
            }
            code
        }
        Cmd::ComparisonContract {
            target,
            product,
            adapter,
            target_bin,
            sources,
            output,
        } => rt.block_on(run_comparison_contract(
            target, product, adapter, target_bin, sources, output,
        )),
        Cmd::ComparisonIndex {
            scratch,
            output,
            product,
            swarmail,
            mailpit,
            mailhog,
            mailslurper,
            adapter,
            head,
            eval_suite_command,
            eval_suite_status,
        } => match write_controls(
            &scratch,
            &output,
            &product,
            [
                ("swarmail", &swarmail),
                ("mailpit", &mailpit),
                ("mailhog", &mailhog),
                ("mailslurper", &mailslurper),
                ("adapter", &adapter),
            ],
            comparison::EvalSuite {
                command: eval_suite_command,
                head: head.clone(),
                status: eval_suite_status,
            },
            head,
        ) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => comparison_refusal(e),
        },
        Cmd::ComparisonCheck {
            mode,
            baseline,
            contracts,
            controls_dir,
            receipts,
            cost,
            identity,
            product,
            sources,
            repo,
        } => {
            let mode = match mode.as_str() {
                "dry-run" => comparison::Mode::DryRun,
                "evidence" => comparison::Mode::Evidence,
                _ => comparison::Mode::Measure,
            };
            let inputs = comparison::CheckInputs {
                baseline,
                contracts,
                controls_dir,
                receipts,
                cost,
                identity,
                product,
                sources,
                repo,
            };
            match comparison::check(&inputs, mode) {
                Ok(verified) if mode == comparison::Mode::DryRun => {
                    print!("{}", verified.dry_run_report());
                    ExitCode::SUCCESS
                }
                Ok(verified) => {
                    println!(
                        "comparison-check: every prerequisite holds for product {} ({} control rows)",
                        verified.product.id, verified.controls_rows
                    );
                    for item in &verified.pending {
                        println!("pending: {item}");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => comparison_refusal(e),
            }
        }
        Cmd::ComparisonCite { rows } => {
            let cited = comparison::read_regular(&rows, "rows")
                .and_then(|b| String::from_utf8(b).map_err(|_| "rows_not_utf8".to_string()))
                .and_then(|t| report::parse_comparison_rows(&t))
                .and_then(|r| report::cite_comparison(&r));
            match cited {
                Ok(v) => {
                    print_line(&v);
                    ExitCode::SUCCESS
                }
                Err(e) => comparison_refusal(format!("rows_uncitable: {e}")),
            }
        }
        Cmd::PublishTranscript { trial_dir } => {
            match artifacts::publish_transcript(
                &trial_dir,
                artifacts::AUTHORITY,
                &mut std::io::stdout().lock(),
            ) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("swarmail-evals: transcript refused: {e}");
                    ExitCode::from(2)
                }
            }
        }
        Cmd::SelectTranscripts { artifacts_dir } => {
            match artifacts::transcript_cohort(&artifacts_dir) {
                Ok(cohort) => {
                    print_line(&serde_json::json!({
                        "schema_version": 1,
                        "classes": swarmail_evals::transcript::select(&cohort),
                    }));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("swarmail-evals: transcript selection refused: {e}");
                    ExitCode::from(2)
                }
            }
        }
        Cmd::Check {
            task,
            state,
            artifacts_dir,
            matrix,
        } => {
            if task.is_none() && state.is_none() && artifacts_dir.is_some() != matrix.is_some() {
                let replay = match (artifacts_dir, matrix) {
                    (Some(root), None) => artifacts::resolve_root(&root)
                        .and_then(|real| artifacts::trial(&real))
                        .map(|v| vec![v.replay()]),
                    (None, Some(root)) => {
                        artifacts::resolve_root(&root).and_then(|real| artifacts::matrix(&real))
                    }
                    _ => unreachable!(),
                };
                return match replay {
                    Ok(rows) => {
                        for row in &rows {
                            print_line(row);
                        }
                        ExitCode::from(artifacts::replay_exit(&rows) as u8)
                    }
                    Err(_) => fail("artifact_evidence_invalid"),
                };
            }
            if artifacts_dir.is_some() || matrix.is_some() {
                return fail("check_arguments_invalid");
            }
            let (Some(task), Some(state)) = (task, state) else {
                return fail("check_arguments_invalid");
            };
            let Some(task) = tasks::find(&task) else {
                return fail(format!("unknown task {task}"));
            };
            let verdict = std::fs::read(&state)
                .map_err(|e| e.to_string())
                .and_then(|b| {
                    serde_json::from_slice::<state::Snapshot>(&b).map_err(|e| e.to_string())
                })
                .and_then(|snap| tasks::score(&task, &snap));
            match verdict {
                Ok(v) => {
                    print_line(&serde_json::json!({
                        "task": task.id,
                        "outcome": v.outcome,
                        "failure_class": v.failure_class,
                    }));
                    ExitCode::from(if v.outcome == Outcome::Pass { 0 } else { 1 })
                }
                Err(e) => {
                    // Only fixed contract metadata crosses the private diagnostic boundary.
                    if e.starts_with("snapshot schema ") {
                        eprintln!(
                            "swarmail-evals: unsupported snapshot schema version; expected {}",
                            state::SNAPSHOT_SCHEMA
                        );
                    }
                    print_line(&serde_json::json!({
                        "task": task.id,
                        "outcome": Outcome::HarnessError,
                        "failure_class": state::FailureClass::HarnessError,
                    }));
                    fail(format!("unscorable state (harness error): {e}"))
                }
            }
        }
        Cmd::Report {
            input,
            journal,
            evidence_dir,
            tool_values_from,
            page,
            usage_from,
        } => {
            if evidence_dir.is_some() && journal.is_none() {
                eprintln!("swarmail-evals: harness error: evidence_requires_journal");
                return ExitCode::from(2);
            }
            let text = if input == "-" {
                let mut s = String::new();
                match std::io::Read::read_to_string(&mut std::io::stdin(), &mut s) {
                    Ok(_) => s,
                    Err(e) => return fail(e),
                }
            } else {
                match std::fs::read_to_string(&input) {
                    Ok(s) => s,
                    Err(e) => return fail(format!("{input}: {e}")),
                }
            };
            match report::parse_rows(&text) {
                Ok(rows) => {
                    let joined = match journal.as_deref().map(|path| join_journal(path, &rows)) {
                        None => None,
                        Some(Ok(mut joined)) => {
                            if let Some(dir) = &evidence_dir {
                                swarmail_evals::journal::write_evidence(dir, &mut joined);
                                if let Some(captures) = &tool_values_from
                                    && let Err(category) = swarmail_evals::journal::write_values(
                                        dir,
                                        captures,
                                        &rows,
                                        &mut joined,
                                    )
                                {
                                    eprintln!("swarmail-evals: harness error: {category}");
                                    return ExitCode::from(2);
                                }
                            }
                            Some(joined)
                        }
                        Some(Err(category)) => {
                            eprintln!("swarmail-evals: harness error: {category}");
                            return ExitCode::from(2);
                        }
                    };
                    // A scored nested row is reported from its committed
                    // companion or not at all (AC6): never journal tokens.
                    let usage = match &usage_from {
                        Some(root) => artifacts::companions(root, &rows),
                        None if rows.iter().any(|r| {
                            r.outcome != swarmail_evals::tasks::Outcome::HarnessError
                                && swarmail_evals::usage::nested_profile(r).is_some()
                        }) =>
                        {
                            Err("nested_usage_requires_artifacts".into())
                        }
                        None => Ok(Default::default()),
                    };
                    let usage = match usage {
                        Ok(u) => u,
                        Err(category) => {
                            eprintln!(
                                "swarmail-evals: harness error: usage_unverified: {category}"
                            );
                            return ExitCode::from(2);
                        }
                    };
                    let report = report::report_with_usage(&rows, joined.as_ref(), &usage);
                    if let Some(path) = &page
                        && write_page(path, &report).is_err()
                    {
                        eprintln!("swarmail-evals: harness error: page_write_failed");
                        return ExitCode::from(2);
                    }
                    print_line(&report);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    if e.split_once(": ")
                        .is_some_and(|(_, reason)| reason.starts_with("schema_version "))
                    {
                        eprintln!(
                            "swarmail-evals: unsupported result schema version; expected {}",
                            runner::RESULT_SCHEMA
                        );
                    }
                    fail(e)
                }
            }
        }
    }
}

/// How an output path's parent is resolved before any primitive checks it:
/// [`artifacts::resolve_root`] in production, as for `--artifacts-dir`
/// and `--evidence-dir`, so a root-owned symlinked ancestor (macOS's
/// `/var`, `/tmp`) is followed and anything else refused.
type Resolve = fn(&std::path::Path) -> Result<PathBuf, String>;

/// A path's parent, `.` for a bare name.
fn parent_or_dot(path: &std::path::Path) -> &std::path::Path {
    match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => std::path::Path::new("."),
    }
}

/// Write the rendered page through the artifact publication primitive:
/// staged whole in a private (0600) temporary in the page's resolved
/// directory, then moved to its name with no clobber. The page is complete
/// or absent, never partial, and an existing file is never replaced.
fn write_page(path: &std::path::Path, report: &serde_json::Value) -> Result<(), String> {
    write_page_with(path, report, artifacts::resolve_root)
}

fn write_page_with(
    path: &std::path::Path,
    report: &serde_json::Value,
    resolve: Resolve,
) -> Result<(), String> {
    let dir = resolve(parent_or_dot(path))?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("page_name_invalid")?;
    let page = swarmail_evals::toolvalues::render_page(report);
    artifacts::publish(&dir, name, page.as_bytes()).map(|_| ())
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkerContext {
    cell: artifacts::PlannedCell,
    target: provenance::ExecutableIdentity,
    agent: provenance::AgentIdentity,
    /// A competitor target's executables (decision 0129 §4); absent for
    /// Swarmail, whose worker resolves its own as ever.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    competitor: Option<comparison::CompetitorContext>,
    /// A paid-baseline slot's launch binding (proposed 0137): the run's
    /// pinned digest, which must be the identity its row records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    paid: Option<runner::PaidLaunch>,
}
impl WorkerContext {
    fn apply(self, req: &mut TrialRequest) -> Result<(), String> {
        if self
            .paid
            .as_ref()
            .is_some_and(|p| self.agent.cli.as_ref().map(|c| &c.sha256) != Some(&p.cli_sha256))
        {
            return Err("worker_agent_context_invalid".into());
        }
        req.paid = self.paid.clone();
        req.matrix = Some(self.cell.coordinates.clone());
        req.trial_id = Some(self.cell.trial_id.clone());
        let expected = runner::make_provenance(req, None, None).agent;
        if expected.kind != self.agent.kind
            || expected.model != self.agent.model
            || expected.config_id != self.agent.config_id
            || expected.command != self.agent.command
            || expected.tool_surface != self.agent.tool_surface
        {
            return Err("worker_agent_context_invalid".into());
        }
        req.assigned_agent = Some(self.agent);
        let path = match &self.competitor {
            Some(c) => c.target_bin.clone(),
            None => runner::selected_swarmail_bin()?.ok_or("worker_target_missing")?,
        };
        req.competitor = self.competitor.as_ref().map(|c| c.plan()).transpose()?;
        let target = identity::TargetBuild {
            path,
            identity: self.target,
        };
        target.recheck()?;
        req.target_build = Some(target);
        let row = runner::refused_row(req, &self.cell.trial_id);
        artifacts::matches_cell(&row, &self.cell)?;
        Ok(())
    }
}

/// The trial seat's 1800 s less the trial's fixed startup and shutdown
/// budgets and the envelope's 300 s slack: a deadline above this cannot nest
/// inside the seat (decision 0119).
const BROKKR_SEAT_DEADLINE_MS: u64 = 1_200_000;

/// The refusals `matrix --brokkr` makes before any row exists: each is a fixed
/// category on stderr and exit 2 with no stdout.
fn brokkr_mode_admissible(
    bin: &std::path::Path,
    realm_dir: &std::path::Path,
    artifacts_dir: Option<&std::path::Path>,
    deadline_ms: Option<u64>,
    ids: &[String],
) -> Result<(), &'static str> {
    use std::os::unix::fs::PermissionsExt;
    if artifacts_dir.is_none() {
        return Err("brokkr_requires_artifacts");
    }
    let executable = bin.is_absolute()
        && std::fs::metadata(bin).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    let realm = std::fs::metadata(realm_dir.join(".brokkr/recipes/eval/bundle.json"))
        .is_ok_and(|m| m.is_file());
    if !executable || !realm {
        return Err("brokkr_realm_invalid");
    }
    // The trial seat's `kind: workspace` hands reach the candidate's tree and
    // nothing else: a root outside it would burn a slot after the engine
    // started, so it refuses before any spawn.
    if !artifacts_dir.is_some_and(|root| root_inside_realm(realm_dir, root)) {
        return Err("brokkr_artifacts_unreachable");
    }
    let longest = ids
        .iter()
        .filter_map(|id| tasks::find(id))
        .map(|task| deadline_ms.unwrap_or(task.deadline_ms))
        .max()
        .unwrap_or(0);
    if longest > BROKKR_SEAT_DEADLINE_MS {
        return Err("deadline_exceeds_seat");
    }
    Ok(())
}

/// A paid agent under `matrix --brokkr`: the realm's eval recipe must
/// declare every F5 bind (bounded read, fixed refusals).
fn brokkr_paid_admissible(realm_dir: &std::path::Path) -> Result<(), &'static str> {
    use std::io::Read;
    let mut text = String::new();
    std::fs::File::open(realm_dir.join(".brokkr/recipes/eval/bundle.json"))
        .and_then(|f| {
            f.take(artifacts::SMALL_LIMIT as u64)
                .read_to_string(&mut text)
        })
        .map_err(|_| "brokkr_realm_invalid")?;
    swarmail_evals::binds::declared(&text)
}

/// Whether the artifact root resolves, without creating anything, to a path
/// inside the realm directory (the current directory). The root need not
/// exist yet; a `..`, an unsafe link or an unresolvable ancestor is outside.
fn root_inside_realm(realm_dir: &std::path::Path, root: &std::path::Path) -> bool {
    let Ok(realm) = std::fs::canonicalize(realm_dir) else {
        return false;
    };
    let absolute = if root.is_absolute() {
        root.to_path_buf()
    } else {
        realm.join(root)
    };
    artifacts::resolve_root(&absolute).is_ok_and(|resolved| resolved.starts_with(&realm))
}

/// The matrix's wait on one worker, in milliseconds: the trial's own deadline
/// plus the runner's fixed startup and shutdown budgets and 300 s of slack
/// ([`isolation::TRIAL_GRACE_MS`], the grace the isolated controller shares).
fn direct_envelope_ms(deadline_ms: u64) -> u64 {
    deadline_ms.saturating_add(isolation::TRIAL_GRACE_MS)
}

/// In brokkr mode the envelope also carries the review (scoring) seat's 600 s budget
/// (decision 0119), so `trial_envelope_expired` there can only mean the engine
/// or the gate hung past its own seat timeout.
fn brokkr_envelope_ms(deadline_ms: u64) -> u64 {
    direct_envelope_ms(deadline_ms).saturating_add(600_000)
}

const MATRIX_OUTPUT_LIMIT: usize = 64 * 1024;
const MATRIX_OUTPUT_EOF_BOUND: Duration = Duration::from_secs(5);

struct CapturedOutput {
    bytes: Vec<u8>,
    overflow: bool,
}

struct ChildRun {
    row: Option<TrialResult>,
    interrupted: bool,
    failure: Option<String>,
    stop_admission: bool,
    elapsed_ms: u64,
    /// The worker reported its row after its own owned cleanup and did not
    /// say that cleanup was unproved (or no worker ever started). False means
    /// a descendant may survive: nothing may claim the slot's cleanup.
    cleanup_proved: bool,
}

fn install_matrix_signals()
-> std::io::Result<(tokio::signal::unix::Signal, tokio::signal::unix::Signal)> {
    #[cfg(test)]
    if std::env::var_os("EVAL_TEST_MATRIX_SIGNAL_SETUP_FAIL").is_some() {
        return Err(std::io::Error::other(
            "injected matrix signal setup failure",
        ));
    }
    let term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    let int = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())?;
    Ok((term, int))
}

#[cfg(test)]
const MATRIX_ADMISSION_HOLD_ENV: &str = "EVAL_TEST_MATRIX_ADMISSION_HOLD_DIR";
#[cfg(test)]
const MATRIX_FINAL_HOLD_ENV: &str = "EVAL_TEST_MATRIX_FINAL_HOLD_DIR";
#[cfg(test)]
const MATRIX_COMMIT_HOLD_ENV: &str = "EVAL_TEST_MATRIX_COMMIT_HOLD_DIR";
#[cfg(test)]
const MATRIX_PENDING_HOLD_ENV: &str = "EVAL_TEST_MATRIX_PENDING_HOLD_DIR";
#[cfg(test)]
const MATRIX_PENDING_HOLD_AT_ENV: &str = "EVAL_TEST_MATRIX_PENDING_HOLD_AT";
#[cfg(test)]
const MATRIX_SPAWN_HOLD_ENV: &str = "EVAL_TEST_MATRIX_SPAWN_HOLD_DIR";
#[cfg(test)]
const MATRIX_SIGNAL_LOG_ENV: &str = "EVAL_TEST_MATRIX_SIGNAL_LOG";
#[cfg(test)]
const MATRIX_TRIAL_START_ENV: &str = "EVAL_TEST_MATRIX_TRIAL_START";
#[cfg(test)]
const MATRIX_SIGNAL_OBSERVED_ENV: &str = "EVAL_TEST_MATRIX_SIGNAL_OBSERVED";
#[cfg(test)]
const MATRIX_OUTPUT_ACK_PENDING_ENV: &str = "EVAL_TEST_MATRIX_OUTPUT_ACK_PENDING";
#[cfg(test)]
const MATRIX_OUTPUT_TIMEOUT_ENV: &str = "EVAL_TEST_MATRIX_OUTPUT_TIMEOUT";
#[cfg(test)]
const MATRIX_EOF_TIMEOUT_ENV: &str = "EVAL_TEST_MATRIX_EOF_TIMEOUT";
#[cfg(test)]
const MATRIX_CHILD_REAPED_ENV: &str = "EVAL_TEST_MATRIX_CHILD_REAPED";
#[cfg(all(test, target_os = "linux"))]
const MATRIX_TRIALS_ENV: &str = "EVAL_TEST_MATRIX_TRIALS";
#[cfg(test)]
static MATRIX_PENDING_CHECKS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

#[cfg(test)]
fn matrix_test_event(env: &str, event: &str) {
    use std::io::Write as _;
    if let Some(path) = std::env::var_os(env)
        && let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
    {
        let _ = writeln!(file, "{event}");
    }
}

#[cfg(test)]
fn matrix_test_monotonic_nanos() -> u128 {
    let mut value = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: CLOCK_MONOTONIC writes the initialized timespec on success.
    let result = unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut value) };
    assert_eq!(
        result, 0,
        "CLOCK_MONOTONIC is available to the Linux test harness"
    );
    (value.tv_sec as u128) * 1_000_000_000 + value.tv_nsec as u128
}

#[cfg(test)]
async fn matrix_pending_test_hold() {
    let Some(dir) = std::env::var_os(MATRIX_PENDING_HOLD_ENV).map(PathBuf::from) else {
        return;
    };
    let check = MATRIX_PENDING_CHECKS.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    if std::env::var(MATRIX_PENDING_HOLD_AT_ENV)
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        != Some(check)
    {
        return;
    }
    // Separate observers acknowledge delivery without consuming the production
    // receivers. The real pending check must still observe its own queued event.
    let mut observed_term =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("probe TERM subscription");
    let mut observed_int =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())
            .expect("probe INT subscription");
    if std::fs::create_dir_all(&dir).is_err()
        || std::fs::write(dir.join("entered"), check.to_string()).is_err()
    {
        return;
    }
    while !dir.join("release").exists() {
        tokio::select! {
            biased;
            _ = observed_term.recv() => { let _ = std::fs::write(dir.join("signal-term"),b"queued");},
            _ = observed_int.recv() => { let _ = std::fs::write(dir.join("signal-int"),b"queued");},
            _ = tokio::time::sleep(Duration::from_millis(5)) => {},
        }
    }
}

#[cfg(test)]
async fn matrix_spawn_test_hold() {
    let Some(dir) = std::env::var_os(MATRIX_SPAWN_HOLD_ENV).map(PathBuf::from) else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_err()
        || std::fs::write(dir.join("entered"), b"child retained after spawn").is_err()
    {
        return;
    }
    while !dir.join("release").exists() {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

#[cfg(test)]
async fn matrix_test_hold(
    env: &str,
    term: &mut tokio::signal::unix::Signal,
    int: &mut tokio::signal::unix::Signal,
    interrupted: &mut bool,
) {
    let Some(dir) = std::env::var_os(env).map(PathBuf::from) else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    if std::fs::write(dir.join("entered"), b"waiting").is_err() {
        return;
    }
    while !dir.join("release").exists() {
        tokio::select! {
            biased;
            _ = term.recv() => {
                *interrupted = true;
                let _ = std::fs::write(dir.join("signal-term"), b"seen");
            },
            _ = int.recv() => {
                *interrupted = true;
                let _ = std::fs::write(dir.join("signal-int"), b"seen");
            },
            _ = tokio::time::sleep(Duration::from_millis(10)) => {},
        }
    }
}

async fn pending_matrix_signal(
    term: &mut tokio::signal::unix::Signal,
    int: &mut tokio::signal::unix::Signal,
) -> Option<i32> {
    #[cfg(test)]
    matrix_pending_test_hold().await;
    tokio::select! {
        biased;
        _ = term.recv() => Some(libc::SIGTERM),
        _ = int.recv() => Some(libc::SIGINT),
        _ = tokio::task::yield_now() => None,
    }
}

fn matrix_slot<'a>(
    ids: &'a [String],
    specs: &'a [report::AgentSpec],
    trials: u32,
    index: usize,
) -> (&'a str, &'a report::AgentSpec) {
    let repetitions = trials as usize;
    let per_task = specs.len() * repetitions;
    let task_index = index / per_task;
    let within_task = index % per_task;
    let agent_index = within_task / repetitions;
    (&ids[task_index], &specs[agent_index])
}

#[allow(clippy::too_many_arguments)]
fn assigned_cell(
    ids: &[String],
    specs: &[report::AgentSpec],
    trials: u32,
    index: usize,
    master: &provenance::FixtureInputs,
    matrix_id: &str,
    deadline_ms: Option<u64>,
    nominal: Option<&artifacts::Nominal>,
) -> artifacts::PlannedCell {
    let (task, spec) = matrix_slot(ids, specs, trials, index);
    let coordinates = artifacts::Nominal::coordinates(
        nominal,
        matrix_id,
        &master.seed,
        (
            index / (specs.len() * trials as usize),
            (index / trials as usize) % specs.len(),
            index % trials as usize,
        ),
    );
    let mut fixture = master.clone();
    fixture.seed = coordinates
        .cell_seed(task, &spec.label)
        .expect("validated master seed");
    artifacts::PlannedCell {
        trial_id: runner::new_trial_id(),
        task: task.into(),
        agent: spec.label.clone(),
        fixture,
        coordinates,
        deadline_ms: deadline_ms
            .unwrap_or_else(|| tasks::find(task).expect("validated task").deadline_ms),
    }
}
fn cell_request(
    cell: &artifacts::PlannedCell,
    spec: &report::AgentSpec,
    target: Option<&identity::TargetBuild>,
) -> TrialRequest {
    TrialRequest {
        task: Some(cell.task.clone()),
        agent: Some(cell.agent.clone()),
        argv: spec.argv.iter().map(OsString::from).collect(),
        deadline_ms: Some(cell.deadline_ms),
        fixture: cell.fixture.clone(),
        matrix: Some(cell.coordinates.clone()),
        trial_id: Some(cell.trial_id.clone()),
        agent_model: spec.model.clone(),
        agent_config_id: spec.config_id.clone(),
        public_argv: spec.public_argv,
        wrapper_profile: spec.wrapper_profile,
        target_build: target.cloned(),
        ..Default::default()
    }
}
struct MatrixEvidence {
    root: PathBuf,
    plan: artifacts::Binding,
    metadata: Vec<artifacts::Binding>,
    failed: bool,
}
impl MatrixEvidence {
    fn start(root: &std::path::Path, plan: &artifacts::MatrixPlan) -> Result<Self, String> {
        artifacts::validate_plan(plan)?;
        let root = &artifacts::resolve_root(root)?;
        artifacts::ensure_root(root)?;
        let root = artifacts::create_private_dir(root, &plan.matrix_id)?;
        artifacts::create_private_dir(&root, "trials")?;
        let binding = artifacts::publish(
            &root,
            "matrix-plan.json",
            &artifacts::encode(plan, artifacts::PLAN_LIMIT)?,
        )?;
        Ok(Self {
            root,
            plan: binding,
            metadata: Vec::new(),
            failed: false,
        })
    }
    fn committed(&mut self, req: &TrialRequest, row: &TrialResult) {
        if self.failed {
            return;
        }
        let trials = self.root.join("trials");
        let leaf = trials.join(&row.trial_id);
        let result = (|| {
            match std::fs::symlink_metadata(&leaf) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    artifacts::retain_trial(&trials, row, None, None, None)?;
                }
                Err(_) => return Err("artifact_unavailable".into()),
                Ok(_) => {}
            }
            let retained = artifacts::trial(&leaf)?;
            if retained.row != *row || req.trial_id.as_deref() != Some(row.trial_id.as_str()) {
                return Err("artifact_commit_conflict".into());
            }
            artifacts::metadata_binding(&self.root, &row.trial_id)
        })();
        match result {
            Ok(binding) => self.metadata.push(binding),
            Err(_) => {
                self.failed = true;
                eprintln!("swarmail-evals: artifact_publication_failed");
            }
        }
    }
    fn finish(self, matrix_id: &str, total: usize) -> Result<(), String> {
        if self.failed || self.metadata.len() != total {
            return Err("matrix_incomplete".into());
        }
        let index = artifacts::MatrixIndex {
            schema_version: 1,
            matrix_id: matrix_id.into(),
            plan: self.plan,
            metadata: self.metadata,
        };
        artifacts::publish(
            &self.root,
            "matrix.json",
            &artifacts::encode(&index, artifacts::PLAN_LIMIT)?,
        )?;
        Ok(())
    }
}

struct OutputMessage {
    bytes: Vec<u8>,
    ack: tokio::sync::oneshot::Sender<Result<(), String>>,
}

struct OutputWriter {
    tx: std::sync::mpsc::SyncSender<OutputMessage>,
    wake: std::sync::Arc<tokio::sync::Notify>,
    /// A comparison matrix writes schema 3 rows: each worker result is
    /// converted at this one chokepoint, so no native row reaches the output.
    convert: Option<comparison::RowConverter>,
}

fn start_output_writer() -> OutputWriter {
    start_output_writer_to(None)
}

fn start_output_writer_to(file: Option<std::fs::File>) -> OutputWriter {
    let (tx, rx) = std::sync::mpsc::sync_channel::<OutputMessage>(1);
    let wake = std::sync::Arc::new(tokio::sync::Notify::new());
    let thread_wake = wake.clone();
    std::thread::spawn(move || {
        let mut out: Box<dyn Write + Send> = match file {
            Some(file) => Box::new(file),
            None => Box::new(std::io::stdout()),
        };
        while let Ok(message) = rx.recv() {
            thread_wake.notify_one();
            let result = out
                .write_all(&message.bytes)
                .and_then(|_| out.flush())
                .map_err(|_| "stdout write failed".to_string());
            let failed = result.is_err();
            let _ = message.ack.send(result);
            if failed {
                break;
            }
        }
    });
    OutputWriter {
        tx,
        wake,
        convert: None,
    }
}

#[cfg(test)]
fn stdout_would_block(_payload: usize) -> bool {
    #[cfg(target_os = "linux")]
    {
        // Pipe pages can be exhausted before the nominal byte capacity. Poll
        // observes that pressure without changing descriptor flags or draining.
        let mut fd = libc::pollfd {
            fd: libc::STDOUT_FILENO,
            events: libc::POLLOUT,
            revents: 0,
        };
        (unsafe { libc::poll(&mut fd, 1, 0) }) == 0
    }
    #[cfg(not(target_os = "linux"))]
    true
}

/// `Some(signal)` means the row is not queued yet and the caller must first
/// apply cancellation to that uncommitted slot. A queued row is immutable.
async fn write_row(
    row: &TrialResult,
    writer: &OutputWriter,
    term: &mut tokio::signal::unix::Signal,
    int: &mut tokio::signal::unix::Signal,
    interrupted: &mut bool,
) -> Result<Option<i32>, String> {
    if let Some(signal) = pending_matrix_signal(term, int).await {
        return Ok(Some(signal));
    }
    let mut bytes = match &writer.convert {
        Some(convert) => {
            serde_json::to_vec(&convert.convert(row)?).expect("comparison row serializes")
        }
        None => serde_json::to_vec(row).expect("trial result serializes"),
    };
    bytes.push(b'\n');
    #[cfg(test)]
    let queued_len = bytes.len();
    #[cfg(test)]
    let (ack_tx, mut ack_rx) = tokio::sync::oneshot::channel();
    #[cfg(not(test))]
    let (ack_tx, ack_rx) = tokio::sync::oneshot::channel();
    #[cfg(test)]
    let mut ack_pending_recorded = false;
    #[cfg(test)]
    let ack_pending = std::future::poll_fn(|cx| {
        let result = std::pin::Pin::new(&mut ack_rx).poll(cx);
        if result.is_pending() && !ack_pending_recorded && stdout_would_block(queued_len) {
            matrix_test_event(
                MATRIX_OUTPUT_ACK_PENDING_ENV,
                "writer acknowledgement is pending",
            );
            ack_pending_recorded = true;
        } else if result.is_pending() && !ack_pending_recorded {
            let waker = cx.waker().clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(5)).await;
                waker.wake();
            });
        }
        result
    });
    #[cfg(test)]
    tokio::pin!(ack_pending);
    #[cfg(not(test))]
    let mut ack_pending = ack_rx;
    let mut message = Some(OutputMessage { bytes, ack: ack_tx });
    loop {
        match writer
            .tx
            .try_send(message.take().expect("message remains until queued"))
        {
            Ok(()) => break,
            Err(std::sync::mpsc::TrySendError::Disconnected(_)) => {
                return Err("stdout writer stopped".into());
            }
            Err(std::sync::mpsc::TrySendError::Full(returned)) => {
                message = Some(returned);
                tokio::select! {
                    biased;
                    _ = term.recv() => return Ok(Some(libc::SIGTERM)),
                    _ = int.recv() => return Ok(Some(libc::SIGINT)),
                    _ = writer.wake.notified() => {},
                }
            }
        }
    }
    let deadline = tokio::time::Instant::now() + MATRIX_OUTPUT_EOF_BOUND;
    loop {
        tokio::select! {
            biased;
            _ = term.recv() => {
                *interrupted = true;
                #[cfg(test)]
                matrix_test_event(MATRIX_SIGNAL_LOG_ENV, "write-term");
            },
            _ = int.recv() => {
                *interrupted = true;
                #[cfg(test)]
                matrix_test_event(MATRIX_SIGNAL_LOG_ENV, "write-int");
            },
            result = &mut ack_pending => {
                result.map_err(|_| "stdout writer vanished".to_string())??;
                return Ok(None);
            }
            _ = tokio::time::sleep_until(deadline) => {
                #[cfg(test)]
                matrix_test_event(MATRIX_OUTPUT_TIMEOUT_ENV, "stdout made no progress for five seconds");
                return Err("stdout made no progress for five seconds".into());
            },
        }
    }
}

fn matching_trial_row(
    captured: CapturedOutput,
    status: std::process::ExitStatus,
    id: &str,
    spec: &report::AgentSpec,
    interrupted: bool,
) -> Result<TrialResult, String> {
    if captured.overflow {
        return Err("trial result output exceeded 64 KiB".into());
    }
    let row_bytes = captured
        .bytes
        .strip_suffix(b"\n")
        .unwrap_or(&captured.bytes);
    if row_bytes.is_empty() || row_bytes.contains(&b'\n') || row_bytes.contains(&b'\r') {
        return Err("trial_result_line_invalid".into());
    }
    let row: TrialResult =
        serde_json::from_slice(row_bytes).map_err(|_| "trial_result_json_invalid")?;
    row.validate().map_err(|_| "trial_result_schema_invalid")?;
    if row.task.as_deref() != Some(id) || row.agent.as_deref() != Some(spec.label.as_str()) {
        return Err("trial result labels do not match the requested task and agent".into());
    }
    if !interrupted && status.code() != Some(row.exit_code()) {
        return Err(format!(
            "trial exit {:?} does not match result outcome {}",
            status.code().or_else(|| status.signal().map(|s| -s)),
            row.exit_code()
        ));
    }
    Ok(row)
}

async fn capture_stdout<R: tokio::io::AsyncRead + Unpin>(
    mut reader: R,
) -> std::io::Result<CapturedOutput> {
    let mut bytes = Vec::with_capacity(MATRIX_OUTPUT_LIMIT);
    let mut overflow = false;
    let mut chunk = [0_u8; 8192];
    loop {
        let count = reader.read(&mut chunk).await?;
        if count == 0 {
            break;
        }
        let remaining = MATRIX_OUTPUT_LIMIT.saturating_sub(bytes.len());
        let kept = remaining.min(count);
        bytes.extend_from_slice(&chunk[..kept]);
        overflow |= kept != count;
    }
    Ok(CapturedOutput { bytes, overflow })
}

async fn matrix_envelope(at: tokio::time::Instant) {
    #[cfg(test)]
    if let Some(path) = std::env::var_os("EVAL_TEST_MATRIX_ENVELOPE_RELEASE") {
        let path = PathBuf::from(path);
        while !path.exists() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        return;
    }
    tokio::time::sleep_until(at).await;
}

// Only these complete harness-authored categories cross the worker boundary.
// All other stderr bytes are drained and discarded (#196), including long lines.
async fn capture_worker_category<R: tokio::io::AsyncRead + Unpin>(
    mut reader: R,
) -> std::io::Result<Option<&'static str>> {
    let mut chunk = [0u8; 8192];
    let mut line = Vec::with_capacity(128);
    let mut oversized = false;
    let mut category = None;
    loop {
        let n = reader.read(&mut chunk).await?;
        if n == 0 {
            return Ok(category);
        }
        for &byte in &chunk[..n] {
            if byte == b'\n' {
                if !oversized {
                    for name in [
                        "concurrent_trials_refused",
                        "trial_admission_unavailable",
                        "trial_cleanup_unproved",
                    ] {
                        if line == format!("swarmail-evals: harness error: {name}").as_bytes()
                            && (category.is_none() || name == "trial_cleanup_unproved")
                        {
                            category = Some(name);
                        }
                    }
                }
                line.clear();
                oversized = false;
            } else if line.len() < 128 && !oversized {
                line.push(byte);
            } else {
                oversized = true;
            }
        }
    }
}

fn signal_trial(pid: u32) -> Result<(), String> {
    if unsafe { libc::kill(pid as i32, libc::SIGTERM) } == 0 {
        return Ok(());
    }
    let e = std::io::Error::last_os_error();
    if e.raw_os_error() == Some(libc::ESRCH) {
        Ok(())
    } else {
        Err("trial_signal_failed".into())
    }
}

/// The matrix's value-capture plan (decision 0119 §4), set once before any
/// trial: the fresh private root and the sentinel file, both absolute.
static MATRIX_CAPTURE: std::sync::OnceLock<(PathBuf, PathBuf)> = std::sync::OnceLock::new();

/// Admit `matrix --capture-tool-values` without touching the disk: a
/// Swarmail target only, a readable sentinel file (returned canonical), and
/// a root that does not exist yet under a parent the artifact rules admit
/// (an existing directory, no symlinked component).
fn admit_capture(
    root: &std::path::Path,
    sentinels: &std::path::Path,
    target: Option<&str>,
) -> Result<PathBuf, &'static str> {
    if target.is_some_and(|t| t != "swarmail") {
        return Err("capture_requires_swarmail_target");
    }
    let sentinels = std::fs::canonicalize(sentinels).map_err(|_| "tool_sentinels_unreadable")?;
    swarmail_evals::toolvalues::read_sentinels(&sentinels)
        .map_err(|_| "tool_sentinels_unreadable")?;
    if std::fs::symlink_metadata(root).is_ok() {
        return Err("capture_root_exists");
    }
    capture_parent(root)?;
    Ok(sentinels)
}

/// The real parent a capture root is created in: resolved as an artifact
/// root is ([`Resolve`]), then checked by [`artifacts::safe_root`].
fn capture_parent(root: &std::path::Path) -> Result<PathBuf, &'static str> {
    capture_parent_with(root, artifacts::resolve_root)
}

fn capture_parent_with(root: &std::path::Path, resolve: Resolve) -> Result<PathBuf, &'static str> {
    let parent = resolve(parent_or_dot(root)).map_err(|_| "capture_root_unavailable")?;
    artifacts::safe_root(&parent).map_err(|_| "capture_root_unavailable")?;
    Ok(parent)
}

/// Create the admitted capture root, once every other admission has
/// passed: one new 0700 directory in its real parent, never an existing
/// one, then checked again by [`artifacts::safe_root`]. A root that cannot
/// be finished is removed again, never left half made.
fn create_capture_root(root: &std::path::Path) -> Result<PathBuf, &'static str> {
    create_capture_root_with(root, artifacts::resolve_root)
}

fn create_capture_root_with(
    root: &std::path::Path,
    resolve: Resolve,
) -> Result<PathBuf, &'static str> {
    create_capture_root_finished_by(root, resolve, finish_capture_root)
}

/// Finish a just-created capture root: mode 0700, checked by
/// [`artifacts::safe_root`], and its absolute real path, the one a worker
/// is handed (a brokkr trial seat's working directory is not the matrix's).
fn finish_capture_root(path: &std::path::Path) -> Result<PathBuf, &'static str> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
        .map_err(|_| "capture_root_unavailable")?;
    artifacts::safe_root(path).map_err(|_| "capture_root_unavailable")?;
    std::fs::canonicalize(path).map_err(|_| "capture_root_unavailable")
}

fn create_capture_root_finished_by(
    root: &std::path::Path,
    resolve: Resolve,
    finish: fn(&std::path::Path) -> Result<PathBuf, &'static str>,
) -> Result<PathBuf, &'static str> {
    use std::os::unix::fs::DirBuilderExt;
    let parent = capture_parent_with(root, resolve)?;
    let name = root.file_name().ok_or("capture_root_unavailable")?;
    let path = parent.join(name);
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&path)
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => "capture_root_exists",
            _ => "capture_root_unavailable",
        })?;
    let finished = finish(&path);
    if finished.is_err() {
        let _ = std::fs::remove_dir(&path);
    }
    finished
}

/// The one argument list (after the `trial` subcommand) a `swarmail-evals trial` worker is given, whether
/// the matrix spawns it directly or writes it into a brokkr slot's request.
fn trial_args(
    id: &str,
    spec: &report::AgentSpec,
    argv: &[OsString],
    deadline_ms: Option<u64>,
    context: Option<&WorkerContext>,
    retention: Option<&std::path::Path>,
    bin: &std::path::Path,
) -> Result<Vec<OsString>, &'static str> {
    let _ = bin;
    let mut args: Vec<OsString> = ["--task", id, "--agent", spec.label.as_str()]
        .into_iter()
        .map(OsString::from)
        .collect();
    if let Some((root, sentinels)) = MATRIX_CAPTURE.get() {
        args.extend([
            "--capture-tool-values".into(),
            root.into(),
            "--tool-sentinels".into(),
            sentinels.into(),
        ]);
    }
    if let Some(ms) = deadline_ms {
        args.extend(["--deadline-ms".into(), ms.to_string().into()]);
    }
    if let Some(context) = context {
        args.extend([
            "--seed".into(),
            context.cell.fixture.seed.clone().into(),
            "--fixture-time".into(),
            context.cell.fixture.fixture_time.clone().into(),
        ]);
        let bytes = artifacts::encode(context, artifacts::SMALL_LIMIT)
            .map_err(|_| "worker_context_invalid")?;
        args.extend([
            "--worker-context".into(),
            String::from_utf8(bytes).expect("JSON UTF-8").into(),
        ]);
        if let Some(root) = retention {
            args.extend(["--artifacts-dir".into(), root.into()]);
        }
    }
    #[cfg(test)]
    if std::env::var_os("EVAL_TEST_MATRIX_SYNTHETIC_ROW").is_some()
        && let Some(context) = context
    {
        let req = TrialRequest {
            task: Some(id.into()),
            agent: Some(spec.label.clone()),
            fixture: context.cell.fixture.clone(),
            matrix: Some(context.cell.coordinates.clone()),
            deadline_ms: Some(context.cell.deadline_ms),
            trial_id: Some(context.cell.trial_id.clone()),
            assigned_agent: Some(context.agent.clone()),
            target_build: Some(identity::TargetBuild {
                path: bin.into(),
                identity: context.target.clone(),
            }),
            ..Default::default()
        };
        let mut error = runner::refused_row(&req, &context.cell.trial_id);
        error.wall_time_ms = 1;
        let mut pass = error.clone();
        pass.outcome = Outcome::Pass;
        pass.failure_class = None;
        pass.agent_exit_status = Some(0);
        pass.wall_time_ms = 1;
        args.extend([
            "--test-error-row".into(),
            serde_json::to_string(&error).unwrap().into(),
            "--test-pass-row".into(),
            serde_json::to_string(&pass).unwrap().into(),
        ]);
    }
    if let Some(model) = &spec.model {
        args.extend(["--agent-model".into(), model.into()]);
    }
    if let Some(config) = &spec.config_id {
        args.extend(["--agent-config-id".into(), config.into()]);
    }
    if spec.public_argv {
        args.push("--public-argv".into());
    }
    if let Some(profile) = spec.wrapper_profile {
        args.extend(["--wrapper-profile".into(), profile.name().into()]);
    }
    if !argv.is_empty() {
        args.push("--".into());
        args.extend(argv.iter().cloned());
    }
    Ok(args)
}

/// A brokkr-mode slot (decision 0119): the private directory the matrix
/// created for one trial and the request file inside it.
struct BrokkrSlot {
    bin: PathBuf,
    dir: PathBuf,
    request: PathBuf,
}

const SLOT_ROW_LIMIT: usize = 64 * 1024;

/// Create `<matrix>/slots/<trial_id>/` and write the exclusive `request.json`
/// the recipe's scripts read: the same argument list the direct worker gets,
/// plus the absolute paths the seat needs. Everything is a fixed category.
#[allow(clippy::too_many_arguments)]
fn prepare_brokkr_slot(
    brokkr: &std::path::Path,
    exe: &std::path::Path,
    swarmail: &std::path::Path,
    trial_id: &str,
    args: &[OsString],
    trials_root: &std::path::Path,
) -> Result<BrokkrSlot, String> {
    let matrix_root = trials_root.parent().ok_or("slot_unavailable")?;
    let slots = match artifacts::create_private_dir(matrix_root, "slots") {
        Ok(path) => path,
        Err(_) if matrix_root.join("slots").is_dir() => matrix_root.join("slots"),
        Err(_) => return Err("slot_unavailable".into()),
    };
    let dir = artifacts::create_private_dir(&slots, trial_id)
        .map_err(|_| "slot_unavailable".to_string())?;
    let text = |p: &std::path::Path| p.to_str().map(str::to_owned).ok_or("request_unwritable");
    let args = args
        .iter()
        .map(|a| a.to_str().map(str::to_owned).ok_or("request_unwritable"))
        .collect::<Result<Vec<_>, _>>()?;
    let request = serde_json::json!({
        "schema_version": 1,
        "trial_id": trial_id,
        "slot": text(&dir)?,
        "trials_root": text(trials_root)?,
        "evals_bin": text(exe)?,
        "swarmail_bin": text(swarmail)?,
        "args": args,
    });
    let bytes = artifacts::encode(&request, artifacts::SMALL_LIMIT)
        .map_err(|_| "request_unwritable".to_string())?;
    artifacts::publish(&dir, "request.json", &bytes).map_err(|_| "request_unwritable")?;
    Ok(BrokkrSlot {
        bin: brokkr.into(),
        request: dir.join("request.json"),
        dir,
    })
}

/// What the recipe's seats left in a slot, read through the fixed-name,
/// no-symlink, bounded reader. The worker's own exit status is not an input:
/// the slot's `exit` file is the trial's.
struct SlotOutput {
    row: CapturedOutput,
    exit: i32,
    score: GateVerdict,
    stderr: Vec<u8>,
}

/// What the review (scoring) gate left. `Missing` means the gate never ruled (the file is
/// absent, unreadable, malformed, not one line, or names no `business` verdict
/// of the closed vocabulary); `Ruled` carries the business replay it wrote,
/// which may still lie outside what the row agrees with.
#[derive(Debug, PartialEq, Eq)]
enum GateVerdict {
    Missing,
    Ruled(Business),
}

/// The gate's replay of the app's retained state, and nothing else: it is not
/// the trial's outcome (the row's precedence also holds infrastructure and the
/// deadline, accepted 0055 section 2 and 0071 section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Business {
    Pass,
    Fail,
    Unscorable,
}

/// The gate's verdict file is exactly one JSON line with a `business` string of
/// the closed vocabulary. The revision-2 `outcome` key is not read.
fn gate_verdict(bytes: &[u8]) -> GateVerdict {
    let body = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    if body.contains(&b'\n') {
        return GateVerdict::Missing;
    }
    let business = serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|v| match v.get("business")?.as_str()? {
            "pass" => Some(Business::Pass),
            "fail" => Some(Business::Fail),
            "unscorable" => Some(Business::Unscorable),
            _ => None,
        });
    business.map_or(GateVerdict::Missing, GateVerdict::Ruled)
}

fn read_slot(dir: &std::path::Path) -> Result<SlotOutput, &'static str> {
    let row =
        artifacts::read_file(dir, "row.json", SLOT_ROW_LIMIT).map_err(|_| "trial_row_missing")?;
    let exit = artifacts::read_file(dir, "exit", 16)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .and_then(|t| t.trim().parse::<i32>().ok())
        .filter(|code| (0..=2).contains(code))
        .ok_or("trial_row_missing")?;
    // The gate must have ruled on this row and nothing else may stand in for
    // it: a verdict that is absent, unreadable, malformed or not one line is
    // `Missing` (`score_missing`), distinct from one that disagrees.
    let score = artifacts::read_file(dir, "score.json", 4096)
        .map_or(GateVerdict::Missing, |b| gate_verdict(&b));
    let stderr = artifacts::read_file(dir, "trial.stderr", SLOT_ROW_LIMIT).unwrap_or_default();
    Ok(SlotOutput {
        row: CapturedOutput {
            bytes: row,
            overflow: false,
        },
        exit,
        score,
        stderr,
    })
}

/// The slot category for a gate verdict against the row, if any: the agreement
/// table (spec, "Revision 3"). The row's own class shows which precedence leg
/// decided it, because a task's business `failure_class` is never `budget` or
/// `harness_error` (`tasks.rs`) and only the deadline leg yields `fail/budget`.
///
/// | row                      | agreeing business replay          |
/// |--------------------------|-----------------------------------|
/// | `pass`                   | `pass`                            |
/// | `fail`, class not budget | `fail`                            |
/// | `fail`/`budget`          | `pass` or `fail`, not `unscorable`|
/// | `harness_error`          | any ruled replay                  |
///
/// A committed `fail/budget` or `harness_error` row is never rewritten.
fn gate_refusal(verdict: &GateVerdict, row: &TrialResult) -> Option<&'static str> {
    let GateVerdict::Ruled(business) = verdict else {
        return Some("score_missing");
    };
    let agrees = match (row.outcome, row.failure_class) {
        (Outcome::Pass, _) => *business == Business::Pass,
        (Outcome::Fail, Some(state::FailureClass::Budget)) => *business != Business::Unscorable,
        (Outcome::Fail, _) => *business == Business::Fail,
        (Outcome::HarnessError, _) => true,
    };
    (!agrees).then_some("score_mismatch")
}

async fn drain_discard<R: tokio::io::AsyncRead + Unpin>(
    mut reader: R,
) -> std::io::Result<CapturedOutput> {
    let mut chunk = [0_u8; 8192];
    while reader.read(&mut chunk).await? != 0 {}
    Ok(CapturedOutput {
        bytes: Vec::new(),
        overflow: false,
    })
}

#[allow(clippy::too_many_arguments)]
async fn run_child_assigned(
    exe: &std::path::Path,
    bin: &std::path::Path,
    id: &str,
    spec: &report::AgentSpec,
    argv: &[OsString],
    deadline_ms: Option<u64>,
    context: Option<&WorkerContext>,
    retention: Option<&std::path::Path>,
    brokkr: Option<&std::path::Path>,
    term: &mut tokio::signal::unix::Signal,
    int: &mut tokio::signal::unix::Signal,
) -> ChildRun {
    let started = Instant::now();
    #[cfg(test)]
    if let Some(path) = std::env::var_os(MATRIX_TRIAL_START_ENV) {
        let _ = std::fs::write(path, matrix_test_monotonic_nanos().to_string());
    }
    let refused = |failure: &str| ChildRun {
        row: None,
        interrupted: false,
        failure: Some(failure.into()),
        stop_admission: false,
        elapsed_ms: 0,
        cleanup_proved: true,
    };
    let args = match trial_args(id, spec, argv, deadline_ms, context, retention, bin) {
        Ok(args) => args,
        Err(failure) => return refused(failure),
    };
    // A paid slot on the host (part of #404): one grant endpoint per
    // expected agent, served by this coordinator alone. A recipe slot has
    // no grant; its wrappers prove the seat's read-only binds instead.
    let grants = match context.and_then(|c| c.paid.as_ref()) {
        Some(paid) if brokkr.is_none() => {
            let n = tasks::find(id).map_or(1, |t| t.agent_count as usize);
            match swarmail_evals::grant::endpoints(n) {
                Ok(ends) => Some((
                    ends,
                    swarmail_evals::grant::want(&paid.cli_sha256, paid.valid_through),
                )),
                Err(failure) => return refused(&failure),
            }
        }
        _ => None,
    };
    #[cfg(test)]
    let bypass_wait = std::env::var_os("EVAL_TEST_MATRIX_BYPASS_WAIT").is_some();
    #[cfg(not(test))]
    let bypass_wait = false;
    let mut slot = None;
    let mut cmd;
    let _runtime;
    if let Some(brokkr) = brokkr {
        let slot_result = match (context, retention) {
            (Some(context), Some(trials_root)) => {
                prepare_brokkr_slot(brokkr, exe, bin, &context.cell.trial_id, &args, trials_root)
            }
            _ => Err("slot_unavailable".into()),
        };
        let prepared = match slot_result {
            Ok(prepared) => prepared,
            Err(failure) => return refused(&failure),
        };
        cmd = Command::new(&prepared.bin);
        cmd.process_group(0)
            .args(["run", "--recipe", "eval", "--feature"])
            .arg({
                let mut feature = OsString::from("swarmail-eval-request: ");
                feature.push(&prepared.request);
                feature
            })
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(!bypass_wait);
        slot = Some(prepared);
        _runtime = None;
    } else {
        let setup = runner::private_tempdir("swarmail-eval-matrix-").and_then(|owner| {
            let dirs = runner::RuntimeDirs::create(owner.path(), "worker")?;
            Ok((owner, dirs))
        });
        let (owner, dirs) = match setup {
            Ok(setup) => setup,
            Err(_) => return refused("private_directory_unavailable"),
        };
        cmd = Command::new(exe);
        dirs.apply(&mut cmd);
        if let Some((ends, _)) = &grants {
            use std::os::fd::AsRawFd as _;
            let raws: Vec<_> = ends.iter().map(|(_, w)| w.as_raw_fd()).collect();
            unsafe { cmd.pre_exec(move || swarmail_evals::grant::place(&raws)) };
        }
        cmd.process_group(0)
            .arg("trial")
            .args(&args)
            .env(runner::SWARMAIL_BIN_ENV, bin)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(!bypass_wait);
        _runtime = Some(owner);
    }
    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(_) => {
            return ChildRun {
                row: None,
                interrupted: false,
                failure: Some("trial_spawn_failed".into()),
                stop_admission: false,
                elapsed_ms: started.elapsed().as_millis() as u64,
                cleanup_proved: true,
            };
        }
    };
    #[cfg(test)]
    matrix_spawn_test_hold().await;
    let pid = child.id().expect("spawned trial has a PID");
    if let Some((ends, want)) = grants {
        for (coordinator, worker) in ends {
            drop(worker);
            let want = want.clone();
            std::thread::spawn(move || swarmail_evals::grant::serve(coordinator, pid, &want));
        }
    }
    let stdout = child.stdout.take().expect("stdout is piped");
    let stderr = child.stderr.take().expect("stderr is piped");
    let brokkr_mode = slot.is_some();
    let mut reader = tokio::spawn(async move {
        // In brokkr mode the worker's stdout is brokkr's own, never the row:
        // drained and discarded, not retained.
        let (output, category) = if brokkr_mode {
            tokio::join!(drain_discard(stdout), capture_worker_category(stderr))
        } else {
            tokio::join!(capture_stdout(stdout), capture_worker_category(stderr))
        };
        Ok::<_, std::io::Error>((output?, category?))
    });
    #[cfg(test)]
    let mut wait = {
        let mut child_wait = Box::pin(child.wait());
        let pending_path = std::env::var_os("EVAL_TEST_MATRIX_WAIT_PENDING").map(PathBuf::from);
        let cleanup_path = std::env::var_os("EVAL_TEST_MATRIX_CLEANUP_ENTERED").map(PathBuf::from);
        let mut acknowledged = false;
        let observe_pending = pending_path.is_some() && cleanup_path.is_some();
        Box::pin(std::future::poll_fn(move |cx| {
            let result = child_wait.as_mut().poll(cx);
            if result.is_pending() && !acknowledged && observe_pending {
                if cleanup_path.as_ref().is_some_and(|path| path.exists()) {
                    if let Some(path) = pending_path.as_ref() {
                        let _ = std::fs::write(path, b"pending");
                    }
                    acknowledged = true;
                } else {
                    let waker = cx.waker().clone();
                    tokio::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(10)).await;
                        waker.wake();
                    });
                }
            }
            result
        }))
    };
    #[cfg(not(test))]
    let mut wait = Box::pin(child.wait());
    let mut interrupted = false;
    let mut forwarded = false;
    let mut failure = None;
    let trial_deadline_ms =
        deadline_ms.unwrap_or_else(|| tasks::find(id).expect("validated task").deadline_ms);
    let envelope = if brokkr_mode {
        brokkr_envelope_ms(trial_deadline_ms)
    } else {
        direct_envelope_ms(trial_deadline_ms)
    };
    let envelope_at = tokio::time::Instant::now() + Duration::from_millis(envelope);
    let mut envelope_requested = false;
    let expiry = matrix_envelope(envelope_at);
    tokio::pin!(expiry);
    let status = loop {
        tokio::select! {
            biased;
            _ = term.recv() => {
                interrupted = true;
                #[cfg(test)]
                {
                    matrix_test_event(MATRIX_SIGNAL_LOG_ENV, if forwarded { "term-repeat" } else { "term-forward" });
                    if let Some(path) = std::env::var_os(MATRIX_SIGNAL_OBSERVED_ENV) {
                        let _ = std::fs::write(path, matrix_test_monotonic_nanos().to_string());
                    }
                }
                if !forwarded { forwarded = true; if let Err(e) = signal_trial(pid) { failure = Some(e); } }
                #[cfg(test)]
                if bypass_wait {
                    break None;
                }
            }
            _ = int.recv() => {
                interrupted = true;
                #[cfg(test)]
                {
                    matrix_test_event(MATRIX_SIGNAL_LOG_ENV, if forwarded { "int-repeat" } else { "int-forward" });
                    if let Some(path) = std::env::var_os(MATRIX_SIGNAL_OBSERVED_ENV) {
                        let _ = std::fs::write(path, matrix_test_monotonic_nanos().to_string());
                    }
                }
                if !forwarded { forwarded = true; if let Err(e) = signal_trial(pid) { failure = Some(e); } }
                #[cfg(test)]
                if bypass_wait {
                    break None;
                }
            }
            _ = &mut expiry, if !envelope_requested => {
                envelope_requested = true;
                failure = Some("trial_envelope_expired".into());
                if !forwarded { forwarded = true; let _ = signal_trial(pid); }
                #[cfg(test)] {
                    matrix_test_event("EVAL_TEST_MATRIX_ENVELOPE_REQUESTED", "requested");
                    if bypass_wait { break None; }
                }
            },
            result = &mut wait => match result {
                Ok(status) => break Some(status),
                Err(_) => { failure = Some("trial_wait_failed".into()); break None; }
            },
        }
    };
    #[cfg(test)]
    if status.is_some() {
        matrix_test_event(MATRIX_CHILD_REAPED_ENV, "trial process wait completed");
    }
    let mut worker_category = None;
    let captured = if status.is_some() {
        let deadline = tokio::time::Instant::now() + MATRIX_OUTPUT_EOF_BOUND;
        loop {
            tokio::select! {
                biased;
                _ = term.recv() => interrupted = true,
                _ = int.recv() => interrupted = true,
                result = &mut reader => break match result {
                    Ok(Ok((output, category))) => { worker_category = category; Some(output) },
                    Ok(Err(_)) => { failure = Some("trial_stdout_read_failed".into()); None }
                    Err(_) => { failure = Some("trial_stdout_reader_failed".into()); None }
                },
                _ = tokio::time::sleep_until(deadline) => {
                    #[cfg(test)]
                    matrix_test_event(MATRIX_EOF_TIMEOUT_ENV, "trial stdout remained open more than five seconds after child exit");
                    failure = Some("trial stdout remained open more than five seconds after child exit".into());
                    reader.abort();
                    let _ = reader.await;
                    break None;
                }
            }
        }
    } else {
        None
    };
    // In brokkr mode the trial's row, exit code, gate verdict and diagnostics
    // are the slot's, not the worker's streams (decision 0119). A slot that
    // cannot be read is a worker that returned no row; the worker's own exit
    // status is never the trial's.
    let mut gate = None;
    let (captured, status) = match (&slot, captured, status) {
        (Some(slot), Some(_), Some(_)) => match read_slot(&slot.dir) {
            Ok(output) => {
                gate = Some(output.score);
                let code = output.exit;
                if worker_category.is_none() {
                    worker_category = capture_worker_category(output.stderr.as_slice())
                        .await
                        .unwrap_or(None);
                }
                (
                    Some(output.row),
                    Some(std::process::ExitStatus::from_raw(code << 8)),
                )
            }
            Err(category) => {
                failure.get_or_insert(category.into());
                (None, status)
            }
        },
        (Some(_), _, _) => {
            failure.get_or_insert("trial_row_missing".into());
            (None, status)
        }
        (None, captured, status) => (captured, status),
    };
    let output_available = captured.is_some();
    let mut reported = false;
    let row = match (captured, status) {
        (Some(captured), Some(status)) => {
            match matching_trial_row(captured, status, id, spec, interrupted) {
                Ok(row) => {
                    reported = true;
                    if context.is_some_and(|c| {
                        artifacts::matches_cell(&row, &c.cell).is_err()
                            || row.provenance.agent != c.agent
                            || row.provenance.target.executable_sha256 != c.target.executable_sha256
                            || row.provenance.target.build_commit != c.target.build_commit
                            || row.provenance.target.source_dirty != c.target.source_dirty
                    }) {
                        failure.get_or_insert("trial_context_mismatch".into());
                        None
                    } else if let Some(category) = gate.as_ref().and_then(|v| gate_refusal(v, &row))
                    {
                        // The gate never ruled, or re-scored the retained leaf
                        // and disagrees with the row: never averaged in.
                        failure.get_or_insert(category.into());
                        None
                    } else {
                        Some(row)
                    }
                }
                Err(e) => {
                    failure.get_or_insert(e);
                    None
                }
            }
        }
        _ => None,
    };
    let cleanup_proved = reported && worker_category != Some("trial_cleanup_unproved");
    if let Some(category) = worker_category {
        failure.get_or_insert_with(|| category.to_string());
    }
    let stop_admission = status.is_none() || !output_available || failure.is_some();
    ChildRun {
        row,
        interrupted,
        failure,
        stop_admission,
        elapsed_ms: started.elapsed().as_millis() as u64,
        cleanup_proved,
    }
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
async fn run_child(
    exe: &std::path::Path,
    bin: &std::path::Path,
    id: &str,
    spec: &report::AgentSpec,
    argv: &[OsString],
    deadline_ms: Option<u64>,
    term: &mut tokio::signal::unix::Signal,
    int: &mut tokio::signal::unix::Signal,
) -> ChildRun {
    run_child_assigned(
        exe,
        bin,
        id,
        spec,
        argv,
        deadline_ms,
        None,
        None,
        None,
        term,
        int,
    )
    .await
}

async fn cleanup_cargo(
    cargo: &runner::Proc,
    term: &mut tokio::signal::unix::Signal,
    int: &mut tokio::signal::unix::Signal,
    interrupted: &mut bool,
) -> Result<(), String> {
    let cleanup = cargo.cleanup();
    tokio::pin!(cleanup);
    loop {
        tokio::select! {
            biased;
            result = &mut cleanup => return result,
            _ = term.recv() => *interrupted = true,
            _ = int.recv() => *interrupted = true,
        }
    }
}

async fn output_deadline(at: Option<tokio::time::Instant>) {
    if let Some(at) = at {
        tokio::time::sleep_until(at).await;
    } else {
        std::future::pending::<()>().await;
    }
}

enum CargoEvent {
    Signal,
    Records(Result<Result<PathBuf, String>, tokio::sync::oneshot::error::RecvError>),
    Status(std::io::Result<std::process::ExitStatus>),
    OutputTimedOut,
}

async fn matrix_source(
    term: &mut tokio::signal::unix::Signal,
    int: &mut tokio::signal::unix::Signal,
    interrupted: &mut bool,
) -> Result<Option<identity::SourceContext>, String> {
    let groups = runner::Groups::default();
    let owned = groups.clone();
    let mut body =
        tokio::spawn(
            async move { runner::owned_source_context(runner::source_root(), &owned).await },
        );
    let result = tokio::select! {
        biased;
        _ = term.recv() => { *interrupted = true; None },
        _ = int.recv() => { *interrupted = true; None },
        result = &mut body => Some(result.unwrap_or_else(|_| Err("source_context_failed".into()))),
    };
    if result.is_none() {
        body.abort();
        let _ = body.await;
    }
    #[cfg(test)]
    matrix_test_hold(
        "EVAL_TEST_MATRIX_SOURCE_COMMIT_HOLD",
        term,
        int,
        interrupted,
    )
    .await;
    let cleanup = groups.cleanup_all();
    tokio::pin!(cleanup);
    loop {
        tokio::select! { biased; result = &mut cleanup => { result?; break; }, _ = term.recv() => *interrupted = true, _ = int.recv() => *interrupted = true, }
    }
    if *interrupted {
        Ok(None)
    } else {
        result.transpose()
    }
}

async fn resolve_matrix_bin(
    term: &mut tokio::signal::unix::Signal,
    int: &mut tokio::signal::unix::Signal,
    interrupted: &mut bool,
) -> Result<Option<(PathBuf, identity::TargetBuild)>, String> {
    let exe = std::env::current_exe().map_err(|_| "program_missing")?;
    if let Some(path) = runner::selected_swarmail_bin()? {
        return Ok(Some((exe, identity::TargetBuild::external(path))));
    }
    let Some(before) = matrix_source(term, int, interrupted).await? else {
        return Ok(None);
    };
    let (cmd, runtime) = runner::prepare_swarmail_build()?;
    let groups = runner::Groups::default();
    let mut cargo =
        runner::spawn_owned_cargo(cmd, &groups, runtime).map_err(|_| "cargo_spawn_failed")?;
    let mut records = cargo.cargo_records.take().ok_or("cargo_output_missing")?;
    let mut records_error = None;
    let mut binary = None;
    let mut status = None;
    let mut status_at = None;
    let mut output_closed = false;
    loop {
        if status.is_some() && output_closed {
            break;
        }
        let deadline = status_at.map(|at| at + MATRIX_OUTPUT_EOF_BOUND);
        let event = tokio::select! {
            biased;
            _ = term.recv() => CargoEvent::Signal,
            _ = int.recv() => CargoEvent::Signal,
            result = &mut records, if !output_closed => CargoEvent::Records(result),
            result = cargo.child.wait(), if status.is_none() => CargoEvent::Status(result),
            _ = output_deadline(deadline), if status_at.is_some() && !output_closed => CargoEvent::OutputTimedOut,
        };
        match event {
            CargoEvent::Signal => {
                *interrupted = true;
                if let Err(e) = cleanup_cargo(&cargo, term, int, interrupted).await {
                    eprintln!(
                        "swarmail-evals: fallback cargo cleanup failed: {}",
                        runner::safe_cleanup_category(&e)
                    );
                }
                return Ok(None);
            }
            CargoEvent::Records(result) => {
                output_closed = true;
                match result {
                    Ok(Ok(path)) => binary = Some(path),
                    Ok(Err(error)) => records_error = Some(error),
                    Err(_) => records_error = Some("cargo_output_reader_failed".into()),
                }
            }
            CargoEvent::Status(Ok(exit)) => {
                status = Some(exit);
                status_at = Some(tokio::time::Instant::now());
            }
            CargoEvent::Status(Err(_)) => {
                let cleanup = cleanup_cargo(&cargo, term, int, interrupted).await;
                return Err(format!("cargo_wait_failed; cleanup={}", cleanup.is_ok()));
            }
            CargoEvent::OutputTimedOut => {
                let cleanup = cleanup_cargo(&cargo, term, int, interrupted).await;
                return Err(format!(
                    "cargo_stdout_close_timeout; cleanup={}",
                    cleanup.is_ok()
                ));
            }
        }
    }
    if let Err(e) = cleanup_cargo(&cargo, term, int, interrupted).await {
        return Err(format!(
            "fallback cargo cleanup failed: {}",
            runner::safe_cleanup_category(&e)
        ));
    }
    if *interrupted {
        return Ok(None);
    }
    let status = status.expect("loop exits only after the cargo child was reaped");
    if !status.success() {
        return Err(format!("building swarmail failed: {status}"));
    }
    if let Some(error) = records_error {
        return Err(error);
    }
    let binary = binary.ok_or_else(|| "cargo reported no swarmail executable".to_string())?;
    let Some(after) = matrix_source(term, int, interrupted).await? else {
        return Ok(None);
    };
    if before != after {
        return Err("build_context_changed".into());
    }
    let target = before.associate(binary);
    target.recheck()?;
    Ok(Some((exe, target)))
}

/// `comparison-index`: gather one controls run's per-target rows and retained
/// matrices into the controls directory, bound to the product and to every
/// measured executable. The directory is created exclusively and written
/// whole; a partial directory is removed.
fn write_controls(
    scratch: &std::path::Path,
    output: &std::path::Path,
    product: &std::path::Path,
    bins: [(&str, &PathBuf); 5],
    eval_suite: comparison::EvalSuite,
    head: String,
) -> Result<(), String> {
    let product_bytes = comparison::read_regular(product, "product")?;
    let parsed = comparison::Product::parse(&product_bytes)?;
    let product_sha = provenance::sha256(&product_bytes);
    let mut rows = Vec::new();
    let mut per_target = Vec::new();
    for tuple in &parsed.targets {
        let part = comparison::read_regular(
            &scratch.join(format!("rows-{}.jsonl", tuple.target)),
            "rows",
        )?;
        if part.last() != Some(&b'\n') {
            return Err(format!(
                "rows_torn: rows-{}.jsonl ends in a torn line",
                tuple.target
            ));
        }
        rows.extend_from_slice(&part);
        per_target.push((
            tuple.target.clone(),
            scratch.join(format!("art-{}", tuple.target)),
        ));
    }
    let index = comparison::build_index(&parsed, &product_sha, &rows, &per_target)?;
    let index_bytes = {
        let mut b = serde_json::to_vec_pretty(&index).map_err(|e| e.to_string())?;
        b.push(b'\n');
        b
    };
    let mut entries = Vec::new();
    for (role, path) in bins {
        let path = std::fs::canonicalize(path).map_err(|e| format!("{role}: {e}"))?;
        entries.push(comparison::IdentityEntry {
            role: role.into(),
            sha256: identity::file_hash(&path)?,
            path: path.to_string_lossy().into_owned(),
        });
    }
    let harness = std::env::current_exe().map_err(|e| e.to_string())?;
    entries.push(comparison::IdentityEntry {
        role: "harness".into(),
        sha256: identity::file_hash(&harness)?,
        path: harness.to_string_lossy().into_owned(),
    });
    let identity_doc = comparison::Identity {
        schema: 1,
        product_sha256: product_sha,
        entries,
    };
    let receipts = comparison::Receipts {
        schema: 1,
        head,
        controls_index_sha256: provenance::sha256(&index_bytes),
        cleanup_receipts_sha256: index.cleanup_receipts_sha256.clone(),
        eval_suite,
        ci: comparison::Ci {
            status: "pending".into(),
            run: None,
        },
    };
    let pretty = |v: &dyn ErasedSer| v.to_pretty();
    std::fs::create_dir(output).map_err(|e| format!("output_unwritable: {e}"))?;
    let written = (|| -> Result<(), String> {
        let put = |name: &str, bytes: &[u8]| {
            std::fs::write(output.join(name), bytes).map_err(|e| format!("{name}: {e}"))
        };
        std::fs::create_dir(output.join("contracts")).map_err(|e| e.to_string())?;
        put("rows.jsonl", &rows)?;
        put("index.json", &index_bytes)?;
        for tuple in &parsed.targets {
            let c = comparison::read_regular(
                &scratch.join(format!("contract-{}.json", tuple.target)),
                "contract",
            )?;
            put(&format!("contracts/{}.json", tuple.target), &c)?;
            if let Ok(t) = std::fs::read(scratch.join(format!("timing-{}.txt", tuple.target))) {
                std::fs::create_dir_all(output.join("timing")).map_err(|e| e.to_string())?;
                put(&format!("timing/{}.txt", tuple.target), &t)?;
            }
        }
        put("identity.json", &pretty(&identity_doc))?;
        put("receipts.json", &pretty(&receipts))?;
        Ok(())
    })();
    if written.is_err() {
        let _ = std::fs::remove_dir_all(output);
    }
    written
}

trait ErasedSer {
    fn to_pretty(&self) -> Vec<u8>;
}
impl<T: serde::Serialize> ErasedSer for T {
    fn to_pretty(&self) -> Vec<u8> {
        let mut b = serde_json::to_vec_pretty(self).expect("serializes");
        b.push(b'\n');
        b
    }
}

/// `comparison-contract`: probe one target's MCP contract and write it. The
/// output file is created exclusively, and its contents are checked against
/// the product by `comparison-check`, not here.
async fn run_comparison_contract(
    target: String,
    product: PathBuf,
    adapter: Option<PathBuf>,
    target_bin: Option<PathBuf>,
    sources: Option<PathBuf>,
    output: PathBuf,
) -> ExitCode {
    let bound = match comparison::bind_inputs(
        &target,
        adapter.as_deref(),
        target_bin.as_deref(),
        sources.as_deref(),
        Some(&product),
    ) {
        Ok(bound) => bound,
        Err(e) => return comparison_refusal(e),
    };
    let (build, plan) = match &bound.competitor {
        Some(ctx) => match ctx.plan() {
            Ok(plan) => (None, Some(plan)),
            Err(e) => return comparison_refusal(e),
        },
        None => match runner::selected_swarmail_bin() {
            Ok(Some(path)) => (Some(identity::TargetBuild::external(path)), None),
            _ => {
                return comparison_refusal(
                    "swarmail_bin_missing: set SWARMAIL_BIN to the candidate's executable",
                );
            }
        },
    };
    let contract = match runner::probe_contract(bound.target, build.as_ref(), plan.as_ref()).await {
        Ok(contract) => contract,
        Err(e) => {
            eprintln!("swarmail-evals: contract probe failed: {e}");
            return ExitCode::from(2);
        }
    };
    let mut text = serde_json::to_string_pretty(&contract).expect("contract serializes");
    text.push('\n');
    let written = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&output)
        .and_then(|mut f| f.write_all(text.as_bytes()));
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => comparison_refusal(format!("output_unwritable: {e}")),
    }
}

// Only the Linux-only matrix probe entrypoint drives the matrix this way.
#[cfg(all(test, target_os = "linux"))]
async fn matrix(
    ids: Vec<String>,
    agents: PathBuf,
    trials: u32,
    deadline_ms: Option<u64>,
) -> ExitCode {
    matrix_with_options(
        ids,
        agents,
        trials,
        deadline_ms,
        Default::default(),
        None,
        None,
    )
    .await
}

// Only the Linux-only matrix probe and `matrix` above call it.
#[cfg(all(test, target_os = "linux"))]
async fn matrix_with_options(
    ids: Vec<String>,
    agents: PathBuf,
    trials: u32,
    deadline_ms: Option<u64>,
    master: provenance::FixtureInputs,
    retention: Option<PathBuf>,
    brokkr: Option<PathBuf>,
) -> ExitCode {
    matrix_with_target(
        ids,
        agents,
        trials,
        deadline_ms,
        master,
        retention,
        brokkr,
        None,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn matrix_with_target(
    ids: Vec<String>,
    agents: PathBuf,
    trials: u32,
    deadline_ms: Option<u64>,
    master: provenance::FixtureInputs,
    retention: Option<PathBuf>,
    brokkr: Option<PathBuf>,
    comparison: Option<comparison::MatrixTarget>,
) -> ExitCode {
    if trials == 0 {
        return fail("--trials must be positive");
    }
    if let Some(id) = ids.iter().find(|id| tasks::find(id).is_none()) {
        return fail(format!("unknown task {id}"));
    }
    let agent_text = if retention.is_some() {
        use std::io::Read;
        let mut bytes = Vec::new();
        std::fs::File::open(&agents)
            .and_then(|f| f.take(1024 * 1024 + 1).read_to_end(&mut bytes))
            .map_err(|_| "agents_file_unreadable".to_string())
            .and_then(|_| {
                if bytes.len() > 1024 * 1024 {
                    Err("agents_file_too_large".into())
                } else {
                    String::from_utf8(bytes).map_err(|_| "agents_file_invalid".into())
                }
            })
    } else {
        std::fs::read_to_string(&agents).map_err(|_| "agents_file_unreadable".to_string())
    };
    let specs = match agent_text.and_then(|t| report::parse_agents(&t)) {
        Ok(s) => s,
        Err(e) => return fail(e),
    };
    // Fail closed (the operator's 2026-11-24 ruling on #404): a paid agent
    // runs under the recipe only when its trial seat declares F5's
    // read-only binds; the wrapper then proves their effect at launch.
    // Every entry is decoded before dispatch, from the selection its
    // wrapper would read (hold 1 on a73ac17a): a paid agent declared by
    // argv alone, behind a free first slot, refuses here too.
    if brokkr.is_some()
        && specs.iter().any(|s| {
            s.wrapper_profile.is_some() || swarmail_evals::wrappers::argv_selects_paid(&s.argv)
        })
        && let Err(category) = brokkr_paid_admissible(std::path::Path::new("."))
    {
        eprintln!("swarmail-evals: harness error: {category}");
        return ExitCode::from(2);
    }
    let mut resources = MatrixResources::default();
    if let Some(c) = &comparison {
        // The dsh wrapper takes no competitor: it has no MCP surface to name
        // (spec R6), and spark is down. Refused before anything starts.
        if c.target.is_competitor()
            && specs
                .iter()
                .any(|s| s.wrapper_profile.is_some_and(|p| p.family() == "dsh"))
        {
            return comparison_refusal(
                "competitor_dsh_unsupported: the dsh wrapper cannot serve a competitor target",
            );
        }
        if let Some(ctx) = &c.competitor {
            let Ok(exe) = std::env::current_exe() else {
                return fail("program_missing");
            };
            resources.resolved =
                Some((exe, identity::TargetBuild::external(ctx.target_bin.clone())));
        }
    }
    matrix_run(
        MatrixInvocation {
            ids,
            specs,
            trials,
            deadline_ms,
            master,
            retention,
            brokkr,
            comparison,
            matrix_id: None,
            cli: Vec::new(),
            paid: None,
        },
        &mut resources,
    )
    .await
}

struct MatrixInvocation {
    ids: Vec<String>,
    specs: Vec<report::AgentSpec>,
    trials: u32,
    deadline_ms: Option<u64>,
    master: provenance::FixtureInputs,
    retention: Option<PathBuf>,
    brokkr: Option<PathBuf>,
    /// A comparison target: the rows are schema 3, and a competitor's
    /// executables ride in each worker's context.
    comparison: Option<comparison::MatrixTarget>,
    /// A caller-assigned matrix id (a paid-baseline attempt), else fresh.
    matrix_id: Option<String>,
    /// Per declaration, the verified CLI binding every row of it carries.
    cli: Vec<Option<provenance::CliIdentity>>,
    /// A paid-baseline chunk: its cells' nominal slots and the validity its
    /// wrapper must still find at exec.
    paid: Option<PaidChunk>,
}
struct PaidChunk {
    nominal: artifacts::Nominal,
    valid_through: u64,
}
#[derive(Default)]
struct MatrixResources {
    signals: Option<(tokio::signal::unix::Signal, tokio::signal::unix::Signal)>,
    writer: Option<OutputWriter>,
    resolved: Option<(PathBuf, identity::TargetBuild)>,
    plan: Option<artifacts::MatrixPlan>,
    interrupted: bool,
    /// The last matrix ran a slot whose worker did not prove owned cleanup.
    cleanup_unproved: bool,
}
async fn matrix_run(invocation: MatrixInvocation, resources: &mut MatrixResources) -> ExitCode {
    let MatrixInvocation {
        ids,
        specs,
        trials,
        deadline_ms,
        master,
        retention,
        brokkr,
        comparison,
        matrix_id: assigned_matrix_id,
        cli,
        paid,
    } = invocation;
    resources.cleanup_unproved = false;
    let nominal = paid.as_ref().map(|p| &p.nominal);
    if trials == 0
        || ids.is_empty()
        || specs.is_empty()
        || ids.iter().any(|id| tasks::find(id).is_none())
    {
        return fail("matrix_input_invalid");
    }
    let total_slots = match ids
        .len()
        .checked_mul(specs.len())
        .and_then(|count| count.checked_mul(trials as usize))
    {
        Some(count) => count,
        None => return fail("matrix product cardinality exceeds the addressable range"),
    };
    if deadline_ms.is_some_and(|ms| ms == 0 || ms > tasks::MAX_DEADLINE_MS) {
        return fail("deadline_invalid");
    }
    if retention.is_some() && total_slots > 4096 {
        return fail("retained_matrix_too_large");
    }
    eprintln!(
        "swarmail-evals: seed={} fixture_time={}",
        master.seed, master.fixture_time
    );
    let matrix_id = assigned_matrix_id.unwrap_or_else(runner::new_trial_id);
    let planned = retention.as_ref().map(|_| artifacts::MatrixPlan {
        schema_version: 1,
        matrix_id: matrix_id.clone(),
        master: master.clone(),
        tasks: ids.clone(),
        agents: specs.iter().map(|s| s.label.clone()).collect(),
        repetitions: trials,
        nominal: nominal.cloned(),
        // Accepted 0143: every new plan requires transcript-bound leaves.
        evidence_generation: artifacts::new_plan_generation(artifacts::AUTHORITY),
        cells: (0..total_slots)
            .map(|i| {
                assigned_cell(
                    &ids,
                    &specs,
                    trials,
                    i,
                    &master,
                    &matrix_id,
                    deadline_ms,
                    nominal,
                )
            })
            .collect(),
    });
    resources.plan = planned.clone();
    let mut evidence_failed = false;
    let mut evidence = match retention.as_ref().zip(planned.as_ref()) {
        Some((root, plan)) => match MatrixEvidence::start(root, plan) {
            Ok(e) => Some(e),
            Err(_) => {
                evidence_failed = true;
                eprintln!("swarmail-evals: artifact_publication_failed");
                None
            }
        },
        None => None,
    };
    let harness_identity = identity::harness();
    let agent_identities: Vec<_> = specs
        .iter()
        .enumerate()
        .map(|(index, spec)| {
            let cell = assigned_cell(
                &ids,
                &specs,
                trials,
                0,
                &master,
                &matrix_id,
                deadline_ms,
                nominal,
            );
            let mut req = cell_request(&cell, spec, None);
            req.agent = Some(spec.label.clone());
            let mut agent = runner::make_provenance(&req, None, None).agent;
            agent.cli = cli.get(index).cloned().flatten();
            agent
        })
        .collect();
    let cell_at = |i: usize| {
        planned
            .as_ref()
            .map(|p| p.cells[i].clone())
            .unwrap_or_else(|| {
                assigned_cell(
                    &ids,
                    &specs,
                    trials,
                    i,
                    &master,
                    &matrix_id,
                    deadline_ms,
                    nominal,
                )
            })
    };
    let (mut term, mut int) = match resources
        .signals
        .take()
        .map(Ok)
        .unwrap_or_else(install_matrix_signals)
    {
        Ok(signals) => signals,
        Err(_) => {
            eprintln!("swarmail-evals: matrix_signal_setup_failed");
            for index in 0..total_slots {
                let (_, spec) = matrix_slot(&ids, &specs, trials, index);
                let cell = cell_at(index);
                let mut req = cell_request(&cell, spec, None);
                req.harness_identity = Some(harness_identity.clone());
                req.assigned_agent =
                    Some(agent_identities[(index / trials as usize) % specs.len()].clone());
                let row = runner::refused_row(&req, &cell.trial_id);
                match &comparison {
                    // No target was measured: the row says so with a zero digest.
                    Some(c) => {
                        if let Ok(r) =
                            comparison::RowConverter::new(c, "0".repeat(64)).convert(&row)
                        {
                            print_line(&r);
                        }
                    }
                    None => print_line(&row),
                }
                if let Some(e) = &mut evidence {
                    e.committed(&req, &row);
                }
            }
            if let Some(e) = evidence {
                let _ = e.finish(&matrix_id, total_slots);
            }
            return ExitCode::from(2);
        }
    };
    let mut writer = resources.writer.take().unwrap_or_else(start_output_writer);
    let mut interrupted = resources.interrupted;
    #[cfg(test)]
    matrix_test_hold(
        MATRIX_ADMISSION_HOLD_ENV,
        &mut term,
        &mut int,
        &mut interrupted,
    )
    .await;
    interrupted |= pending_matrix_signal(&mut term, &mut int).await.is_some();
    let mut resolution_error = None;
    let resolved = if interrupted || evidence_failed {
        None
    } else if let Some(resolved) = &resources.resolved {
        Some(resolved.clone())
    } else {
        match resolve_matrix_bin(&mut term, &mut int, &mut interrupted).await {
            #[cfg(test)]
            Ok(Some((_, bin)))
                if let Some(exe) = std::env::var_os("EVAL_TEST_MATRIX_TRIAL_EXE") =>
            {
                Some((PathBuf::from(exe), bin))
            }
            Ok(value) => value,
            Err(e) => {
                resolution_error = Some(e);
                None
            }
        }
    };
    resources.resolved = resolved.clone();
    if let Some(c) = &comparison {
        // The row names the executable that was measured. When the target
        // could not be resolved there is none: the row is a harness error
        // with an all-zero digest, never a borrowed identity.
        let measured = resolved
            .as_ref()
            .and_then(|(_, t)| match &t.identity.executable_sha256 {
                provenance::Availability::Present { value, .. } => Some(value.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "0".repeat(64));
        writer.convert = Some(comparison::RowConverter::new(c, measured));
    }
    if let Some(error) = resolution_error.as_deref() {
        let _ = error;
        eprintln!("swarmail-evals: harness error for every trial: target_unavailable");
    }
    let resolved_agents: Vec<Option<Vec<OsString>>> = specs
        .iter()
        .map(|spec| {
            if runner::BUILTINS.contains(&spec.label.as_str()) && spec.argv.is_empty() {
                Some(Vec::new())
            } else {
                runner::resolve_agent_command(&spec.argv).ok()
            }
        })
        .collect();
    let mut next_slot = 0;
    let (mut any_error, mut any_fail) = (resolved.is_none(), false);
    let mut stop_admission = false;
    let mut output_failed = false;
    let mut cleanup_unproved = false;
    while next_slot < total_slots {
        if interrupted || pending_matrix_signal(&mut term, &mut int).await.is_some() {
            interrupted = true;
            break;
        }
        let (id, spec) = matrix_slot(&ids, &specs, trials, next_slot);
        let cell = cell_at(next_slot);
        let mut req = cell_request(&cell, spec, resolved.as_ref().map(|(_, t)| t));
        if resolution_error.as_deref() == Some("build_context_changed") {
            req.target_source_failure = Some(provenance::Reason::BuildContextChanged);
        }
        req.harness_identity = Some(harness_identity.clone());
        let expected_agent = agent_identities[(next_slot / trials as usize) % specs.len()].clone();
        req.assigned_agent = Some(expected_agent.clone());
        let mut row = if let Some((exe, bin)) = &resolved {
            let agent_index = (next_slot / trials as usize) % specs.len();
            let child = if let Some(argv) = &resolved_agents[agent_index] {
                {
                    let context = WorkerContext {
                        cell: cell.clone(),
                        target: bin.identity.clone(),
                        paid: expected_agent
                            .cli
                            .as_ref()
                            .zip(paid.as_ref())
                            .map(|(c, p)| runner::PaidLaunch {
                                cli_sha256: c.sha256.clone(),
                                valid_through: p.valid_through,
                            }),
                        agent: expected_agent,
                        competitor: comparison.as_ref().and_then(|c| c.competitor.clone()),
                    };
                    let trials_root = evidence.as_ref().map(|e| e.root.join("trials"));
                    run_child_assigned(
                        exe,
                        &bin.path,
                        id,
                        spec,
                        argv,
                        deadline_ms,
                        Some(&context),
                        trials_root.as_deref(),
                        brokkr.as_deref(),
                        &mut term,
                        &mut int,
                    )
                    .await
                }
            } else {
                ChildRun {
                    row: None,
                    interrupted: false,
                    failure: Some("agent_program_unavailable".into()),
                    stop_admission: false,
                    elapsed_ms: 0,
                    cleanup_proved: true,
                }
            };
            let child_interrupted = child.interrupted;
            let child_failed = child.failure.is_some();
            let child_stop = child.stop_admission;
            cleanup_unproved |= !child.cleanup_proved;
            let mut row = child.row.unwrap_or_else(|| {
                let mut refused = runner::refused_row(&req, &cell.trial_id);
                refused.wall_time_ms = child.elapsed_ms;
                refused
            });
            if let Some(error) = child.failure.as_deref() {
                eprintln!("swarmail-evals: matrix trial error: {error}");
            }
            if child_failed {
                row.outcome = Outcome::HarnessError;
                row.failure_class = Some(state::FailureClass::HarnessError);
            }
            if child_interrupted {
                interrupted = true;
                row.outcome = Outcome::HarnessError;
                row.failure_class = Some(state::FailureClass::HarnessError);
            }
            any_error |= child_failed;
            stop_admission |= child_stop;
            row
        } else {
            runner::refused_row(&req, &cell.trial_id)
        };
        #[cfg(test)]
        matrix_test_hold(
            MATRIX_COMMIT_HOLD_ENV,
            &mut term,
            &mut int,
            &mut interrupted,
        )
        .await;
        if interrupted || pending_matrix_signal(&mut term, &mut int).await.is_some() {
            interrupted = true;
            row.outcome = Outcome::HarnessError;
            row.failure_class = Some(state::FailureClass::HarnessError);
        }
        any_error |= row.outcome == Outcome::HarnessError;
        any_fail |= row.outcome == Outcome::Fail;
        loop {
            match write_row(&row, &writer, &mut term, &mut int, &mut interrupted).await {
                Ok(Some(_)) => {
                    interrupted = true;
                    row.outcome = Outcome::HarnessError;
                    row.failure_class = Some(state::FailureClass::HarnessError);
                    any_error = true;
                }
                Ok(None) => break,
                Err(e) => {
                    eprintln!("swarmail-evals: cannot write matrix result: {e}");
                    output_failed = true;
                    any_error = true;
                    break;
                }
            }
        }
        if output_failed {
            break;
        }
        if let Some(e) = &mut evidence {
            e.committed(&req, &row);
        }
        next_slot += 1;
        if interrupted || stop_admission {
            break;
        }
    }
    if interrupted || stop_admission {
        let unstarted = total_slots.saturating_sub(next_slot);
        if interrupted {
            eprintln!("swarmail-evals: matrix interrupted; refused {unstarted} unstarted slot(s)");
        }
        while next_slot < total_slots {
            let (_, spec) = matrix_slot(&ids, &specs, trials, next_slot);
            let cell = cell_at(next_slot);
            let mut req = cell_request(&cell, spec, resolved.as_ref().map(|(_, t)| t));
            req.harness_identity = Some(harness_identity.clone());
            req.assigned_agent =
                Some(agent_identities[(next_slot / trials as usize) % specs.len()].clone());
            let row = runner::refused_row(&req, &cell.trial_id);
            loop {
                match write_row(&row, &writer, &mut term, &mut int, &mut interrupted).await {
                    Ok(Some(_)) => interrupted = true,
                    Ok(None) => break,
                    Err(e) => {
                        eprintln!("swarmail-evals: cannot write matrix refusal row: {e}");
                        output_failed = true;
                        any_error = true;
                        break;
                    }
                }
            }
            if output_failed {
                break;
            }
            if let Some(e) = &mut evidence {
                e.committed(&req, &row);
            }
            next_slot += 1;
        }
    } else if next_slot == total_slots {
        #[cfg(test)]
        matrix_test_hold(MATRIX_FINAL_HOLD_ENV, &mut term, &mut int, &mut interrupted).await;
        interrupted |= pending_matrix_signal(&mut term, &mut int).await.is_some();
        if interrupted {
            eprintln!("swarmail-evals: matrix interrupted; refused 0 unstarted slot(s)");
        }
    }
    if let Some(e) = evidence
        && e.finish(&matrix_id, total_slots).is_err()
    {
        evidence_failed = true;
        eprintln!("swarmail-evals: artifact_publication_failed");
    }
    resources.signals = Some((term, int));
    resources.interrupted = interrupted;
    resources.cleanup_unproved = cleanup_unproved;
    if output_failed || interrupted || any_error || evidence_failed {
        ExitCode::from(2)
    } else if any_fail {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn wrapper_result(
    harness: &str,
    model: String,
    config: PathBuf,
    via_brokkr: Option<&std::path::Path>,
    paid_launch: Option<&str>,
    launch_report: bool,
    transcript: bool,
) -> ExitCode {
    match wrappers::run(
        harness,
        &model,
        &config,
        via_brokkr,
        paid_launch,
        launch_report,
        transcript,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => {
            // run returns only finite harness-authored categories.
            eprintln!("swarmail-evals: wrapper refused: {code}; see evals/wrappers.md");
            ExitCode::from(2)
        }
    }
}

/// Read and join a journal facts file. The error is a fixed category and no
/// partial report is ever printed.
fn join_journal(
    path: &std::path::Path,
    rows: &[TrialResult],
) -> Result<swarmail_evals::journal::Joined, String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| {
            f.take(swarmail_evals::journal::FACTS_LIMIT as u64 + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|_| "journal_invalid".to_string())?;
    let facts = swarmail_evals::journal::read(&bytes)?;
    swarmail_evals::journal::join(rows, &facts)
}

fn numeric_status(code: ExitCode) -> u8 {
    if code == ExitCode::SUCCESS {
        0
    } else if code == ExitCode::from(1) {
        1
    } else {
        2
    }
}

fn baseline_leaf(output: &std::path::Path) -> Result<PathBuf, String> {
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    let parent = &artifacts::resolve_root(parent)?;
    artifacts::safe_root(parent)?;
    let name = output.file_name().ok_or("baseline_output_invalid")?;
    // This primitive creates exclusively with 0700 before exposing payload.
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    let path = parent.join(name);
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&path)
        .map_err(|_| "baseline_output_exists_or_unavailable")?;
    let dir = std::fs::File::open(&path).map_err(|_| "baseline_output_unavailable")?;
    dir.set_permissions(std::fs::Permissions::from_mode(0o700))
        .map_err(|_| "baseline_output_permissions")?;
    Ok(path)
}
struct BaselineArgs {
    config: PathBuf,
    via_brokkr: Option<PathBuf>,
    output: PathBuf,
    dry_run: bool,
    tier: Option<tasks::Tier>,
    authorized_product: Option<String>,
    resume: bool,
    freshness_minutes: u64,
    poll: Duration,
    confirm_cleanup: Vec<String>,
}

async fn run_baseline(args: BaselineArgs) -> ExitCode {
    let plan = baseline::Plan::with_route(
        args.tier,
        &args.output,
        args.freshness_minutes,
        args.via_brokkr.as_deref(),
    );
    if args.via_brokkr.as_ref().is_some_and(|d| !d.is_absolute()) {
        eprintln!("swarmail-evals: baseline refused: baseline_driver_locator_invalid");
        return ExitCode::from(2);
    }
    if !args.config.is_absolute() {
        return fail("baseline_config_locator_invalid");
    }
    // The plan comes first, before any authority, credential or output check;
    // a dry run stops here having read, created and launched nothing.
    print_line(&plan);
    if args.dry_run {
        return ExitCode::SUCCESS;
    }
    let refusal = match args.authorized_product.as_deref() {
        None => Some("authorization_missing"),
        Some(id) if id != plan.product_id => Some("authorization_mismatch"),
        Some(_) => None,
    };
    if let Some(refusal) = refusal {
        eprintln!(
            "swarmail-evals: baseline refused: {refusal}; review the plan, then pass --authorized-product with its product_id"
        );
        return ExitCode::from(2);
    }
    match baseline_execute(&args, &plan).await {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("swarmail-evals: baseline refused: {e}; evidence kept; see evals/README.md");
            ExitCode::from(2)
        }
    }
}

/// What a run binds before its first slot: a resume must reproduce it.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct BaselineManifest {
    schema_version: u32,
    product_id: String,
    tier: Option<tasks::Tier>,
    tasks: Vec<String>,
    agents: Vec<String>,
    margin_minutes: u64,
    harness: provenance::HarnessIdentity,
    target: provenance::ExecutableIdentity,
    contracts: Vec<wrappers::Contract>,
    /// The run's fixture inputs: every paid cell's seed derives from this
    /// master and its nominal slot, so a resumed slot gets the same seed.
    master: provenance::FixtureInputs,
}
const MANIFEST_SCHEMA: u32 = 2;
const CLOSURE_CAUSES: [&str; 2] = ["owned_cleanup", "operator_confirmed"];
/// Published before a chunk's matrix starts: which nominal repetitions of
/// which task × model this attempt's cells stand for.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Assignment {
    schema_version: u32,
    attempt_id: String,
    product_id: String,
    task: String,
    agent: String,
    repetitions: Vec<u32>,
    /// The evidence generation the attempt's matrix plan must record
    /// (accepted 0143), outside product identity: the witness that a plan
    /// stripped of its generation before `matrix.json` exists is a
    /// downgrade. Absent from every assignment published before 0143's
    /// acceptance, which reads under its original contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    evidence_generation: Option<u32>,
}
/// Published once an attempt's owned cleanup returned, or once the operator
/// confirmed cleanup of an attempt whose coordinator died.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Closure {
    schema_version: u32,
    attempt_id: String,
    cause: String,
}
type SlotKey = (String, String, u32);

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
fn jsonl(rows: &[TrialResult]) -> Vec<u8> {
    rows.iter()
        .flat_map(|r| {
            let mut b = serde_json::to_vec(r).expect("typed row");
            b.push(b'\n');
            b
        })
        .collect()
}
/// Derived output is published once, privately and without clobbering; an
/// existing file must already hold exactly the regenerated bytes.
fn publish_or_verify(root: &std::path::Path, name: &str, bytes: &[u8]) -> Result<(), String> {
    match std::fs::symlink_metadata(root.join(name)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            artifacts::publish(root, name, bytes).map(|_| ())
        }
        _ => {
            let existing = artifacts::read_file(root, name, 4096 * provenance::RESULT_LIMIT)
                .map_err(|_| format!("output_conflict {name}"))?;
            if existing == bytes {
                Ok(())
            } else {
                Err(format!("output_conflict {name}"))
            }
        }
    }
}
/// The first derived paid output already present, if any.
fn derived_output(root: &std::path::Path) -> Option<&'static str> {
    ["paid.jsonl", "report.json"]
        .into_iter()
        .find(|name| std::fs::symlink_metadata(root.join(name)).is_ok())
}
fn private_dir_ok(path: &std::path::Path) -> Result<(), String> {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::symlink_metadata(path).map_err(|_| "baseline_output_unavailable")?;
    if !m.file_type().is_dir() || m.uid() != unsafe { libc::geteuid() } || m.mode() & 0o777 != 0o700
    {
        return Err("baseline_output_unsafe".into());
    }
    Ok(())
}
fn baseline_reopen(output: &std::path::Path) -> Result<PathBuf, String> {
    let path = artifacts::resolve_root(output)?;
    artifacts::safe_root(&path)?;
    private_dir_ok(&path)?;
    Ok(path)
}
fn ensure_private_dir(path: &std::path::Path) -> Result<(), String> {
    use std::os::unix::fs::DirBuilderExt;
    match std::fs::DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => return Err("baseline_output_unavailable".into()),
    }
    private_dir_ok(path)
}
/// One writer owns a run until it exits: a second process refuses before it
/// reads evidence or starts a slot.
fn baseline_writer(root: &std::path::Path) -> Result<std::fs::File, String> {
    use std::os::unix::fs::OpenOptionsExt;
    let f = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(root.join("run.lock"))
        .map_err(|_| "run_writer_unavailable")?;
    f.try_lock().map_err(|e| match e {
        std::fs::TryLockError::WouldBlock => "run_writer_busy",
        std::fs::TryLockError::Error(_) => "run_writer_unavailable",
    })?;
    Ok(f)
}
fn names(dir: &std::path::Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    match std::fs::read_dir(dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(out),
        Err(_) => return Err("evidence_unreadable".into()),
        Ok(entries) => {
            for entry in entries {
                let entry = entry.map_err(|_| "evidence_unreadable")?;
                out.push(
                    entry
                        .file_name()
                        .into_string()
                        .map_err(|_| "evidence_unexpected")?,
                );
            }
        }
    }
    out.sort();
    Ok(out)
}
fn sink() -> Result<std::fs::File, String> {
    std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/null")
        .map_err(|_| "baseline_sink_unavailable".into())
}

/// The retained control matrix in `dir`, validated as a complete gate.
fn retained_controls(
    dir: &std::path::Path,
    plan: &baseline::Plan,
    status: u8,
    harness: &provenance::HarnessIdentity,
    target: &provenance::ExecutableIdentity,
) -> Result<Vec<TrialResult>, String> {
    let matrix: artifacts::MatrixPlan = provenance::decode(&artifacts::read_file(
        dir,
        "matrix-plan.json",
        artifacts::PLAN_LIMIT,
    )?)
    .map_err(|_| "baseline_control_plan_invalid")?;
    let rows: Vec<_> = artifacts::matrix(dir)
        .map_err(|_| "baseline_control_retention_invalid")?
        .into_iter()
        .map(|r| r.original_result)
        .collect();
    baseline::validate_controls(&rows, &matrix, plan, status, harness, target)?;
    Ok(rows)
}

/// Every committed score of the run, keyed by its nominal slot, rebuilt from
/// retained evidence alone. Unscored attempts stay as evidence and consume
/// no slot, but the report counts them; anything unexpected, duplicated or
/// inconsistent refuses.
struct Ledger<'a> {
    root: &'a std::path::Path,
    plan: &'a baseline::Plan,
    agents: &'a [report::AgentSpec],
    harness: &'a provenance::HarnessIdentity,
    target: &'a provenance::ExecutableIdentity,
    contracts: &'a [wrappers::Contract],
    master: &'a provenance::FixtureInputs,
}
impl Ledger<'_> {
    /// A chunk's nominal place in the run: its task and model by run index.
    fn nominal(&self, task: &str, agent: &str, repetitions: &[u32]) -> Option<artifacts::Nominal> {
        Some(artifacts::Nominal {
            task_index: self.plan.tasks.iter().position(|t| t == task)? as u64,
            agent_index: self.plan.agents.iter().position(|a| a.label == agent)? as u64,
            repetitions: repetitions.to_vec(),
        })
    }
    fn read(&self, confirm: &[String]) -> Result<Evidence, String> {
        use std::collections::{BTreeMap, BTreeSet};
        let attempts_dir = self.root.join("attempts");
        let paid = self.root.join("paid");
        let mut assignments: BTreeMap<String, Assignment> = BTreeMap::new();
        let mut closed = BTreeSet::new();
        for name in names(&attempts_dir)? {
            let bytes = artifacts::read_file(&attempts_dir, &name, artifacts::PLAN_LIMIT)
                .map_err(|_| "attempt_evidence_invalid")?;
            if let Some(id) = name.strip_suffix(".json") {
                let a: Assignment =
                    provenance::decode(&bytes).map_err(|_| "attempt_evidence_invalid")?;
                let declared = self
                    .plan
                    .chunks
                    .iter()
                    .any(|c| c.task == a.task && c.agent == a.agent);
                if a.schema_version != 1
                    || a.attempt_id != id
                    || !artifacts::generated_id(id)
                    || a.product_id != self.plan.product_id
                    || !declared
                    || a.repetitions.is_empty()
                    || a.repetitions.windows(2).any(|w| w[0] >= w[1])
                    || a.repetitions
                        .iter()
                        .any(|r| *r >= self.plan.paid_repetitions)
                {
                    return Err(format!("attempt {id}: assignment_invalid"));
                }
                assignments.insert(id.to_string(), a);
            } else if let Some(id) = name.strip_suffix(".closed") {
                let c: Closure =
                    provenance::decode(&bytes).map_err(|_| "attempt_evidence_invalid")?;
                if c.schema_version != 1
                    || c.attempt_id != id
                    || !CLOSURE_CAUSES.contains(&c.cause.as_str())
                {
                    return Err(format!("attempt {id}: closure_invalid"));
                }
                closed.insert(id.to_string());
            } else {
                return Err("attempt_evidence_unexpected".into());
            }
        }
        if let Some(id) = closed.iter().find(|id| !assignments.contains_key(*id)) {
            return Err(format!("attempt {id}: closure_without_assignment"));
        }
        if let Some(id) = confirm.iter().find(|id| !assignments.contains_key(*id)) {
            return Err(format!("confirm_cleanup_unknown {id}"));
        }
        let paid_names = names(&paid)?;
        if let Some(name) = paid_names.iter().find(|n| !assignments.contains_key(*n)) {
            return Err(format!("paid_evidence_unexpected {name}"));
        }
        let mut ledger = Evidence::default();
        for (id, a) in &assignments {
            if !closed.contains(id) {
                if !confirm.contains(id) {
                    return Err(format!(
                        "attempt {id} has no proof of owned cleanup; check for surviving agent processes, then resume with --confirm-cleanup {id}"
                    ));
                }
                // A confirmation never overrides a live owner.
                if !swarmail_evals::admission::idle() {
                    return Err(format!("attempt {id}: trial admission is still held"));
                }
                publish_closure(&attempts_dir, id, "operator_confirmed")?;
                eprintln!(
                    "swarmail-evals: baseline attempt {id}: operator-confirmed cleanup recorded"
                );
            }
            if paid_names.contains(id) {
                self.attempt(&paid.join(id), id, a, &mut ledger)?;
            }
        }
        Ok(ledger)
    }

    fn attempt(
        &self,
        dir: &std::path::Path,
        id: &str,
        a: &Assignment,
        ledger: &mut Evidence,
    ) -> Result<(), String> {
        artifacts::safe_root(dir)?;
        let trial_names = names(&dir.join("trials"))?;
        let matrix: artifacts::MatrixPlan =
            match artifacts::read_file(dir, "matrix-plan.json", artifacts::PLAN_LIMIT) {
                Ok(bytes) => provenance::decode(&bytes)
                    .map_err(|_| format!("attempt {id}: matrix_plan_invalid"))?,
                // Initialization died before the plan: no cell can have run.
                Err(_) if trial_names.is_empty() => return Ok(()),
                Err(_) => return Err(format!("attempt {id}: matrix_plan_missing")),
            };
        artifacts::validate_plan(&matrix)
            .map_err(|_| format!("attempt {id}: matrix_plan_invalid"))?;
        // The assignment, published before the attempt launched, witnesses
        // the generation its plan must record (accepted 0143): a plan whose
        // generation was stripped or altered refuses before any leaf is
        // read, and never authorizes a retry.
        if a.evidence_generation.is_some() && matrix.evidence_generation != a.evidence_generation {
            return Err(format!(
                "attempt {id}: transcript_integrity: downgraded plan"
            ));
        }
        // The attempt's cells must stand for exactly its assignment's slots,
        // seeded from the run's master: an edit to either side refuses.
        if matrix.matrix_id != id
            || matrix.tasks != [a.task.clone()]
            || matrix.agents != [a.agent.clone()]
            || matrix.repetitions as usize != a.repetitions.len()
            || matrix.cells.len() != a.repetitions.len()
            || &matrix.master != self.master
            || matrix.nominal != self.nominal(&a.task, &a.agent, &a.repetitions)
        {
            return Err(format!("attempt {id}: matrix_plan_inconsistent"));
        }
        if let Some(n) = trial_names
            .iter()
            .find(|n| !matrix.cells.iter().any(|c| &c.trial_id == *n))
        {
            return Err(format!("attempt {id}: trial_unexpected {n}"));
        }
        let spec = self
            .agents
            .iter()
            .find(|s| s.label == a.agent)
            .ok_or("baseline_agent_unknown")?;
        let family = spec
            .wrapper_profile
            .ok_or("baseline_agent_unknown")?
            .family();
        let cli = &self
            .contracts
            .iter()
            .find(|c| c.family == family)
            .ok_or("baseline_contract_missing")?
            .cli;
        for cell in &matrix.cells {
            let repetition = cell.coordinates.repetition_index as u32;
            if !trial_names.contains(&cell.trial_id) {
                continue;
            }
            let invalid = || format!("attempt {id}: trial_invalid {}", cell.trial_id);
            let leaf = dir.join("trials").join(&cell.trial_id);
            // A score commits at its hash-bound metadata marker. A leaf the
            // retention never finished (a worker killed mid-retention, a full
            // disk) holds no marker: it is an uncommitted attempt, so its slot
            // stays outstanding. The attempt is closed or operator-confirmed
            // here, so no writer is live; a marker that fails still refuses.
            if !names(&leaf)?.iter().any(|n| n == "metadata.json") {
                eprintln!(
                    "swarmail-evals: baseline attempt {id}: trial {} has no committed marker; its slot stays outstanding",
                    cell.trial_id
                );
                continue;
            }
            // The leaf's own reason travels with the refusal, so a resume
            // names what failed (a companion owning another slot, a broken
            // digest) rather than only which trial.
            let retained = artifacts::trial(&leaf).map_err(|e| format!("{}: {e}", invalid()))?;
            // A plan that requires transcripts refuses a leaf without one.
            artifacts::downgrade(&matrix, &retained).map_err(|e| format!("{}: {e}", invalid()))?;
            // One owner set across every committed leaf of the whole paid
            // ledger, unscored ones included (part of #404): a companion
            // copied into a second leaf never lets two slots own one driver
            // attempt.
            ledger
                .owners
                .claim(retained.usage.as_ref())
                .map_err(|e| format!("attempt {id}: {e}"))?;
            if retained.row.outcome == Outcome::HarnessError {
                // Evidence of an unscored attempt: kept and counted by the
                // report, but it consumes no slot. A verified proof_failed
                // record or an old format grants no retry (accepted 0143):
                // the slot is withheld, and the run stops by name only if
                // that slot is still outstanding when it would relaunch.
                // A slot a later attempt scored is not a retry: the run
                // still verifies, reports and resumes its other slots.
                artifacts::matches_cell(&retained.row, cell).map_err(|_| invalid())?;
                if let Err(e) = artifacts::retry_authority(&retained) {
                    ledger
                        .withheld
                        .entry((a.task.clone(), a.agent.clone(), repetition))
                        .or_insert_with(|| format!("attempt {id}: trial {}: {e}", cell.trial_id));
                }
                ledger.unscored.push(retained.row);
                continue;
            }
            baseline::validate_row(
                &retained.row,
                cell,
                spec,
                self.harness,
                self.target,
                Some(cli),
            )
            .map_err(|e| format!("attempt {id}: {e}"))?;
            let key = (a.task.clone(), a.agent.clone(), repetition);
            if ledger.scored.insert(key, retained.row).is_some() {
                return Err(format!("attempt {id}: slot_scored_twice"));
            }
        }
        Ok(())
    }
}
/// What a run's retained evidence holds: one score per nominal slot, and
/// every unscored attempt row (refused, interrupted, killed), in attempt-id
/// then cell order so regeneration is byte-stable.
#[derive(Default)]
struct Evidence {
    scored: std::collections::BTreeMap<SlotKey, TrialResult>,
    unscored: Vec<TrialResult>,
    owners: artifacts::UsageOwners,
    /// Slots an unscored leaf holds no retry authority for (accepted 0143),
    /// with the refusal that names it: a relaunch of one is refused.
    withheld: std::collections::BTreeMap<SlotKey, String>,
}
/// The first outstanding slot no retained evidence may relaunch, refused by
/// name with what the operator does about it. Slots already scored are not
/// in question, so a complete or partly scored run is never refused here.
fn withheld_retry(outstanding: &[baseline::Chunk], evidence: &Evidence) -> Result<(), String> {
    for c in outstanding {
        for r in &c.repetitions {
            if let Some(e) = evidence
                .withheld
                .get(&(c.task.clone(), c.agent.clone(), *r))
            {
                return Err(format!(
                    "{e}; slot task={} agent={} repetition={r} stays unscored: committed scores are kept, and the operator rules on the slot (a fresh baseline run under the current evidence format)",
                    c.task, c.agent
                ));
            }
        }
    }
    Ok(())
}
fn publish_closure(dir: &std::path::Path, id: &str, cause: &str) -> Result<(), String> {
    artifacts::publish(
        dir,
        &format!("{id}.closed"),
        &artifacts::encode(
            &Closure {
                schema_version: 1,
                attempt_id: id.into(),
                cause: cause.into(),
            },
            artifacts::PLAN_LIMIT,
        )?,
    )
    .map(|_| ())
}
/// The outstanding nominal repetitions of every chunk, in plan order.
fn outstanding(
    plan: &baseline::Plan,
    ledger: &std::collections::BTreeMap<SlotKey, TrialResult>,
) -> Vec<baseline::Chunk> {
    plan.chunks
        .iter()
        .filter_map(|c| {
            let repetitions: Vec<u32> = c
                .repetitions
                .iter()
                .copied()
                .filter(|r| !ledger.contains_key(&(c.task.clone(), c.agent.clone(), *r)))
                .collect();
            (!repetitions.is_empty()).then(|| baseline::Chunk {
                repetitions,
                ..c.clone()
            })
        })
        .collect()
}

async fn baseline_execute(args: &BaselineArgs, plan: &baseline::Plan) -> Result<u8, String> {
    let config = args.config.as_path();
    let families = plan.families();
    let keys: Vec<String> = plan
        .freshness
        .rules
        .iter()
        .map(|r| r.credential.clone())
        .collect();
    let validity = |key: &str| {
        wrappers::valid_until(config, key).map_err(|e| format!("credential {key}: {e}"))
    };
    let live_contracts = || {
        wrappers::paid_contracts(config, &families, args.via_brokkr.is_some())
            .map_err(|e| format!("contract {e}"))
    };
    // A fresh run checks every planned family's local contract and
    // credential shape before anything spends or any output exists. A resume
    // binds the contracts its manifest recorded and rechecks them live only
    // before a chunk starts, so recovering derived output from retained rows
    // never needs the private inputs.
    let fresh_contracts = if args.resume {
        None
    } else {
        let contracts = live_contracts()?;
        for key in &keys {
            validity(key)?;
        }
        Some(contracts)
    };
    let (term, int) = install_matrix_signals().map_err(|_| "baseline_signals_unavailable")?;
    let root = if args.resume {
        baseline_reopen(&args.output)?
    } else {
        baseline_leaf(&args.output)?
    };
    let _writer = baseline_writer(&root)?;
    let (mut term, mut int) = (term, int);
    let mut interrupted = false;
    let resolved = resolve_matrix_bin(&mut term, &mut int, &mut interrupted)
        .await?
        .ok_or("baseline_interrupted")?;
    let harness = identity::harness();
    let target = resolved.1.identity.clone();
    let bind =
        |contracts: Vec<wrappers::Contract>, master: provenance::FixtureInputs| BaselineManifest {
            schema_version: MANIFEST_SCHEMA,
            product_id: plan.product_id.clone(),
            tier: plan.tier,
            tasks: plan.tasks.clone(),
            agents: plan.agents.iter().map(|a| a.label.clone()).collect(),
            margin_minutes: plan.freshness.margin_minutes,
            harness: harness.clone(),
            target: target.clone(),
            contracts,
            master,
        };
    let manifest = match fresh_contracts {
        Some(contracts) => {
            let manifest = bind(contracts, provenance::FixtureInputs::default());
            artifacts::publish(
                &root,
                "manifest.json",
                &artifacts::encode(&manifest, artifacts::PLAN_LIMIT)?,
            )?;
            manifest
        }
        None => {
            let recorded = artifacts::read_file(&root, "manifest.json", artifacts::PLAN_LIMIT)
                .map_err(|_| "manifest_missing")?;
            let manifest: BaselineManifest =
                provenance::decode(&recorded).map_err(|_| "manifest_invalid")?;
            manifest.master.validate().map_err(|_| "manifest_invalid")?;
            let families_bound = manifest.contracts.iter().map(|c| c.family.as_str());
            if !families_bound.eq(families.iter().copied()) {
                return Err("manifest_invalid".into());
            }
            // Everything but the recorded contracts and master must be
            // what this invocation would bind.
            let expected = artifacts::encode(
                &bind(manifest.contracts.clone(), manifest.master.clone()),
                artifacts::PLAN_LIMIT,
            )?;
            if recorded != expected {
                return Err(
                    "manifest_drift: product, margin, harness or target differs from the run"
                        .into(),
                );
            }
            manifest
        }
    };
    let contracts = manifest.contracts.clone();
    let mut resources = MatrixResources {
        signals: Some((term, int)),
        resolved: Some(resolved.clone()),
        ..Default::default()
    };
    // Controls: reuse only this run's complete, validated gate; otherwise
    // run them fresh. Incomplete control matrices stay as evidence.
    let controls_root = root.join("controls");
    let complete: Vec<_> = names(&controls_root)?
        .into_iter()
        .filter(|n| controls_root.join(n).join("matrix.json").exists())
        .collect();
    // Derived paid output exists only once every slot is scored: beside a
    // control matrix still to run, or outstanding slots, it conflicts, and
    // the resume refuses before launching anything.
    if complete.is_empty()
        && let Some(name) = derived_output(&root)
    {
        return Err(format!("output_conflict {name}"));
    }
    let controls = match complete.as_slice() {
        [] => {
            resources.writer = Some(start_output_writer_to(Some(sink()?)));
            let status = numeric_status(
                matrix_run(
                    MatrixInvocation {
                        ids: plan.tasks.clone(),
                        specs: plan.control_agents.clone(),
                        trials: 1,
                        deadline_ms: Some(plan.deadline_ms),
                        master: provenance::FixtureInputs::default(),
                        retention: Some(controls_root.clone()),
                        brokkr: None,
                        comparison: None,
                        matrix_id: None,
                        cli: Vec::new(),
                        paid: None,
                    },
                    &mut resources,
                )
                .await,
            );
            if resources.interrupted {
                return Err("baseline_interrupted during controls".into());
            }
            let id = resources
                .plan
                .as_ref()
                .ok_or("baseline_control_plan_missing")?
                .matrix_id
                .clone();
            retained_controls(&controls_root.join(id), plan, status, &harness, &target)?
        }
        [one] => retained_controls(&controls_root.join(one), plan, 1, &harness, &target)?,
        _ => return Err("controls_ambiguous".into()),
    };
    publish_or_verify(&root, "controls.jsonl", &jsonl(&controls))?;
    baseline_transition(&mut resources).await?;
    let agents = plan.effective_agents(&resolved.0, config)?;
    let attempts = root.join("attempts");
    ensure_private_dir(&attempts)?;
    let ledger = Ledger {
        root: &root,
        plan,
        agents: &agents,
        harness: &harness,
        target: &target,
        contracts: &contracts,
        master: &manifest.master,
    };
    let mut said: Option<(Vec<String>, bool)> = None;
    let evidence = loop {
        let evidence = ledger.read(&args.confirm_cleanup)?;
        let outstanding = outstanding(plan, &evidence.scored);
        if outstanding.is_empty() {
            break evidence;
        }
        withheld_retry(&outstanding, &evidence)?;
        if let Some(name) = derived_output(&root) {
            return Err(format!("output_conflict {name}"));
        }
        {
            let (term, int) = resources
                .signals
                .as_mut()
                .ok_or("baseline_signals_missing")?;
            if pending_matrix_signal(term, int).await.is_some() {
                resources.interrupted = true;
            }
        }
        if resources.interrupted {
            eprintln!(
                "swarmail-evals: baseline interrupted; committed scores kept; continue with --resume"
            );
            return Ok(2);
        }
        // The pinned installations must not have changed since the manifest.
        if live_contracts()? != contracts {
            return Err("contract_drift".into());
        }
        let now = unix_now();
        let mut fresh = std::collections::BTreeMap::new();
        for key in &keys {
            let until = validity(key)?;
            fresh.insert(
                key.clone(),
                baseline::fresh_enough(until, now, plan.freshness.margin_minutes),
            );
        }
        let blocked: Vec<String> = keys
            .iter()
            .filter(|k| !fresh[*k] && outstanding.iter().any(|c| &c.credential == *k))
            .cloned()
            .collect();
        let next = baseline::next_chunk(&outstanding, |k| fresh[k]).cloned();
        let state = (blocked.clone(), next.is_none());
        if said.as_ref() != Some(&state) {
            for key in &blocked {
                eprintln!(
                    "swarmail-evals: baseline deferring {key}: less than {} minutes of validity left; renew that login",
                    plan.freshness.margin_minutes
                );
            }
            if next.is_none() {
                eprintln!(
                    "swarmail-evals: baseline waiting: no chunk can start; blocked: {}; rereading every {} s",
                    blocked.join(", "),
                    args.poll.as_secs()
                );
            }
            said = Some(state);
        }
        let Some(chunk) = next else {
            let (term, int) = resources
                .signals
                .as_mut()
                .ok_or("baseline_signals_missing")?;
            tokio::select! {
                _ = tokio::time::sleep(args.poll) => {}
                _ = term.recv() => resources.interrupted = true,
                _ = int.recv() => resources.interrupted = true,
            }
            continue;
        };
        // The wrapper of every trial in this chunk must still find the login
        // valid through the instant this admission checked for.
        let valid_through = now.saturating_add(plan.freshness.margin_minutes.saturating_mul(60));
        if !baseline_chunk(&ledger, &mut resources, &chunk, &agents, valid_through).await? {
            return Ok(2);
        }
    };
    let rows: Vec<TrialResult> = plan
        .chunks
        .iter()
        .flat_map(|c| {
            c.repetitions
                .iter()
                .map(|r| evidence.scored[&(c.task.clone(), c.agent.clone(), *r)].clone())
                .collect::<Vec<_>>()
        })
        .collect();
    publish_or_verify(&root, "paid.jsonl", &jsonl(&rows))?;
    // The report counts every attempt and every infrastructure error
    // (0055 §10, 0076 §5): unscored attempts join the scored slots there,
    // where they raise attempts and harness_errors and never a success rate.
    let attempted: Vec<TrialResult> = rows.iter().chain(&evidence.unscored).cloned().collect();
    // A nested row's usage is read from its committed companion by the
    // same verified reader `report --usage-from` uses (part of #404), so
    // the product's report and the printed command agree.
    let usage = artifacts::companions(&root.join("paid"), &attempted)
        .map_err(|e| format!("usage_unverified: {e}"))?;
    publish_or_verify(
        &root,
        "report.json",
        &artifacts::encode(
            &report::report_with_usage(&attempted, None, &usage),
            artifacts::PLAN_LIMIT,
        )?,
    )?;
    Ok(baseline::status(
        0,
        rows.len() == plan.paid_rows,
        true,
        &rows,
    ))
}

/// One chunk attempt: bind it, run its cells through the existing assigned
/// matrix path, then record owned cleanup. False stops the run (interrupted,
/// or a terminal harness error left a slot unscored).
async fn baseline_chunk(
    ledger: &Ledger<'_>,
    resources: &mut MatrixResources,
    chunk: &baseline::Chunk,
    agents: &[report::AgentSpec],
    valid_through: u64,
) -> Result<bool, String> {
    let plan = ledger.plan;
    let attempts = ledger.root.join("attempts");
    let index = plan
        .agents
        .iter()
        .position(|a| a.label == chunk.agent)
        .ok_or("baseline_agent_unknown")?;
    let cli = ledger
        .contracts
        .iter()
        .find(|c| c.family == chunk.family)
        .ok_or("baseline_contract_missing")?
        .cli
        .clone();
    let attempt = runner::new_trial_id();
    artifacts::publish(
        &attempts,
        &format!("{attempt}.json"),
        &artifacts::encode(
            &Assignment {
                schema_version: 1,
                attempt_id: attempt.clone(),
                product_id: plan.product_id.clone(),
                task: chunk.task.clone(),
                agent: chunk.agent.clone(),
                repetitions: chunk.repetitions.clone(),
                evidence_generation: artifacts::new_plan_generation(artifacts::AUTHORITY),
            },
            artifacts::PLAN_LIMIT,
        )?,
    )?;
    eprintln!(
        "swarmail-evals: baseline chunk start task={} agent={} repetitions={:?} attempt={attempt}",
        chunk.task, chunk.agent, chunk.repetitions
    );
    resources.writer = Some(start_output_writer_to(Some(sink()?)));
    let status = numeric_status(
        matrix_run(
            MatrixInvocation {
                ids: vec![chunk.task.clone()],
                specs: vec![agents[index].clone()],
                trials: chunk.repetitions.len() as u32,
                deadline_ms: Some(plan.deadline_ms),
                master: ledger.master.clone(),
                retention: Some(ledger.root.join("paid")),
                brokkr: None,
                comparison: None,
                matrix_id: Some(attempt.clone()),
                cli: vec![Some(cli)],
                paid: Some(PaidChunk {
                    nominal: ledger
                        .nominal(&chunk.task, &chunk.agent, &chunk.repetitions)
                        .ok_or("baseline_agent_unknown")?,
                    valid_through,
                }),
            },
            resources,
        )
        .await,
    );
    // matrix_run returned after its cancellation fence. Owned cleanup is
    // claimed only when every worker it started reported after its own
    // cleanup; otherwise the attempt stays open for the operator.
    if resources.cleanup_unproved {
        eprintln!(
            "swarmail-evals: baseline stopped: attempt {attempt} has no proof of owned cleanup; check for surviving agent processes, then resume with --confirm-cleanup {attempt}"
        );
        return Ok(false);
    }
    publish_closure(&attempts, &attempt, "owned_cleanup")?;
    let after = ledger.read(&[])?;
    let scored = chunk
        .repetitions
        .iter()
        .filter(|r| {
            after
                .scored
                .contains_key(&(chunk.task.clone(), chunk.agent.clone(), **r))
        })
        .count();
    eprintln!(
        "swarmail-evals: baseline chunk closed task={} agent={} attempt={attempt} scored={scored}/{}",
        chunk.task,
        chunk.agent,
        chunk.repetitions.len()
    );
    if resources.interrupted {
        eprintln!(
            "swarmail-evals: baseline interrupted; committed scores kept; continue with --resume"
        );
        return Ok(false);
    }
    if status > 1 || scored < chunk.repetitions.len() {
        eprintln!(
            "swarmail-evals: baseline stopped: attempt {attempt} ended with a harness error; committed scores kept; continue with --resume"
        );
        return Ok(false);
    }
    Ok(true)
}

async fn baseline_transition(resources: &mut MatrixResources) -> Result<(), String> {
    let (term, int) = resources
        .signals
        .as_mut()
        .ok_or("baseline_signals_missing")?;
    #[cfg(test)]
    matrix_test_hold(
        "EVAL_TEST_BASELINE_GAP_HOLD",
        term,
        int,
        &mut resources.interrupted,
    )
    .await;
    if resources.interrupted || pending_matrix_signal(term, int).await.is_some() {
        resources.interrupted = true;
        return Err("baseline_interrupted".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    /// The built `swarmail-evals` executable: the first ancestor of the test
    /// binary that holds it. Cargo 1.100 moved unit-test binaries from
    /// `target/<profile>/deps/` to `target/<profile>/build/<pkg>/<hash>/out/`;
    /// the final binary stays in `target/<profile>/` (as `runner`'s helper).
    // Its caller is the Linux-only matrix probe; macOS compiles it unused.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    fn built_evals_executable() -> std::path::PathBuf {
        let me = std::env::current_exe().unwrap();
        me.ancestors()
            .skip(1)
            .map(|dir| dir.join(env!("CARGO_PKG_NAME")))
            .find(|candidate| candidate.is_file())
            .unwrap_or_else(|| panic!("no built {} above {}", env!("CARGO_PKG_NAME"), me.display()))
    }

    use super::*;
    use std::os::unix::process::ExitStatusExt;

    fn matching_spec() -> report::AgentSpec {
        report::AgentSpec {
            label: "oracle".into(),
            argv: Vec::new(),
            ..Default::default()
        }
    }

    fn matching_row() -> TrialResult {
        runner::refused_row(
            &TrialRequest {
                task: Some("signup".into()),
                agent: Some("oracle".into()),
                ..Default::default()
            },
            &"0".repeat(32),
        )
    }

    fn exit_status(code: i32) -> std::process::ExitStatus {
        std::process::ExitStatus::from_raw(code << 8)
    }

    #[cfg(target_os = "linux")]
    const MATRIX_PROBE_ENV: &str = "EVAL_TEST_MATRIX_PROBE";
    #[cfg(target_os = "linux")]
    const MATRIX_TRIAL_EXE_ENV: &str = "EVAL_TEST_MATRIX_TRIAL_EXE";
    #[cfg(target_os = "linux")]
    const MATRIX_WAIT_PENDING_ENV: &str = "EVAL_TEST_MATRIX_WAIT_PENDING";
    #[cfg(target_os = "linux")]
    const MATRIX_CLEANUP_ENTERED_ENV: &str = "EVAL_TEST_MATRIX_CLEANUP_ENTERED";
    #[cfg(target_os = "linux")]
    const MATRIX_RELEASE_ENV: &str = "EVAL_TEST_MATRIX_RELEASE";
    #[cfg(target_os = "linux")]
    const MATRIX_TRIAL_PID_ENV: &str = "EVAL_TEST_MATRIX_TRIAL_PID";
    #[cfg(target_os = "linux")]
    const MATRIX_PRE_TRAP_HOLD_ENV: &str = "EVAL_TEST_MATRIX_PRE_TRAP_HOLD_DIR";

    // The probes below identify every process they own by /proc/<pid>/stat
    // (their trial helper script reports it, and their owner guard reads it),
    // which macOS does not have, so the probe harness and its tests are Linux only.
    #[cfg(target_os = "linux")]
    #[test]
    fn matrix_probe_entrypoint() {
        if std::env::var_os(MATRIX_PROBE_ENV).is_none() {
            return;
        }
        if std::env::var_os(runner::SWARMAIL_BIN_ENV).is_none()
            && std::env::var_os("EVAL_TEST_MATRIX_SOURCE_COMMIT_HOLD").is_none()
        {
            let bin = runner::resolve_swarmail_bin().expect("the Swarmail binary resolves");
            // SAFETY: the re-entered probe is a dedicated child test process.
            unsafe { std::env::set_var(runner::SWARMAIL_BIN_ENV, bin) };
        }
        let agents = PathBuf::from(std::env::var_os("EVAL_TEST_MATRIX_AGENTS").unwrap());
        let ids = std::env::var("EVAL_TEST_MATRIX_TASKS")
            .unwrap_or_else(|_| "signup,otp".into())
            .split(',')
            .map(str::to_owned)
            .collect();
        let trials = std::env::var(MATRIX_TRIALS_ENV)
            .ok()
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(1);
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        let exit = if let Some(root) = std::env::var_os("EVAL_TEST_MATRIX_ARTIFACTS") {
            runtime.block_on(matrix_with_options(
                ids,
                agents,
                trials,
                None,
                Default::default(),
                Some(root.into()),
                None,
            ))
        } else {
            runtime.block_on(matrix(ids, agents, trials, None))
        };
        assert_eq!(exit, ExitCode::from(2));
    }

    #[cfg(target_os = "linux")]
    #[derive(Clone, Debug)]
    struct MatrixIdentity {
        pid: i32,
        pgrp: i32,
        session: i32,
        start_time: u64,
        state: char,
    }

    #[cfg(target_os = "linux")]
    fn matrix_identity(pid: i32) -> Option<MatrixIdentity> {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let (_, tail) = stat.rsplit_once(')')?;
        let fields: Vec<_> = tail.split_whitespace().collect();
        Some(MatrixIdentity {
            pid,
            state: fields.first()?.chars().next()?,
            pgrp: fields.get(2)?.parse().ok()?,
            session: fields.get(3)?.parse().ok()?,
            start_time: fields.get(19)?.parse().ok()?,
        })
    }

    #[cfg(target_os = "linux")]
    fn matrix_identity_matches(want: &MatrixIdentity, now: &MatrixIdentity) -> bool {
        want.pid == now.pid
            && want.pgrp == now.pgrp
            && want.session == now.session
            && want.start_time == now.start_time
    }

    #[cfg(target_os = "linux")]
    fn matrix_identity_alive(want: &MatrixIdentity) -> bool {
        matrix_identity(want.pid).is_some_and(|now| {
            matrix_identity_matches(want, &now) && !matches!(now.state, 'Z' | 'X')
        })
    }

    #[cfg(target_os = "linux")]
    struct MatrixProbe {
        child: Option<std::process::Child>,
        owner: MatrixIdentity,
        release: PathBuf,
        pre_trap_release: PathBuf,
        owned: Vec<MatrixIdentity>,
    }

    #[cfg(target_os = "linux")]
    impl MatrixProbe {
        fn pid(&self) -> i32 {
            self.child.as_ref().unwrap().id() as i32
        }

        fn release(&self) {
            let _ = std::fs::write(&self.release, b"release");
        }

        fn release_pre_trap(&self) {
            let _ = std::fs::write(&self.pre_trap_release, b"release");
        }

        fn try_wait(&mut self) -> Option<std::process::ExitStatus> {
            self.child.as_mut().unwrap().try_wait().unwrap()
        }

        fn wait_for(&mut self, limit: Duration) -> Option<std::process::ExitStatus> {
            let deadline = std::time::Instant::now() + limit;
            loop {
                match self.child.as_mut()?.try_wait() {
                    Ok(Some(status)) => return Some(status),
                    Ok(None) => {}
                    Err(_) => return None,
                }
                if std::time::Instant::now() >= deadline {
                    return None;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }

        fn wait(&mut self) -> std::process::ExitStatus {
            self.wait_for(Duration::from_secs(30))
                .unwrap_or_else(|| panic!("matrix probe exceeded its 30-second wait deadline"))
        }

        fn finish(&mut self) -> Result<(), String> {
            let child = self
                .child
                .as_mut()
                .ok_or_else(|| "matrix probe child handle was already removed".to_string())?;
            match child.try_wait() {
                Ok(Some(_)) => {}
                Ok(None) => return Err("matrix probe still requires owner rescue".into()),
                Err(error) => return Err(format!("cannot reap matrix probe child: {error}")),
            }
            let survivors: Vec<_> = self
                .owned
                .iter()
                .filter(|identity| matrix_identity_alive(identity))
                .collect();
            if !survivors.is_empty() {
                return Err(format!(
                    "matrix probe left owned identities running: {survivors:?}"
                ));
            }
            Ok(())
        }

        fn record_identity(&mut self, identity: MatrixIdentity) {
            if !self
                .owned
                .iter()
                .any(|known| matrix_identity_matches(known, &identity))
            {
                self.owned.push(identity);
            }
        }

        fn record_ready_identity(&mut self, path: &std::path::Path) {
            let value: serde_json::Value = serde_json::from_slice(
                &std::fs::read(path).expect("complete trap-ready marker exists"),
            )
            .expect("complete trap-ready marker is JSON");
            let identity = MatrixIdentity {
                pid: value["pid"].as_i64().expect("ready PID") as i32,
                pgrp: value["pgrp"].as_i64().expect("ready process group") as i32,
                session: value["session"].as_i64().expect("ready session") as i32,
                start_time: value["start_time"].as_u64().expect("ready start time"),
                state: 'S',
            };
            self.record_identity(identity);
        }

        fn record_descendants(&mut self) {
            let root = self.pid();
            if !matrix_identity(root).is_some_and(|now| matrix_identity_matches(&self.owner, &now))
            {
                return;
            }
            let mut processes = Vec::new();
            let Ok(entries) = std::fs::read_dir("/proc") else {
                return;
            };
            for entry in entries.flatten() {
                let Ok(pid) = entry.file_name().to_string_lossy().parse::<i32>() else {
                    continue;
                };
                let Some(process) = matrix_identity(pid) else {
                    continue;
                };
                let parent = std::fs::read_to_string(format!("/proc/{pid}/stat"))
                    .ok()
                    .and_then(|stat| {
                        stat.rsplit_once(')')?
                            .1
                            .split_whitespace()
                            .nth(1)?
                            .parse::<i32>()
                            .ok()
                    });
                if let Some(parent) = parent {
                    processes.push((process, parent));
                }
            }
            let mut parents = std::collections::HashSet::from([root]);
            loop {
                let children: Vec<_> = processes
                    .iter()
                    .filter(|(_, parent)| parents.contains(parent))
                    .map(|(child, _)| child.clone())
                    .collect();
                let added = children
                    .iter()
                    .filter(|child| parents.insert(child.pid))
                    .count();
                for child in children {
                    self.record_identity(child);
                }
                if added == 0 {
                    break;
                }
            }
        }

        fn signal_owned_groups(&self, signal: i32) {
            let groups: std::collections::HashSet<_> =
                self.owned.iter().map(|id| id.pgrp).collect();
            for pgrp in groups {
                let known_member_is_live = self.owned.iter().any(|want| {
                    want.pgrp == pgrp
                        && matrix_identity(want.pid).is_some_and(|now| {
                            matrix_identity_matches(want, &now) && !matches!(now.state, 'Z' | 'X')
                        })
                });
                if known_member_is_live {
                    // SAFETY: each group is signalled only while a recorded PID/start/session
                    // identity still proves membership in this test-owned group.
                    unsafe { libc::kill(-pgrp, signal) };
                }
            }
        }

        fn wait_owned_stopped(&self, limit: Duration) -> bool {
            let deadline = std::time::Instant::now() + limit;
            while self.owned.iter().any(matrix_identity_alive) {
                if std::time::Instant::now() >= deadline {
                    return false;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            true
        }

        fn cleanup_owned(&self) -> bool {
            self.signal_owned_groups(libc::SIGTERM);
            if self.wait_owned_stopped(Duration::from_secs(5)) {
                return true;
            }
            self.signal_owned_groups(libc::SIGKILL);
            self.wait_owned_stopped(Duration::from_secs(5))
        }
    }

    #[cfg(target_os = "linux")]
    impl Drop for MatrixProbe {
        fn drop(&mut self) {
            self.release();
            self.release_pre_trap();
            self.record_descendants();
            if self.child.is_some() {
                let ordinary_wait = if std::thread::panicking() {
                    Duration::ZERO
                } else {
                    Duration::from_secs(30)
                };
                if self.wait_for(ordinary_wait).is_none() {
                    let pid = self.pid();
                    unsafe { libc::kill(pid, libc::SIGTERM) };
                    self.record_descendants();
                    if self.wait_for(Duration::from_secs(15)).is_none() {
                        unsafe { libc::kill(pid, libc::SIGKILL) };
                        if self.wait_for(Duration::from_secs(5)).is_none() {
                            eprintln!(
                                "matrix probe {pid} did not reap within bounded failure teardown"
                            );
                        }
                    }
                }
            }
            if !self.cleanup_owned() {
                eprintln!(
                    "matrix probe failure teardown left an owned identity running: {:?}",
                    self.owned
                );
            }
        }
    }

    #[cfg(target_os = "linux")]
    fn eventually(what: &str, mut condition: impl FnMut() -> bool) {
        let deadline = std::time::Instant::now() + Duration::from_secs(20);
        while !condition() {
            assert!(
                std::time::Instant::now() < deadline,
                "timed out waiting for {what}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[cfg(target_os = "linux")]
    fn matrix_probe(
        dir: &std::path::Path,
        bypass_wait: bool,
        signal_setup_fail: bool,
        hold_stage: Option<&str>,
        trial_mode: &str,
        tasks: &str,
    ) -> MatrixProbe {
        matrix_probe_with_pre_trap(
            dir,
            bypass_wait,
            signal_setup_fail,
            hold_stage,
            trial_mode,
            tasks,
            false,
        )
    }

    #[cfg(target_os = "linux")]
    #[derive(Default)]
    struct MatrixProbeControls {
        hold_before_trap: bool,
        pending_hold_at: Option<usize>,
        spawn_hold: bool,
        trials: Option<u32>,
        missing_trial_executable: bool,
        pipe_stdout: bool,
        pipe_stderr: bool,
        real_worker: bool,
        envelope: bool,
        source_hold: bool,
    }

    #[cfg(target_os = "linux")]
    fn matrix_probe_with_pre_trap(
        dir: &std::path::Path,
        bypass_wait: bool,
        signal_setup_fail: bool,
        hold_stage: Option<&str>,
        trial_mode: &str,
        tasks: &str,
        hold_before_trap: bool,
    ) -> MatrixProbe {
        matrix_probe_config(
            dir,
            bypass_wait,
            signal_setup_fail,
            hold_stage,
            trial_mode,
            tasks,
            MatrixProbeControls {
                hold_before_trap,
                ..MatrixProbeControls::default()
            },
        )
    }

    #[cfg(target_os = "linux")]
    fn matrix_probe_config(
        dir: &std::path::Path,
        bypass_wait: bool,
        signal_setup_fail: bool,
        hold_stage: Option<&str>,
        trial_mode: &str,
        tasks: &str,
        controls: MatrixProbeControls,
    ) -> MatrixProbe {
        use std::os::unix::fs::PermissionsExt;
        use std::process::Command;

        let script = dir.join("trial-helper.sh");
        std::fs::write(
            &script,
            r#"#!/bin/sh
task= agent=
while [ "$#" -gt 0 ]; do
  case "$1" in
    --task) task=$2; shift 2 ;;
    --test-error-row) error_row=$2; shift 2 ;;
    --test-pass-row) pass_row=$2; shift 2 ;;
    --agent) agent=$2; shift 2 ;;
    *) shift ;;
  esac
done
stat_tail=$(sed 's/^.*) //' "/proc/$$/stat")
set -- $stat_tail
ready="$EVAL_TEST_MATRIX_TRIAL_PID"
tmp="$ready.tmp.$$"
printf '{"pid":%s,"pgrp":%s,"session":%s,"start_time":%s}\n' "$$" "$3" "$4" "${20}" > "$tmp"
if [ -n "${EVAL_TEST_MATRIX_PRE_TRAP_HOLD_DIR:-}" ]; then
  mkdir -p "$EVAL_TEST_MATRIX_PRE_TRAP_HOLD_DIR"
  touch "$EVAL_TEST_MATRIX_PRE_TRAP_HOLD_DIR/entered"
  while [ ! -e "$EVAL_TEST_MATRIX_PRE_TRAP_HOLD_DIR/release" ]; do :; done
fi
interrupt() {
  trap '' TERM INT
  touch "$EVAL_TEST_MATRIX_CLEANUP_ENTERED"
  while [ ! -e "$EVAL_TEST_MATRIX_RELEASE" ]; do :; done
  printf '%s\n' "$error_row"
  exit 0
}
trap interrupt TERM INT
if [ -n "${EVAL_TEST_MATRIX_LAUNCH_LOG:-}" ]; then printf '%s\n' "$task" >> "$EVAL_TEST_MATRIX_LAUNCH_LOG"; fi
mv "$tmp" "$ready"
if [ "$EVAL_TEST_MATRIX_TRIAL_MODE" = holder ]; then
  sleep 1000 2>/dev/null &
  holder_tmp="$EVAL_TEST_MATRIX_HOLDER_PID.tmp.$$"
  printf '%s\n' "$!" > "$holder_tmp"
  touch "$EVAL_TEST_MATRIX_HOLDER_PID.entered"
  while [ ! -e "$EVAL_TEST_MATRIX_HOLDER_PID.release" ]; do :; done
  mv "$holder_tmp" "$EVAL_TEST_MATRIX_HOLDER_PID"
  exit 0
fi
if [ "$EVAL_TEST_MATRIX_TRIAL_MODE" = cleanup-unproved ]; then
  printf '%s\n' 'swarmail-evals: harness error: trial_cleanup_unproved' >&2
  printf '%s\n' "$error_row"
  exit 2
fi
if [ "$EVAL_TEST_MATRIX_TRIAL_MODE" = complete ]; then
  printf '%s\n' "$pass_row"
  exit 0
fi
while :; do :; done
"#,
        )
        .unwrap();
        let mut permissions = std::fs::metadata(&script).unwrap().permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&script, permissions).unwrap();
        let agents = dir.join("agents.json");
        std::fs::write(&agents, r#"[{"label":"oracle","argv":[]}]"#).unwrap();
        let hold = hold_stage.map(|stage| dir.join(stage));
        let release = hold
            .as_ref()
            .map(|path| path.join("release"))
            .unwrap_or_else(|| dir.join("release"));
        let pre_trap_dir = dir.join("pre-trap");
        let pre_trap_release = pre_trap_dir.join("release");
        let pending = dir.join("wait-pending");
        let cleanup = dir.join("cleanup-entered");
        let stdout = std::fs::File::create(dir.join("stdout.log")).unwrap();
        let mut cmd = Command::new(std::env::current_exe().unwrap());
        cmd.args([
            "--exact",
            "tests::matrix_probe_entrypoint",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(MATRIX_PROBE_ENV, "1")
        .env("EVAL_TEST_MATRIX_SYNTHETIC_ROW", "1")
        .env("EVAL_TEST_MATRIX_AGENTS", &agents)
        .env("EVAL_TEST_MATRIX_TASKS", tasks)
        .env("EVAL_TEST_MATRIX_TRIAL_MODE", trial_mode)
        .env(MATRIX_TRIAL_EXE_ENV, &script)
        .env(MATRIX_WAIT_PENDING_ENV, &pending)
        .env(MATRIX_CLEANUP_ENTERED_ENV, &cleanup)
        .env(MATRIX_RELEASE_ENV, &release)
        .env(MATRIX_TRIAL_PID_ENV, dir.join("trial.pid"))
        .env(MATRIX_SIGNAL_LOG_ENV, dir.join("signals.log"))
        .env(MATRIX_TRIAL_START_ENV, dir.join("trial-start.ns"))
        .env(MATRIX_SIGNAL_OBSERVED_ENV, dir.join("signal-observed.ns"))
        .env(MATRIX_EOF_TIMEOUT_ENV, dir.join("eof-timeout"))
        .env(MATRIX_CHILD_REAPED_ENV, dir.join("trial-reaped"))
        .env(MATRIX_OUTPUT_TIMEOUT_ENV, dir.join("output-timeout"))
        .env(
            MATRIX_OUTPUT_ACK_PENDING_ENV,
            dir.join("output-ack-pending"),
        )
        .env("EVAL_TEST_MATRIX_LAUNCH_LOG", dir.join("launches.log"))
        .env("EVAL_TEST_MATRIX_HOLDER_PID", dir.join("holder.pid"))
        .env(runner::SWARMAIL_BIN_ENV, "/bin/true")
        .env("EVAL_TEST_MATRIX_RELEASE", &release)
        .stdout(if controls.pipe_stdout {
            Stdio::piped()
        } else {
            Stdio::from(stdout)
        })
        .stderr(if controls.pipe_stderr {
            Stdio::piped()
        } else {
            Stdio::null()
        });
        if let Some(trials) = controls.trials {
            cmd.env(MATRIX_TRIALS_ENV, trials.to_string());
        }
        if let Some(at) = controls.pending_hold_at {
            cmd.env(MATRIX_PENDING_HOLD_ENV, dir.join("pending"));
            cmd.env(MATRIX_PENDING_HOLD_AT_ENV, at.to_string());
        }
        if controls.spawn_hold {
            cmd.env(MATRIX_SPAWN_HOLD_ENV, dir.join("spawned"));
        }
        if controls.missing_trial_executable {
            cmd.env(MATRIX_TRIAL_EXE_ENV, dir.join("missing-trial"));
        }
        if bypass_wait {
            cmd.env("EVAL_TEST_MATRIX_BYPASS_WAIT", "1");
        }
        if signal_setup_fail {
            cmd.env("EVAL_TEST_MATRIX_SIGNAL_SETUP_FAIL", "1");
        }
        if controls.hold_before_trap {
            cmd.env(MATRIX_PRE_TRAP_HOLD_ENV, &pre_trap_dir);
        }
        if let Some(hold) = hold.as_ref() {
            let name = match hold_stage.unwrap() {
                "admission" => MATRIX_ADMISSION_HOLD_ENV,
                "commit" => MATRIX_COMMIT_HOLD_ENV,
                "final" => MATRIX_FINAL_HOLD_ENV,
                other => panic!("unknown matrix hold stage {other}"),
            };
            cmd.env(name, hold);
        }
        if controls.source_hold {
            let cargo = dir.join("forbidden-cargo.sh");
            std::fs::write(
                &cargo,
                format!(
                    "#!/bin/sh\ntouch '{}'/cargo-started\nexit 1\n",
                    dir.display()
                ),
            )
            .unwrap();
            std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o700)).unwrap();
            cmd.env_remove(runner::SWARMAIL_BIN_ENV)
                .env("CARGO", cargo)
                .env("EVAL_TEST_MATRIX_SOURCE_COMMIT_HOLD", dir.join("source"));
        }
        if controls.real_worker {
            let worker = built_evals_executable();
            cmd.env(MATRIX_TRIAL_EXE_ENV, &worker)
                .env(
                    runner::SWARMAIL_BIN_ENV,
                    runner::resolve_swarmail_bin().unwrap(),
                )
                .env_remove("EVAL_TEST_MATRIX_SYNTHETIC_ROW")
                .env("EVAL_TEST_MATRIX_ARTIFACTS", dir.join("evidence"));
            std::fs::write(&agents, serde_json::to_vec(&serde_json::json!([{ "label": "real-oracle", "argv": [worker, "agent", "oracle"] }])).unwrap()).unwrap();
        }
        if controls.envelope {
            cmd.env("EVAL_TEST_MATRIX_ENVELOPE_RELEASE", dir.join("expire"))
                .env(
                    "EVAL_TEST_MATRIX_ENVELOPE_REQUESTED",
                    dir.join("envelope-requested"),
                );
        }
        let mut script_text = std::fs::read_to_string(&script).unwrap();
        let mut setup = String::from("#!/bin/sh\n");
        for (key, value) in cmd.get_envs() {
            if key.to_string_lossy().starts_with("EVAL_TEST_MATRIX_")
                && let Some(value) = value
            {
                setup.push_str(&format!(
                    "export {}='{}'\n",
                    key.to_str().unwrap(),
                    value.to_str().unwrap().replace('\'', "'\\''")
                ));
            }
        }
        script_text = script_text.replacen("#!/bin/sh\n", &setup, 1);
        std::fs::write(&script, script_text).unwrap();
        let child = cmd.spawn().unwrap();
        let owner = matrix_identity(child.id() as i32).expect("matrix probe owner identity");
        MatrixProbe {
            child: Some(child),
            owner,
            release,
            pre_trap_release,
            owned: Vec::new(),
        }
    }

    #[cfg(target_os = "linux")]
    fn matrix_wait_fence_case(bypass_wait: bool, signal: i32) {
        let dir = tempfile::tempdir().unwrap();
        let mut matrix = matrix_probe_with_pre_trap(
            dir.path(),
            bypass_wait,
            false,
            None,
            "held",
            "signup,otp",
            true,
        );
        let cleanup = dir.path().join("cleanup-entered");
        let pending = dir.path().join("wait-pending");
        let trial_pid_file = dir.path().join("trial.pid");
        let pre_trap = dir.path().join("pre-trap");
        eventually("helper before trap installation", || {
            pre_trap.join("entered").is_file()
        });
        matrix.record_descendants();
        assert!(
            !trial_pid_file.exists(),
            "no PID-only readiness is published before traps"
        );
        assert!(
            matrix.try_wait().is_none(),
            "matrix remains live before readiness"
        );
        assert!(
            matrix.owned.iter().any(matrix_identity_alive),
            "the test-owned helper is recorded while it is held before trap installation"
        );
        matrix.release_pre_trap();
        eventually("atomic complete trap-ready marker", || {
            trial_pid_file.is_file()
        });
        matrix.record_ready_identity(&trial_pid_file);
        let active = matrix.owned.last().unwrap().clone();
        assert!(
            matrix_identity_alive(&active),
            "the acknowledged helper identity is live"
        );

        // Signal only the matrix PID, and only after its active helper has
        // atomically acknowledged that its own TERM/INT trap is installed.
        unsafe { libc::kill(matrix.pid(), signal) };
        eventually("the active trial cleanup hold", || cleanup.is_file());

        if bypass_wait {
            eventually(
                "the negative-control matrix exit while cleanup is held",
                || matrix.try_wait().is_some(),
            );
            assert!(
                !pending.exists(),
                "bypassing the wait fence cannot acknowledge a pending wait"
            );
            assert!(
                matrix_identity_alive(&active),
                "the negative control exits while owned work is still held"
            );
            assert!(
                matrix.finish().is_err(),
                "the checked guard rejects the live owned trial before rescue"
            );
            matrix.release();
            assert!(matrix.wait().success());
            eventually("the released negative-control trial to stop", || {
                !matrix_identity_alive(&active)
            });
            let start_ns: u128 = std::fs::read_to_string(dir.path().join("trial-start.ns"))
                .unwrap()
                .parse()
                .unwrap();
            let signal_ns: u128 = std::fs::read_to_string(dir.path().join("signal-observed.ns"))
                .unwrap()
                .parse()
                .unwrap();
            assert!(
                signal_ns >= start_ns,
                "the observed signal follows trial start"
            );
            let lower_ms = ((signal_ns - start_ns) / 1_000_000) as u64;
            let stdout = std::fs::read_to_string(dir.path().join("stdout.log")).unwrap();
            let rows = stdout
                .lines()
                .filter_map(|line| {
                    let json = line.get(line.find('{')?..)?;
                    serde_json::from_str::<TrialResult>(json).ok()
                })
                .collect::<Vec<_>>();
            assert_eq!(
                rows.len(),
                2,
                "active and unstarted slots are emitted: {stdout}"
            );
            assert_eq!(rows[0].outcome, Outcome::HarnessError);
            assert_eq!(rows[0].agent_exit_status, None);
            assert!(rows[0].agent_exits.is_empty());
            assert!(rows[0].wall_time_ms > 0);
            assert!(
                rows[0].wall_time_ms + 1 >= lower_ms && rows[0].wall_time_ms <= lower_ms + 1_000,
                "active row time is bracketed by the trial-start and signal events: lower={lower_ms}ms, row={}ms",
                rows[0].wall_time_ms
            );
            assert_eq!(rows[1].outcome, Outcome::HarnessError);
            assert_eq!(rows[1].wall_time_ms, 0);
            assert_eq!(rows[1].agent_exit_status, None);
            assert!(rows[1].agent_exits.is_empty());
            assert_ne!(rows[0].trial_id, rows[1].trial_id);
            assert!(matrix.finish().is_ok(), "negative-control owner was reaped");
        } else {
            eventually("the child's actual wait future returning Pending", || {
                pending.is_file()
            });
            assert!(
                matrix.wait_for(Duration::from_millis(50)).is_none(),
                "the matrix wait remains bounded and retains its child handle"
            );
            assert!(matrix.try_wait().is_none());
            assert!(
                matrix_identity_alive(&active),
                "the trial remains live at the held cleanup boundary"
            );
            matrix.release();
            assert!(matrix.wait().success());
            assert!(
                !matrix_identity_alive(&active),
                "trial exited before matrix completion"
            );
            let stdout = std::fs::read_to_string(dir.path().join("stdout.log")).unwrap();
            let rows = stdout
                .lines()
                .filter_map(|line| {
                    let json = line.get(line.find('{')?..)?;
                    serde_json::from_str::<TrialResult>(json).ok()
                })
                .collect::<Vec<_>>();
            assert_eq!(
                rows.len(),
                2,
                "active and unstarted rows are accounted: {stdout}"
            );
            assert_eq!(rows[0].outcome, Outcome::HarnessError);
            assert!(rows[0].wall_time_ms > 0);
            assert!(rows[0].agent_exits.is_empty());
            assert_eq!(rows[1].outcome, Outcome::HarnessError);
            assert_eq!(rows[1].wall_time_ms, 0);
            assert_eq!(rows[1].agent_exit_status, None);
            assert!(rows[1].agent_exits.is_empty());
            assert_ne!(rows[0].trial_id, rows[1].trial_id);
            assert!(matrix.finish().is_ok(), "wait-fenced owner was reaped");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn matrix_completion_fence_is_observed_and_its_negative_control_exits_early() {
        let _trial_scope = crate::test_support::trial_scope();
        for signal in [libc::SIGTERM, libc::SIGINT] {
            matrix_wait_fence_case(false, signal);
            matrix_wait_fence_case(true, signal);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn matrix_probe_readiness_unwind_releases_and_reaps_owned_processes() {
        let _trial_scope = crate::test_support::trial_scope();
        let dir = tempfile::tempdir().unwrap();
        let ready = dir.path().join("trial.pid");
        let mut owned = Vec::new();
        let mut matrix_pid = 0;
        let unwind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut matrix = matrix_probe_with_pre_trap(
                dir.path(),
                false,
                false,
                None,
                "held",
                "signup,otp",
                true,
            );
            matrix_pid = matrix.pid();
            eventually("pre-trap readiness hold", || {
                dir.path().join("pre-trap/entered").is_file()
            });
            matrix.record_descendants();
            owned = matrix.owned.clone();
            assert!(
                !ready.exists(),
                "failure occurs before trap-ready publication"
            );
            assert!(matrix.try_wait().is_none());
            std::panic::resume_unwind(Box::new("injected assertion unwind"));
        }));
        assert!(unwind.is_err());
        assert!(
            matrix_identity(matrix_pid).is_none(),
            "matrix probe was reaped"
        );
        assert!(
            !owned.is_empty(),
            "the guard retained identities before unwind"
        );
        assert!(
            owned
                .iter()
                .all(|identity| !matrix_identity_alive(identity)),
            "readiness-failure teardown stopped every retained identity: {owned:?}"
        );
    }

    #[cfg(target_os = "linux")]
    fn matrix_probe_rows(dir: &std::path::Path) -> Vec<TrialResult> {
        let stdout = std::fs::read_to_string(dir.join("stdout.log")).unwrap();
        stdout
            .lines()
            .filter_map(|line| {
                let json = line.get(line.find('{')?..)?;
                serde_json::from_str::<TrialResult>(json).ok()
            })
            .collect()
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn matrix_owner_test_controls_cover_setup_admission_commit_and_final_row() {
        let _trial_scope = crate::test_support::trial_scope();
        let setup = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe(setup.path(), false, true, None, "complete", "signup,otp");
        assert!(probe.wait().success());
        assert!(!setup.path().join("trial.pid").exists());
        let rows = matrix_probe_rows(setup.path());
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|row| {
            row.outcome == Outcome::HarnessError
                && row.wall_time_ms == 0
                && row.agent_exits.is_empty()
        }));

        let admission = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe(
            admission.path(),
            false,
            false,
            Some("admission"),
            "complete",
            "signup,otp",
        );
        let hold = admission.path().join("admission");
        eventually("matrix admission control", || {
            hold.join("entered").is_file()
        });
        unsafe { libc::kill(probe.pid(), libc::SIGTERM) };
        eventually("matrix admission signal", || {
            hold.join("signal-term").is_file()
        });
        probe.release();
        assert!(probe.wait().success());
        assert!(!admission.path().join("trial.pid").exists());
        let rows = matrix_probe_rows(admission.path());
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|row| row.wall_time_ms == 0));

        let commit = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe(
            commit.path(),
            false,
            false,
            Some("commit"),
            "complete",
            "signup,otp",
        );
        let hold = commit.path().join("commit");
        eventually("matrix commit control", || hold.join("entered").is_file());
        assert!(matrix_probe_rows(commit.path()).is_empty());
        unsafe { libc::kill(probe.pid(), libc::SIGTERM) };
        eventually("matrix commit signal", || {
            hold.join("signal-term").is_file()
        });
        probe.release();
        assert!(probe.wait().success());
        let rows = matrix_probe_rows(commit.path());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].outcome, Outcome::HarnessError);
        assert_eq!(rows[0].agent_exit_status, Some(0));
        assert_eq!(rows[0].agent_exits.len(), 0);
        assert_eq!(rows[1].outcome, Outcome::HarnessError);
        assert_eq!(rows[1].wall_time_ms, 0);

        let final_row = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe(
            final_row.path(),
            false,
            false,
            Some("final"),
            "complete",
            "signup",
        );
        let hold = final_row.path().join("final");
        eventually("matrix final-row control", || {
            hold.join("entered").is_file()
        });
        let committed = std::fs::read(final_row.path().join("stdout.log")).unwrap();
        let rows = matrix_probe_rows(final_row.path());
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].outcome, Outcome::Pass);
        unsafe { libc::kill(probe.pid(), libc::SIGTERM) };
        eventually("matrix final-row signal", || {
            hold.join("signal-term").is_file()
        });
        probe.release();
        assert!(probe.wait().success());
        let finished = std::fs::read(final_row.path().join("stdout.log")).unwrap();
        assert!(
            finished.starts_with(&committed),
            "the committed final row remains an immutable byte prefix"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn pending_matrix_decisions_observe_queued_signals_and_retain_spawned_children() {
        let _trial_scope = crate::test_support::trial_scope();
        let before_spawn = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe_config(
            before_spawn.path(),
            false,
            false,
            None,
            "complete",
            "signup,otp",
            MatrixProbeControls {
                pending_hold_at: Some(2),
                ..MatrixProbeControls::default()
            },
        );
        let pending = before_spawn.path().join("pending");
        eventually("the pending check before spawn", || {
            pending.join("entered").is_file()
        });
        unsafe { libc::kill(probe.pid(), libc::SIGTERM) };
        eventually("queued TERM acknowledgement", || {
            pending.join("signal-term").is_file()
        });
        std::fs::write(pending.join("release"), b"release").unwrap();
        assert!(probe.wait().success());
        assert!(!before_spawn.path().join("launches.log").exists());
        let rows = matrix_probe_rows(before_spawn.path());
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|row| {
            row.outcome == Outcome::HarnessError
                && row.wall_time_ms == 0
                && row.agent_exit_status.is_none()
                && row.agent_exits.is_empty()
        }));
        assert!(rows.iter().all(|row| !row.trial_id.is_empty()));
        assert_eq!(
            rows.iter()
                .map(|row| row.trial_id.as_str())
                .collect::<std::collections::HashSet<_>>()
                .len(),
            2
        );

        let between_rows = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe_config(
            between_rows.path(),
            false,
            false,
            None,
            "complete",
            "signup,otp",
            MatrixProbeControls {
                pending_hold_at: Some(5),
                ..MatrixProbeControls::default()
            },
        );
        let pending = between_rows.path().join("pending");
        eventually("the production between-row pending check", || {
            pending.join("entered").is_file()
        });
        let launches = std::fs::read_to_string(between_rows.path().join("launches.log")).unwrap();
        assert_eq!(launches.lines().collect::<Vec<_>>(), ["signup"]);
        unsafe { libc::kill(probe.pid(), libc::SIGINT) };
        eventually("queued INT acknowledgement", || {
            pending.join("signal-int").is_file()
        });
        std::fs::write(pending.join("release"), b"release").unwrap();
        assert!(probe.wait().success());
        let rows = matrix_probe_rows(between_rows.path());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].outcome, Outcome::Pass);
        assert_eq!(rows[1].outcome, Outcome::HarnessError);
        assert_eq!(rows[1].wall_time_ms, 0);
        assert_eq!(
            std::fs::read_to_string(between_rows.path().join("launches.log"))
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            ["signup"]
        );

        let before_enqueue = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe_config(
            before_enqueue.path(),
            false,
            false,
            None,
            "complete",
            "signup,otp",
            MatrixProbeControls {
                pending_hold_at: Some(4),
                ..MatrixProbeControls::default()
            },
        );
        let pending = before_enqueue.path().join("pending");
        eventually("the pending check before enqueue", || {
            pending.join("entered").is_file()
        });
        unsafe { libc::kill(probe.pid(), libc::SIGTERM) };
        eventually("queued TERM acknowledgement", || {
            pending.join("signal-term").is_file()
        });
        std::fs::write(pending.join("release"), b"release").unwrap();
        assert!(probe.wait().success());
        let rows = matrix_probe_rows(before_enqueue.path());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].outcome, Outcome::HarnessError);
        assert_eq!(rows[0].agent_exit_status, Some(0));
        assert_eq!(rows[1].outcome, Outcome::HarnessError);
        assert_eq!(rows[1].wall_time_ms, 0);
        assert_eq!(
            std::fs::read_to_string(before_enqueue.path().join("launches.log"))
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            ["signup"]
        );

        let issued = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe_config(
            issued.path(),
            false,
            false,
            None,
            "held",
            "signup,otp",
            MatrixProbeControls {
                spawn_hold: true,
                ..MatrixProbeControls::default()
            },
        );
        let spawned = issued.path().join("spawned");
        eventually("the already-issued child hold", || {
            spawned.join("entered").is_file()
        });
        let trial_ready = issued.path().join("trial.pid");
        eventually("the issued trial's trap-ready identity", || {
            trial_ready.is_file()
        });
        probe.record_ready_identity(&trial_ready);
        let active = probe.owned.last().unwrap().clone();
        assert!(matrix_identity_alive(&active));
        unsafe { libc::kill(probe.pid(), libc::SIGTERM) };
        std::fs::write(spawned.join("release"), b"release").unwrap();
        let cleanup = issued.path().join("cleanup-entered");
        eventually(
            "the retained child to receive forwarded termination",
            || cleanup.is_file(),
        );
        let pending_wait = issued.path().join("wait-pending");
        eventually("the retained child wait to remain pending", || {
            pending_wait.is_file()
        });
        assert!(probe.try_wait().is_none());
        assert!(matrix_identity_alive(&active));
        probe.release();
        assert!(probe.wait().success());
        assert!(!matrix_identity_alive(&active));
        let rows = matrix_probe_rows(issued.path());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].outcome, Outcome::HarnessError);
        assert_eq!(rows[1].wall_time_ms, 0);
        assert_eq!(
            std::fs::read_to_string(issued.path().join("launches.log"))
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            ["signup"]
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn mixed_signals_during_matrix_cleanup_do_not_bypass_the_retained_wait() {
        let _trial_scope = crate::test_support::trial_scope();
        let dir = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe(dir.path(), false, false, None, "held", "signup,otp");
        let active_file = dir.path().join("trial.pid");
        eventually("active trial readiness", || active_file.is_file());
        probe.record_ready_identity(&active_file);
        let active = probe.owned.last().unwrap().clone();
        unsafe { libc::kill(probe.pid(), libc::SIGTERM) };
        let cleanup = dir.path().join("cleanup-entered");
        let pending = dir.path().join("wait-pending");
        let log = dir.path().join("signals.log");
        eventually("first forwarded signal and held cleanup", || {
            cleanup.is_file()
                && pending.is_file()
                && std::fs::read_to_string(&log).is_ok_and(|contents| contents.lines().count() == 1)
        });
        assert_eq!(
            std::fs::read_to_string(&log)
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            ["term-forward"]
        );
        for (index, (signal, _)) in [(libc::SIGINT, "int-repeat"), (libc::SIGTERM, "term-repeat")]
            .into_iter()
            .enumerate()
        {
            unsafe { libc::kill(probe.pid(), signal) };
            eventually("mixed signal acknowledgement", || {
                std::fs::read_to_string(&log)
                    .is_ok_and(|contents| contents.lines().count() == index + 2)
            });
        }
        assert_eq!(
            std::fs::read_to_string(&log)
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            ["term-forward", "int-repeat", "term-repeat"]
        );
        assert!(probe.try_wait().is_none());
        assert!(matrix_identity_alive(&active));
        probe.release();
        assert!(probe.wait().success());
        assert!(!matrix_identity_alive(&active));
        let rows = matrix_probe_rows(dir.path());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].outcome, Outcome::HarnessError);
        assert_eq!(rows[1].wall_time_ms, 0);
        assert_eq!(
            std::fs::read_to_string(dir.path().join("launches.log"))
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            ["signup"]
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn matrix_spawn_failure_keeps_all_rows_and_unknown_agent_statuses() {
        let _trial_scope = crate::test_support::trial_scope();
        let dir = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe_config(
            dir.path(),
            false,
            false,
            None,
            "complete",
            "signup,otp",
            MatrixProbeControls {
                missing_trial_executable: true,
                ..MatrixProbeControls::default()
            },
        );
        assert!(probe.wait().success());
        assert!(!dir.path().join("launches.log").exists());
        let rows = matrix_probe_rows(dir.path());
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|row| {
            row.outcome == Outcome::HarnessError
                && row.agent_exit_status.is_none()
                && row.agent_exits.is_empty()
                && row.trial_id != "matrix-probe"
        }));
        assert_eq!(
            rows.iter()
                .map(|row| row.trial_id.as_str())
                .collect::<std::collections::HashSet<_>>()
                .len(),
            2
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn matrix_stdout_backpressure_is_bounded_and_still_observes_signals() {
        let _trial_scope = crate::test_support::trial_scope();
        use std::io::BufRead;
        let dir = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe_config(
            dir.path(),
            false,
            false,
            Some("admission"),
            "complete",
            "signup",
            MatrixProbeControls {
                trials: Some(5000),
                pipe_stdout: true,
                pipe_stderr: true,
                ..MatrixProbeControls::default()
            },
        );
        let hold = dir.path().join("admission");
        eventually("refusal-only matrix admission hold", || {
            hold.join("entered").is_file()
        });
        unsafe { libc::kill(probe.pid(), libc::SIGTERM) };
        eventually("admission signal acknowledgement", || {
            hold.join("signal-term").is_file()
        });
        probe.release();
        let ack_pending = dir.path().join("output-ack-pending");
        eventually("matrix output acknowledgement wait", || {
            ack_pending.is_file()
        });
        // An acknowledgement can be pending on the first, writable row.
        // Keep interrupting until the writer wait itself acknowledges one;
        // a marker from an earlier row is not synchronization with backpressure.
        eventually("the blocked writer acknowledges interruption", || {
            if std::fs::read_to_string(dir.path().join("signals.log"))
                .is_ok_and(|log| log.lines().any(|event| event == "write-int"))
            {
                true
            } else {
                unsafe { libc::kill(probe.pid(), libc::SIGINT) };
                false
            }
        });
        let stderr = probe.child.as_mut().unwrap().stderr.take().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut reader = std::io::BufReader::new(stderr);
            let mut line = String::new();
            while reader.read_line(&mut line).unwrap_or(0) > 0 {
                if line.contains("stdout made no progress for five seconds") {
                    let _ = tx.send(line.clone());
                }
                line.clear();
            }
        });
        let diagnostic = rx
            .recv_timeout(Duration::from_secs(12))
            .expect("the real unread pipe reached the fixed output acknowledgement deadline");
        assert!(diagnostic.contains("stdout made no progress for five seconds"));
        assert!(dir.path().join("output-timeout").is_file());
        assert!(
            std::fs::read_to_string(dir.path().join("signals.log"))
                .unwrap()
                .lines()
                .any(|event| event == "write-int"),
            "the writer wait continues observing interruption while stdout is blocked"
        );
        let mut stdout = probe.child.as_mut().unwrap().stdout.take().unwrap();
        let mut drained = Vec::new();
        std::io::Read::read_to_end(&mut stdout, &mut drained).unwrap();
        assert!(probe.wait().success());
        assert!(drained.windows(1).any(|byte| byte[0] == b'\n'));
    }

    /// The one complete PID line a published identity file may hold: ASCII
    /// decimal digits and a single `\n`, with a value in `1..=i32::MAX`.
    /// Total over its input; a truncated prefix such as `1` of `12345` is
    /// refused, so a partial write can never become an owned identity.
    #[cfg(target_os = "linux")]
    fn complete_pid_line(bytes: &[u8]) -> Option<i32> {
        let digits = bytes.strip_suffix(b"\n")?;
        if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
            return None;
        }
        std::str::from_utf8(digits)
            .ok()?
            .parse::<i32>()
            .ok()
            .filter(|pid| *pid > 0)
    }

    /// Reads `path` exactly once and requires a complete PID line. Never a
    /// wait condition: a writer that stops being atomic fails loudly here.
    #[cfg(target_os = "linux")]
    fn published_pid(label: &str, path: &std::path::Path) -> i32 {
        let bytes = std::fs::read(path)
            .unwrap_or_else(|error| panic!("{label} at {} unreadable: {error}", path.display()));
        complete_pid_line(&bytes).unwrap_or_else(|| {
            panic!(
                "{label} at {} is not one complete PID line; bytes read: {bytes:?}",
                path.display()
            )
        })
    }

    /// The `holder.pid.tmp.*` staging entries in `dir`, sorted.
    #[cfg(target_os = "linux")]
    fn holder_temp_entries(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("holder.pid.tmp."))
            })
            .collect();
        entries.sort();
        entries
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn holder_pid_line_is_accepted_only_when_complete() {
        let rejected: [&[u8]; 12] = [
            b"",
            b"1234",
            b"\n",
            b"1234\n5678\n",
            b" 1234\n",
            b"1234 \n",
            b"12a4\n",
            b"0\n",
            b"-5\n",
            b"+5\n",
            b"2147483648\n",
            b"99999999999999999999\n",
        ];
        for input in rejected {
            assert_eq!(complete_pid_line(input), None, "{input:?}");
        }
        assert_eq!(complete_pid_line(b"1234\n"), Some(1234));
        assert_eq!(complete_pid_line(b"2147483647\n"), Some(i32::MAX));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn matrix_post_exit_inherited_pipe_is_bounded_and_holder_is_reaped_by_the_test() {
        let _trial_scope = crate::test_support::trial_scope();
        use std::io::Read;
        let dir = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe_config(
            dir.path(),
            false,
            false,
            None,
            "holder",
            "signup,otp",
            MatrixProbeControls {
                pipe_stderr: true,
                ..MatrixProbeControls::default()
            },
        );
        let holder_file = dir.path().join("holder.pid");
        let staged_marker = dir.path().join("holder.pid.entered");
        eventually(
            &format!(
                "holder.pid staging marker {} or publication at {}",
                staged_marker.display(),
                holder_file.display()
            ),
            || staged_marker.is_file() || holder_file.exists(),
        );
        assert!(
            !holder_file.exists(),
            "holder.pid at {} was published without staging its complete PID first (no {})",
            holder_file.display(),
            staged_marker.display()
        );
        let staged_entries = holder_temp_entries(dir.path());
        assert_eq!(
            staged_entries.len(),
            1,
            "exactly one staged holder.pid.tmp.* entry while the gate holds: {staged_entries:?}"
        );
        let staged_pid = published_pid("staged holder.pid", &staged_entries[0]);
        std::fs::write(dir.path().join("holder.pid.release"), b"release").unwrap();
        eventually(
            &format!("holder.pid published at {}", holder_file.display()),
            || holder_file.is_file(),
        );
        let holder_pid = published_pid("holder.pid", &holder_file);
        assert_eq!(
            holder_pid,
            staged_pid,
            "holder.pid at {} must carry the staged PID",
            holder_file.display()
        );
        assert_eq!(
            holder_temp_entries(dir.path()),
            Vec::<std::path::PathBuf>::new(),
            "holder.pid was renamed into place, so no holder.pid.tmp.* remains"
        );
        let holder = matrix_identity(holder_pid).expect("holder identity");
        probe.record_identity(holder.clone());
        probe.record_ready_identity(&dir.path().join("trial.pid"));
        let trial = probe
            .owned
            .iter()
            .find(|id| id.pid != holder.pid)
            .unwrap()
            .clone();
        assert!(matrix_identity_alive(&holder));
        let eof_deadline = std::time::Instant::now() + Duration::from_secs(10);
        while !(dir.path().join("trial-reaped").is_file()
            && dir.path().join("eof-timeout").is_file())
            && std::time::Instant::now() < eof_deadline
        {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            dir.path().join("trial-reaped").is_file() && dir.path().join("eof-timeout").is_file(),
            "missing EOF completion markers; trial={trial:?} current={:?}; holder={holder:?} current={:?}; stdout={}",
            matrix_identity(trial.pid),
            matrix_identity(holder.pid),
            std::fs::read_to_string(dir.path().join("stdout.log")).unwrap_or_default()
        );
        assert!(probe.wait().success());
        assert!(
            !matrix_identity_alive(&trial),
            "the exited trial child was reaped"
        );
        assert!(
            matrix_identity_alive(&holder),
            "the inherited descriptor remained open at return"
        );
        let mut stderr = String::new();
        probe
            .child
            .as_mut()
            .unwrap()
            .stderr
            .take()
            .unwrap()
            .read_to_string(&mut stderr)
            .unwrap();
        assert!(
            stderr.contains("trial stdout remained open more than five seconds after child exit"),
            "{stderr}"
        );
        assert!(
            probe.cleanup_owned(),
            "the test-owned holder is explicitly reaped"
        );
        assert!(!matrix_identity_alive(&holder));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn source_observation_cancellation_stays_latched_before_cargo_admission() {
        let _trial_scope = crate::test_support::trial_scope();
        for signal in [libc::SIGTERM, libc::SIGINT] {
            let dir = tempfile::tempdir().unwrap();
            let mut probe = matrix_probe_config(
                dir.path(),
                false,
                false,
                None,
                "complete",
                "signup,otp",
                MatrixProbeControls {
                    source_hold: true,
                    ..Default::default()
                },
            );
            let hold = dir.path().join("source");
            eventually("source observation before cleanup/admission", || {
                hold.join("entered").exists()
            });
            unsafe {
                libc::kill(probe.pid(), signal);
            }
            eventually("source cancellation acknowledged", || {
                hold.join(if signal == libc::SIGTERM {
                    "signal-term"
                } else {
                    "signal-int"
                })
                .exists()
            });
            std::fs::write(hold.join("release"), b"release observed source cleanup").unwrap();
            assert!(probe.wait().success());
            assert!(!dir.path().join("cargo-started").exists());
            assert!(!dir.path().join("trial.pid").exists());
            let rows = matrix_probe_rows(dir.path());
            assert_eq!(rows.len(), 2);
            assert!(
                rows.iter()
                    .all(|r| r.outcome == Outcome::HarnessError && r.wall_time_ms == 0)
            );
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn retained_child_conflicts_with_cancellation_winning_commit_without_mutation() {
        let _trial_scope = crate::test_support::trial_scope();
        for signal in [libc::SIGTERM, libc::SIGINT] {
            let dir = tempfile::tempdir().unwrap();
            let mut probe = matrix_probe_config(
                dir.path(),
                false,
                false,
                Some("commit"),
                "complete",
                "signup,otp",
                MatrixProbeControls {
                    real_worker: true,
                    ..Default::default()
                },
            );
            let hold = dir.path().join("commit");
            eventually("retained child before commitment", || {
                hold.join("entered").is_file()
            });
            let root = std::fs::read_dir(dir.path().join("evidence"))
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path();
            let plan: artifacts::MatrixPlan =
                serde_json::from_slice(&std::fs::read(root.join("matrix-plan.json")).unwrap())
                    .unwrap();
            let leaf = root.join("trials").join(&plan.cells[0].trial_id);
            let original = artifacts::trial(&leaf).unwrap();
            assert_eq!(original.row.outcome, Outcome::Pass);
            let bytes: Vec<_> = [
                "result.json",
                "state.json",
                "metadata.json",
                "diagnostics.log",
            ]
            .into_iter()
            .map(|name| (name, std::fs::read(leaf.join(name)).unwrap()))
            .collect();
            unsafe {
                libc::kill(probe.pid(), signal);
            }
            eventually("signal wins before row commitment", || {
                hold.join(if signal == libc::SIGTERM {
                    "signal-term"
                } else {
                    "signal-int"
                })
                .exists()
            });
            probe.release();
            assert!(probe.wait().success(), "probe asserts the matrix exit is 2");
            let rows = matrix_probe_rows(dir.path());
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].trial_id, original.row.trial_id);
            assert_eq!(rows[0].outcome, Outcome::HarnessError);
            assert_eq!(rows[0].agent_exit_status, Some(0));
            assert_eq!(rows[1].wall_time_ms, 0);
            assert_eq!(rows[1].outcome, Outcome::HarnessError);
            for (name, before) in bytes {
                assert_eq!(std::fs::read(leaf.join(name)).unwrap(), before);
            }
            assert!(!root.join("matrix.json").exists());
            assert!(artifacts::matrix(&root).is_err());
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn envelope_stop_observes_the_same_pending_cleanup_and_bypass_negative_control() {
        let _trial_scope = crate::test_support::trial_scope();
        for bypass in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let mut probe = matrix_probe_config(
                dir.path(),
                bypass,
                false,
                None,
                "held",
                "signup,otp",
                MatrixProbeControls {
                    envelope: true,
                    ..Default::default()
                },
            );
            let ready = dir.path().join("trial.pid");
            eventually("envelope trial ready", || ready.is_file());
            probe.record_ready_identity(&ready);
            let active = probe.owned.last().unwrap().clone();
            std::fs::write(dir.path().join("expire"), b"expire after readiness").unwrap();
            eventually("envelope requested cancellation", || {
                dir.path().join("envelope-requested").exists()
            });
            eventually("cleanup entered", || {
                dir.path().join("cleanup-entered").exists()
            });
            if bypass {
                assert!(probe.wait().success());
                assert!(
                    matrix_identity_alive(&active),
                    "negative control returns with owned work alive"
                );
            } else {
                eventually("envelope child wait acknowledged Pending", || {
                    dir.path().join("wait-pending").exists()
                });
                assert!(probe.try_wait().is_none());
                assert!(matrix_identity_alive(&active));
                unsafe {
                    libc::kill(probe.pid(), libc::SIGINT);
                }
                eventually("signal after envelope is a repeat", || {
                    std::fs::read_to_string(dir.path().join("signals.log"))
                        .is_ok_and(|s| s.contains("int-repeat"))
                });
                assert!(probe.try_wait().is_none());
            }
            probe.release();
            if !bypass {
                assert!(probe.wait().success());
            }
            eventually("owned envelope child stopped", || {
                !matrix_identity_alive(&active)
            });
            let rows = matrix_probe_rows(dir.path());
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].outcome, Outcome::HarnessError);
            assert_eq!(rows[1].wall_time_ms, 0);
        }
    }

    #[test]
    fn matching_trial_row_requires_one_bounded_valid_matching_row_and_exit_pair() {
        let _trial_scope = crate::test_support::trial_scope();
        let spec = matching_spec();
        let row = matching_row();
        let bytes = serde_json::to_vec(&row).unwrap();
        let valid = CapturedOutput {
            bytes: bytes.clone(),
            overflow: false,
        };
        let parsed = matching_trial_row(valid, exit_status(2), "signup", &spec, false).unwrap();
        assert_eq!(parsed, row);

        let mut extra_line = bytes.clone();
        extra_line.extend_from_slice(b"\n{}\n");
        let mut wrong_task = row.clone();
        wrong_task.task = Some("otp".into());
        let mut wrong_agent = row.clone();
        wrong_agent.agent = Some("other".into());
        let mut bad_schema = serde_json::to_value(&row).unwrap();
        bad_schema["schema_version"] = serde_json::json!(1);
        let bad_schema = serde_json::to_vec(&bad_schema).unwrap();

        for output in [
            CapturedOutput {
                bytes: b"{not json".to_vec(),
                overflow: false,
            },
            CapturedOutput {
                bytes: extra_line,
                overflow: false,
            },
            CapturedOutput {
                bytes: serde_json::to_vec(&wrong_task).unwrap(),
                overflow: false,
            },
            CapturedOutput {
                bytes: serde_json::to_vec(&wrong_agent).unwrap(),
                overflow: false,
            },
            CapturedOutput {
                bytes: bad_schema,
                overflow: false,
            },
            CapturedOutput {
                bytes,
                overflow: true,
            },
        ] {
            assert!(matching_trial_row(output, exit_status(2), "signup", &spec, false).is_err());
        }

        assert!(
            matching_trial_row(
                CapturedOutput {
                    bytes: serde_json::to_vec(&row).unwrap(),
                    overflow: false,
                },
                exit_status(0),
                "signup",
                &spec,
                false,
            )
            .is_err()
        );
        assert!(
            matching_trial_row(
                CapturedOutput {
                    bytes: serde_json::to_vec(&row).unwrap(),
                    overflow: false,
                },
                exit_status(0),
                "signup",
                &spec,
                true,
            )
            .is_ok()
        );
    }

    #[tokio::test]
    async fn worker_categories_are_bounded_and_finite() {
        use std::io::Cursor;
        let prefix = "swarmail-evals: harness error: ";
        for bytes in [
            b"synthetic-private-canary\n".to_vec(),
            format!("{prefix}unknown\n").into_bytes(),
            format!("{prefix}concurrent_trials_refused").into_bytes(),
            [
                vec![b'x'; 256],
                format!("{prefix}concurrent_trials_refused\n").into_bytes(),
            ]
            .concat(),
        ] {
            assert_eq!(
                capture_worker_category(Cursor::new(bytes)).await.unwrap(),
                None
            );
        }
        for category in [
            "concurrent_trials_refused",
            "trial_admission_unavailable",
            "trial_cleanup_unproved",
        ] {
            let input = format!("{prefix}{category}\n");
            assert_eq!(
                capture_worker_category(Cursor::new(input)).await.unwrap(),
                Some(category)
            );
        }
    }

    #[tokio::test]
    async fn the_isolated_controllers_unproved_report_is_the_category_the_matrix_parses() {
        use std::io::Cursor;
        let report = isolation::envelope_report(isolation::Cleanup::Unproved);
        assert_eq!(
            capture_worker_category(Cursor::new(report.as_bytes().to_vec()))
                .await
                .unwrap(),
            Some("trial_cleanup_unproved")
        );
        // The proved pole carries no category at all.
        let proved = isolation::envelope_report(isolation::Cleanup::Proved);
        assert_eq!(
            capture_worker_category(Cursor::new(proved.as_bytes().to_vec()))
                .await
                .unwrap(),
            None
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn unproved_worker_cleanup_stops_matrix_with_full_refusal_suffix() {
        let _trial_scope = crate::test_support::trial_scope();
        let dir = tempfile::tempdir().unwrap();
        let mut probe = matrix_probe_config(
            dir.path(),
            false,
            false,
            None,
            "cleanup-unproved",
            "signup,otp",
            MatrixProbeControls {
                pipe_stderr: true,
                ..MatrixProbeControls::default()
            },
        );
        assert!(probe.wait().success());
        let rows = matrix_probe_rows(dir.path());
        assert_eq!(rows.len(), 2);
        assert!(
            rows.iter()
                .all(|row| row.outcome == Outcome::HarnessError && row.concurrency == 1)
        );
        assert_eq!(rows[1].wall_time_ms, 0);
        let launches = std::fs::read_to_string(dir.path().join("launches.log")).unwrap();
        assert_eq!(launches.lines().count(), 1);
        let mut stderr = String::new();
        std::io::Read::read_to_string(
            &mut probe.child.as_mut().unwrap().stderr.take().unwrap(),
            &mut stderr,
        )
        .unwrap();
        assert!(stderr.contains("trial_cleanup_unproved"));
    }

    #[test]
    fn capture_stdout_drains_beyond_its_retention_limit() {
        let _trial_scope = crate::test_support::trial_scope();
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let (mut writer, reader) = tokio::io::duplex(1024);
            let write_task = tokio::spawn(async move {
                let bytes = vec![b'x'; MATRIX_OUTPUT_LIMIT + 17];
                tokio::io::AsyncWriteExt::write_all(&mut writer, &bytes)
                    .await
                    .unwrap();
            });
            let output = capture_stdout(reader).await.unwrap();
            write_task.await.unwrap();
            assert!(output.overflow);
            assert_eq!(output.bytes.len(), MATRIX_OUTPUT_LIMIT);
        });
    }
}

#[cfg(test)]
mod capture_admission_tests {
    use super::{
        admit_capture, capture_parent_with, create_capture_root, create_capture_root_finished_by,
        create_capture_root_with, write_page_with,
    };
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn value_capture_admits_only_a_swarmail_target_and_a_creatable_root() {
        let dir = tempfile::tempdir().unwrap();
        let sentinels = dir.path().join("s.json");
        std::fs::write(
            &sentinels,
            br#"["a sentinel long enough to register 0123456789"]"#,
        )
        .unwrap();
        let root = dir.path().join("captures");
        // A competitor target's endpoint is the runner's bridge, which the
        // capture does not observe: refused before any root is made.
        assert_eq!(
            admit_capture(&root, &sentinels, Some("mailpit")),
            Err("capture_requires_swarmail_target")
        );
        assert!(!root.exists());
        // A root whose parent is missing, or reached through a symlink, is
        // refused before anything is created.
        let orphan = dir.path().join("absent").join("captures");
        assert_eq!(
            admit_capture(&orphan, &sentinels, None),
            Err("capture_root_unavailable")
        );
        assert!(!orphan.exists());
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(dir.path(), &link).unwrap();
        assert_eq!(
            admit_capture(&link.join("captures"), &sentinels, None),
            Err("capture_root_unavailable")
        );
        // Swarmail, named or by default: admitted without touching the
        // disk, then created fresh and private, and never twice.
        assert!(admit_capture(&root, &sentinels, Some("swarmail")).is_ok());
        assert!(!root.exists(), "admission creates nothing");
        let made = create_capture_root(&root).unwrap();
        let mode = std::fs::metadata(&made).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
        assert_eq!(create_capture_root(&root), Err("capture_root_exists"));
        assert_eq!(
            admit_capture(&root, &sentinels, None),
            Err("capture_root_exists")
        );
    }

    #[test]
    fn a_capture_root_that_cannot_be_finished_is_removed() {
        let dir = tempfile::tempdir().unwrap();
        let real = std::fs::canonicalize(dir.path()).unwrap();
        let root = real.join("captures");
        // Its mode, the safe_root check or the canonical path failing after
        // the directory is made: the directory is removed again.
        let failed = |_: &std::path::Path| Err("capture_root_unavailable");
        assert_eq!(
            create_capture_root_finished_by(&root, follow_links, failed),
            Err("capture_root_unavailable")
        );
        assert!(!root.exists(), "no half-made root is left");
        // And the same path is then created whole.
        assert_eq!(create_capture_root(&root), Ok(root.clone()));
    }

    /// Stands in for macOS's root-owned `/var` -> `/private/var`: a
    /// resolver that follows the test's own (same-uid) link, which the
    /// production rule rightly refuses. What is proven is that the parent
    /// is resolved before `safe_root` judges it.
    fn follow_links(p: &std::path::Path) -> Result<std::path::PathBuf, String> {
        std::fs::canonicalize(p).map_err(|e| e.to_string())
    }

    #[test]
    fn a_resolved_symlinked_ancestor_is_admitted_for_the_capture_root_and_the_page() {
        let dir = tempfile::tempdir().unwrap();
        let real = std::fs::canonicalize(dir.path()).unwrap().join("real");
        std::fs::create_dir(&real).unwrap();
        let var = dir.path().join("var");
        std::os::unix::fs::symlink(&real, &var).unwrap();
        // The capture root under the link: created in the link's target.
        let root = var.join("captures");
        assert_eq!(capture_parent_with(&root, follow_links), Ok(real.clone()));
        let made = create_capture_root_with(&root, follow_links).unwrap();
        assert_eq!(made, real.join("captures"));
        assert!(made.is_dir());
        // The page under the link: published in the link's target, 0600.
        let page = var.join("report.md");
        write_page_with(&page, &serde_json::json!({"groups": []}), follow_links).unwrap();
        let meta = std::fs::metadata(real.join("report.md")).unwrap();
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);
        // Without a resolve the link itself reaches safe_root and is
        // refused: the same paths fail.
        let raw = |p: &std::path::Path| Ok(p.to_path_buf());
        assert_eq!(
            capture_parent_with(&var.join("other"), raw),
            Err("capture_root_unavailable")
        );
        assert!(write_page_with(&var.join("other.md"), &serde_json::json!({}), raw).is_err());
    }
}

#[cfg(test)]
mod privacy_tests {
    async fn bounded_stdout<R: tokio::io::AsyncRead + Unpin>(reader: R) -> Option<Vec<u8>> {
        let captured = super::capture_stdout(reader).await.ok()?;
        (!captured.overflow).then_some(captured.bytes)
    }

    async fn run_child(
        exe: &std::path::Path,
        bin: &std::path::Path,
        id: &str,
        spec: &swarmail_evals::report::AgentSpec,
        argv: &[std::ffi::OsString],
        deadline: Option<u64>,
    ) -> Option<swarmail_evals::runner::TrialResult> {
        let (mut term, mut int) = super::install_matrix_signals().unwrap();
        super::run_child(exe, bin, id, spec, argv, deadline, &mut term, &mut int)
            .await
            .row
    }
    use std::io::Cursor;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use swarmail_evals::report::AgentSpec;
    use swarmail_evals::runner::{AgentExit, TrialResult};
    use swarmail_evals::state::FailureClass;
    use swarmail_evals::tasks::Outcome;

    fn worker_program(directory: &Path, name: &str, output: &str) -> std::path::PathBuf {
        let program = directory.join(name);
        let quoted = output.replace('\'', "'\\''");
        std::fs::write(
            &program,
            format!("#!/bin/sh\nprintf '%s' '{quoted}'\nexit 1\n"),
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        program
    }

    #[tokio::test]
    async fn the_matrix_never_renders_the_isolated_flags() {
        // The boundary is a hidden single-trial flag (proposed 0115). The
        // matrix stays sequential and unisolated: no trial argv it renders
        // carries `--isolated` or `--isolated-expose`.
        let _trial_scope = crate::test_support::trial_scope();
        let owner = tempfile::tempdir().unwrap();
        let record = owner.path().join("argv");
        let program = owner.path().join("recording-worker");
        std::fs::write(
            &program,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\nexit 1\n",
                record.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        let spec = AgentSpec {
            label: "oracle".into(),
            argv: Vec::new(),
            ..Default::default()
        };
        run_child(
            &program,
            Path::new("/bin/true"),
            "signup",
            &spec,
            &[],
            Some(5),
        )
        .await;
        let rendered = std::fs::read_to_string(&record).unwrap();
        let args: Vec<_> = rendered.lines().collect();
        assert_eq!(args.first(), Some(&"trial"), "{args:?}");
        assert!(args.contains(&"--deadline-ms"), "{args:?}");
        assert!(
            !args.iter().any(|a| a.starts_with("--isolated")),
            "{args:?}"
        );
    }

    #[tokio::test]
    async fn matrix_worker_requires_one_matching_schema_row_and_exit() {
        let _trial_scope = crate::test_support::trial_scope();
        let owner = tempfile::tempdir().unwrap();
        let expected = TrialResult {
            schema_version: 2,
            concurrency: 1,
            trial_id: "0".repeat(32),
            task: Some("signup".into()),
            agent: Some("oracle".into()),
            outcome: Outcome::Fail,
            failure_class: Some(FailureClass::GaveUp),
            wall_time_ms: 3,
            agent_exit_status: Some(3),
            agent_exits: vec![AgentExit {
                identity: "synthetic-identity".into(),
                code: Some(3),
                signal: None,
            }],
            confinement: "unconfined".into(),
            provenance: swarmail_evals::runner::make_provenance(
                &swarmail_evals::runner::TrialRequest {
                    task: Some("signup".into()),
                    agent: Some("oracle".into()),
                    ..Default::default()
                },
                None,
                None,
            ),
        };
        let spec = AgentSpec {
            label: "oracle".into(),
            argv: Vec::new(),
            ..Default::default()
        };
        let valid = worker_program(
            owner.path(),
            "valid-worker-row",
            &serde_json::to_string(&expected).unwrap(),
        );
        assert_eq!(
            run_child(&valid, Path::new("/bin/true"), "signup", &spec, &[], None,).await,
            Some(expected.clone())
        );

        let valid_json = serde_json::to_value(&expected).unwrap();
        let mut invalid = Vec::new();
        let mut missing = valid_json.clone();
        missing.as_object_mut().unwrap().remove("concurrency");
        invalid.push(missing);
        for value in [
            serde_json::json!(0),
            serde_json::json!(2),
            serde_json::json!("1"),
            serde_json::Value::Null,
        ] {
            let mut bad = valid_json.clone();
            bad["concurrency"] = value;
            invalid.push(bad);
        }
        let mut old = valid_json;
        old["schema_version"] = serde_json::json!(1);
        invalid.push(old);
        for bad in invalid {
            let program = worker_program(owner.path(), "invalid-concurrency", &bad.to_string());
            assert!(
                run_child(&program, Path::new("/bin/true"), "signup", &spec, &[], None)
                    .await
                    .is_none()
            );
        }

        let extra = worker_program(
            owner.path(),
            "extra-worker-output",
            &format!(
                "{}\nsynthetic-worker-canary",
                serde_json::to_string(&expected).unwrap()
            ),
        );
        assert!(
            run_child(&extra, Path::new("/bin/true"), "signup", &spec, &[], None,)
                .await
                .is_none()
        );

        let wrong_task = worker_program(
            owner.path(),
            "wrong-worker-task",
            &serde_json::to_string(&TrialResult {
                task: Some("otp".into()),
                ..expected.clone()
            })
            .unwrap(),
        );
        assert!(
            run_child(
                &wrong_task,
                Path::new("/bin/true"),
                "signup",
                &spec,
                &[],
                None,
            )
            .await
            .is_none()
        );

        let wrong_agent = worker_program(
            owner.path(),
            "wrong-worker-agent",
            &serde_json::to_string(&TrialResult {
                agent: Some("different-agent".into()),
                ..expected.clone()
            })
            .unwrap(),
        );
        assert!(
            run_child(
                &wrong_agent,
                Path::new("/bin/true"),
                "signup",
                &spec,
                &[],
                None,
            )
            .await
            .is_none()
        );

        let exit_mismatch = worker_program(
            owner.path(),
            "worker-exit-mismatch",
            &serde_json::to_string(&TrialResult {
                outcome: Outcome::Pass,
                failure_class: None,
                agent_exit_status: None,
                agent_exits: Vec::new(),
                ..expected.clone()
            })
            .unwrap(),
        );
        assert!(
            run_child(
                &exit_mismatch,
                Path::new("/bin/true"),
                "signup",
                &spec,
                &[],
                None,
            )
            .await
            .is_none()
        );

        let carriage_return = worker_program(
            owner.path(),
            "worker-carriage-return",
            &format!("{}\r", serde_json::to_string(&expected).unwrap()),
        );
        assert!(
            run_child(
                &carriage_return,
                Path::new("/bin/true"),
                "signup",
                &spec,
                &[],
                None,
            )
            .await
            .is_none()
        );

        let malformed = worker_program(owner.path(), "malformed-worker-row", "{not-json");
        assert!(
            run_child(
                &malformed,
                Path::new("/bin/true"),
                "signup",
                &spec,
                &[],
                None,
            )
            .await
            .is_none()
        );
    }

    #[tokio::test]
    async fn matrix_row_reader_caps_storage_and_drains_overflow() {
        let _trial_scope = crate::test_support::trial_scope();
        let accepted = vec![b'x'; super::MATRIX_OUTPUT_LIMIT];
        assert_eq!(
            bounded_stdout(Cursor::new(accepted.clone())).await,
            Some(accepted)
        );
        let oversized = vec![b'y'; super::MATRIX_OUTPUT_LIMIT + 1];
        assert_eq!(bounded_stdout(Cursor::new(oversized)).await, None);
    }
}

#[cfg(test)]
#[path = "../tests/common/coordination.rs"]
mod test_support;

#[cfg(test)]
mod baseline_tests {
    use super::*;
    struct Probe(std::process::Child);
    impl Drop for Probe {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    #[tokio::test]
    async fn transition_retains_signals_between_matrices_and_never_admits_paid_work() {
        if std::env::var_os("EVAL_TEST_BASELINE_TRANSITION_CHILD").is_some() {
            let mut resources = MatrixResources {
                signals: Some(install_matrix_signals().unwrap()),
                ..Default::default()
            };
            assert!(baseline_transition(&mut resources).await.is_err());
            assert!(resources.interrupted);
            assert!(baseline_transition(&mut resources).await.is_err());
            return;
        }
        // The parent holds the scope; the re-executed child above must not
        // take it again, or it would wait on its own parent.
        let _trial_scope = crate::test_support::trial_scope();
        for signal in [libc::SIGTERM, libc::SIGINT] {
            let dir = tempfile::tempdir().unwrap();
            let hold = dir.path().join("gap");
            let mut child = Probe(std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "baseline_tests::transition_retains_signals_between_matrices_and_never_admits_paid_work", "--nocapture"])
                .env("EVAL_TEST_BASELINE_TRANSITION_CHILD", "1").env("EVAL_TEST_BASELINE_GAP_HOLD", &hold)
                .stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap());
            let deadline = Instant::now() + Duration::from_secs(10);
            while !hold.join("entered").exists() {
                assert!(Instant::now() < deadline, "child did not acknowledge gap");
                assert!(child.0.try_wait().unwrap().is_none());
                std::thread::yield_now();
            }
            // The child has acknowledged installed signal ownership and the
            // actual between-matrices boundary. No timing guess is involved.
            assert_eq!(unsafe { libc::kill(child.0.id() as i32, signal) }, 0);
            // Release only once the child has observed the signal: delivery
            // is asynchronous, and a release seen first under load would let
            // the boundary's non-blocking check miss it.
            let seen = hold.join(if signal == libc::SIGTERM {
                "signal-term"
            } else {
                "signal-int"
            });
            while !seen.is_file() {
                assert!(
                    Instant::now() < deadline,
                    "child did not observe the signal"
                );
                assert!(child.0.try_wait().unwrap().is_none());
                std::thread::yield_now();
            }
            std::fs::write(hold.join("release"), b"release").unwrap();
            assert!(child.0.wait().unwrap().success());
            assert!(!dir.path().join("paid.jsonl").exists());
        }
    }

    fn private_dir(dir: &tempfile::TempDir) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::canonicalize(dir.path()).unwrap()
    }

    #[test]
    fn retention_and_baseline_roots_resolve_once_and_refuse_a_swappable_ancestor() {
        use std::os::unix::fs::{MetadataExt, symlink};
        let owner = tempfile::tempdir().unwrap();
        let base = private_dir(&owner);
        let real = base.join("real");
        std::fs::create_dir(&real).unwrap();
        symlink(&real, base.join("link")).unwrap();

        // Site 2: the matrix evidence root.
        let ids = vec!["signup".to_string()];
        let master = provenance::FixtureInputs::default();
        let matrix_id = runner::new_trial_id();
        let specs = vec![report::AgentSpec {
            label: "oracle".into(),
            argv: Vec::new(),
            ..Default::default()
        }];
        let plan = artifacts::MatrixPlan {
            schema_version: 1,
            matrix_id: matrix_id.clone(),
            master: master.clone(),
            tasks: ids.clone(),
            agents: vec!["oracle".into()],
            repetitions: 1,
            cells: vec![assigned_cell(
                &ids, &specs, 1, 0, &master, &matrix_id, None, None,
            )],
            nominal: None,
            evidence_generation: None,
        };
        assert!(MatrixEvidence::start(&base.join("link").join("evidence"), &plan).is_err());
        assert!(!real.join("evidence").exists(), "nothing under the target");
        let started = MatrixEvidence::start(&base.join("evidence"), &plan).unwrap();
        assert_eq!(started.root, base.join("evidence").join(&matrix_id));

        // Site 5: the baseline output's parent.
        assert!(baseline_leaf(&base.join("link").join("out")).is_err());
        assert!(!real.join("out").exists(), "nothing under the target");
        let leaf = baseline_leaf(&base.join("out")).unwrap();
        assert_eq!(leaf, base.join("out"));
        assert_eq!(std::fs::metadata(&leaf).unwrap().mode() & 0o777, 0o700);
        assert!(baseline_leaf(&leaf).is_err(), "an existing output refuses");
    }
}

#[cfg(test)]
mod brokkr_mode_tests {
    use super::*;
    use std::os::unix::ffi::OsStringExt;
    use std::os::unix::fs::PermissionsExt;

    fn spec(label: &str, argv: &[&str]) -> report::AgentSpec {
        report::AgentSpec {
            label: label.into(),
            argv: argv.iter().map(|s| s.to_string()).collect(),
            model: None,
            config_id: None,
            public_argv: false,
            wrapper_profile: None,
        }
    }

    #[test]
    fn trial_args_are_the_one_list_both_workers_use() {
        let bin = std::path::Path::new("/swarmail");
        let plain = trial_args("signup", &spec("oracle", &[]), &[], None, None, None, bin).unwrap();
        assert_eq!(
            plain,
            ["--task", "signup", "--agent", "oracle"].map(OsString::from)
        );
        let mut external = spec("claude", &["/bin/agent"]);
        external.model = Some("claude-sonnet-5-5".into());
        external.config_id = Some("cfg".into());
        external.public_argv = true;
        external.wrapper_profile = Some(provenance::WrapperProfile::Claude2_1_310ViaBrokkr);
        let argv = [OsString::from("/bin/agent"), OsString::from("--flag")];
        let args = trial_args("otp", &external, &argv, Some(5000), None, None, bin).unwrap();
        assert_eq!(
            args,
            [
                "--task",
                "otp",
                "--agent",
                "claude",
                "--deadline-ms",
                "5000",
                "--agent-model",
                "claude-sonnet-5-5",
                "--agent-config-id",
                "cfg",
                "--public-argv",
                "--wrapper-profile",
                "claude_2_1_310_via_brokkr",
                "--",
                "/bin/agent",
                "--flag",
            ]
            .map(OsString::from)
        );
    }

    #[test]
    fn a_slot_holds_a_private_request_equal_to_the_worker_arguments() {
        let root = runner::private_tempdir("brokkr-slot-test-").unwrap();
        let matrix = root.path().join("m");
        let trials = matrix.join("trials");
        std::fs::create_dir_all(&trials).unwrap();
        std::fs::set_permissions(&matrix, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::set_permissions(&trials, std::fs::Permissions::from_mode(0o700)).unwrap();
        let args: Vec<OsString> = ["--task", "signup", "--agent", "null"]
            .map(OsString::from)
            .into();
        let id_a = "a".repeat(32);
        let id_b = "b".repeat(32);
        let a = prepare_brokkr_slot(
            "/brokkr".as_ref(),
            "/evals".as_ref(),
            "/swarmail".as_ref(),
            &id_a,
            &args,
            &trials,
        )
        .unwrap();
        // A second slot reuses the slots directory.
        let b = prepare_brokkr_slot(
            "/brokkr".as_ref(),
            "/evals".as_ref(),
            "/swarmail".as_ref(),
            &id_b,
            &args,
            &trials,
        )
        .unwrap();
        assert_eq!(a.bin, std::path::Path::new("/brokkr"));
        assert_eq!(a.request, a.dir.join("request.json"));
        assert_ne!(a.dir, b.dir);
        assert_eq!(
            std::fs::metadata(&a.dir).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(
            std::fs::metadata(&a.request).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let request: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&a.request).unwrap()).unwrap();
        assert_eq!(
            request,
            serde_json::json!({
                "schema_version": 1, "trial_id": id_a, "slot": a.dir, "trials_root": trials,
                "evals_bin": "/evals", "swarmail_bin": "/swarmail",
                "args": ["--task", "signup", "--agent", "null"],
            })
        );
        // The same trial id never gets a second slot; non-UTF-8 and rootless
        // paths are fixed categories, not panics.
        assert!(
            prepare_brokkr_slot(
                "/b".as_ref(),
                "/e".as_ref(),
                "/s".as_ref(),
                &id_a,
                &args,
                &trials
            )
            .is_err()
        );
        let odd = vec![OsString::from_vec(vec![0xff, 0xfe])];
        assert_eq!(
            prepare_brokkr_slot(
                "/b".as_ref(),
                "/e".as_ref(),
                "/s".as_ref(),
                &"c".repeat(32),
                &odd,
                &trials
            )
            .err()
            .as_deref(),
            Some("request_unwritable")
        );
        assert_eq!(
            prepare_brokkr_slot(
                "/b".as_ref(),
                "/e".as_ref(),
                "/s".as_ref(),
                &id_a,
                &args,
                "/".as_ref()
            )
            .err()
            .as_deref(),
            Some("slot_unavailable")
        );
    }

    #[test]
    fn a_slot_is_read_through_the_bounded_reader_and_missing_pieces_are_typed() {
        let root = runner::private_tempdir("brokkr-slot-read-").unwrap();
        let slot = root.path().join("slot");
        std::fs::create_dir(&slot).unwrap();
        std::fs::set_permissions(&slot, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(read_slot(&slot).err(), Some("trial_row_missing"));
        std::fs::write(slot.join("row.json"), "{}\n").unwrap();
        assert_eq!(
            read_slot(&slot).err(),
            Some("trial_row_missing"),
            "no exit file"
        );
        for bad in ["3", "-1", "x", "", "1 2"] {
            std::fs::write(slot.join("exit"), bad).unwrap();
            assert_eq!(
                read_slot(&slot).err(),
                Some("trial_row_missing"),
                "exit {bad:?}"
            );
        }
        std::fs::write(slot.join("exit"), "1\n").unwrap();
        let read = read_slot(&slot).unwrap();
        assert_eq!(
            (read.exit, read.score, read.stderr.len()),
            (1, GateVerdict::Missing, 0),
            "a gate that never ruled"
        );
        std::fs::write(slot.join("score.json"), r#"{"business":"fail"}"#).unwrap();
        std::fs::write(slot.join("trial.stderr"), "note\n").unwrap();
        let read = read_slot(&slot).unwrap();
        assert_eq!(read.score, GateVerdict::Ruled(Business::Fail));
        assert_eq!(read.stderr, b"note\n");
        // Present-and-disagreeing is not missing, and a verdict that is
        // malformed, typeless or more than one line never ruled at all.
        std::fs::write(slot.join("score.json"), "{\"business\":\"pass\"}\n").unwrap();
        assert_eq!(
            read_slot(&slot).unwrap().score,
            GateVerdict::Ruled(Business::Pass)
        );
        for bad in [
            "not json",
            "{\"business\":1}",
            "{\"business\":\"harness_error\"}",
            "{\"business\":\"PASS\"}",
            "{}",
            // The revision-2 key is not a verdict.
            "{\"outcome\":\"pass\"}",
            "{\"schema_version\":1,\"trial_id\":\"x\",\"outcome\":\"pass\",\"exit\":0}",
            "{\"business\":\"pass\"}\n{\"business\":\"pass\"}\n",
            "{\"business\":\"pass\"}\n\n",
            "",
        ] {
            std::fs::write(slot.join("score.json"), bad).unwrap();
            assert_eq!(
                read_slot(&slot).unwrap().score,
                GateVerdict::Missing,
                "{bad:?}"
            );
        }
        std::fs::write(slot.join("row.json"), vec![b'x'; SLOT_ROW_LIMIT + 1]).unwrap();
        assert_eq!(
            read_slot(&slot).err(),
            Some("trial_row_missing"),
            "oversize row"
        );
        // A symlink in a slot is refused, never followed.
        std::fs::remove_file(slot.join("row.json")).unwrap();
        std::os::unix::fs::symlink("/etc/hostname", slot.join("row.json")).unwrap();
        assert_eq!(read_slot(&slot).err(), Some("trial_row_missing"));
    }

    #[test]
    fn the_gate_agrees_with_the_row_by_the_agreement_table() {
        use swarmail_evals::state::FailureClass;
        let row = |outcome, class| {
            let mut row = runner::refused_row(
                &TrialRequest {
                    task: Some("signup".into()),
                    agent: Some("oracle".into()),
                    ..Default::default()
                },
                &"0".repeat(32),
            );
            row.outcome = outcome;
            row.failure_class = class;
            row
        };
        let pass = row(Outcome::Pass, None);
        let business_fail = row(Outcome::Fail, Some(FailureClass::WrongMessage));
        let budget = row(Outcome::Fail, Some(FailureClass::Budget));
        let harness_error = row(Outcome::HarnessError, Some(FailureClass::HarnessError));
        let mismatch = Some("score_mismatch");
        let [p, f, u] =
            [Business::Pass, Business::Fail, Business::Unscorable].map(GateVerdict::Ruled);
        // (row, replay) -> refusal, one line per cell of the table.
        for (name, row, verdicts) in [
            ("pass", &pass, [None, mismatch, mismatch]),
            ("business fail", &business_fail, [mismatch, None, mismatch]),
            ("budget", &budget, [None, None, mismatch]),
            ("harness_error", &harness_error, [None, None, None]),
        ] {
            for (verdict, expected) in [&p, &f, &u].into_iter().zip(verdicts) {
                assert_eq!(gate_refusal(verdict, row), expected, "{name} x {verdict:?}");
            }
            // A gate that never ruled is `score_missing` for every row.
            assert_eq!(
                gate_refusal(&GateVerdict::Missing, row),
                Some("score_missing"),
                "{name}"
            );
        }
    }

    #[test]
    fn brokkr_mode_admission_names_each_refusal() {
        let me = std::env::current_exe().unwrap();
        let ids = vec!["signup".to_string()];
        // The crate directory holds no `.brokkr`; the repository root does.
        let crate_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = crate_dir.parent().unwrap();
        let artifacts = root.join(".brokkr/state/eval");
        let check = |bin: &std::path::Path, realm: &std::path::Path, deadline: Option<u64>| {
            brokkr_mode_admissible(bin, realm, Some(&artifacts), deadline, &ids)
        };
        assert_eq!(
            brokkr_mode_admissible(&me, root, None, None, &ids),
            Err("brokkr_requires_artifacts")
        );
        assert_eq!(check(&me, crate_dir, None), Err("brokkr_realm_invalid"));
        assert_eq!(brokkr_paid_admissible(root), Ok(()));
        assert_eq!(
            brokkr_paid_admissible(crate_dir),
            Err("brokkr_realm_invalid")
        );
        assert_eq!(check(&me, root, None), Ok(()));
        assert_eq!(
            check("brokkr".as_ref(), root, None),
            Err("brokkr_realm_invalid"),
            "relative"
        );
        assert_eq!(
            check("/nonexistent/brokkr".as_ref(), root, None),
            Err("brokkr_realm_invalid")
        );
        assert_eq!(check(&me, root, Some(BROKKR_SEAT_DEADLINE_MS)), Ok(()));
        assert_eq!(
            check(&me, root, Some(BROKKR_SEAT_DEADLINE_MS + 1)),
            Err("deadline_exceeds_seat")
        );
        // A root outside the realm's tree is unreachable for the seat's hands.
        for outside in [
            std::path::PathBuf::from("/tmp/eval-artifacts"),
            root.parent().unwrap().join("sibling-of-the-realm"),
            root.join("../escape"),
        ] {
            assert_eq!(
                brokkr_mode_admissible(&me, root, Some(&outside), None, &ids),
                Err("brokkr_artifacts_unreachable"),
                "{}",
                outside.display()
            );
        }
        // A relative root is read against the realm and may not exist yet.
        assert_eq!(
            brokkr_mode_admissible(&me, root, Some(".brokkr/state/eval".as_ref()), None, &ids),
            Ok(())
        );
    }

    #[test]
    fn a_root_that_resolves_through_a_link_out_of_the_realm_is_unreachable() {
        let base = runner::private_tempdir("brokkr-root-link-").unwrap();
        let realm = base.path().join("realm");
        let outside = base.path().join("outside");
        std::fs::create_dir_all(&realm).unwrap();
        std::fs::create_dir(&outside).unwrap();
        std::fs::set_permissions(&realm, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::create_dir(realm.join("inside")).unwrap();
        assert!(root_inside_realm(&realm, &realm.join("inside/new/root")));
        assert!(root_inside_realm(&realm, "inside".as_ref()));
        assert!(!root_inside_realm(&realm, &outside));
        // The root's own leaf may not be a link, whichever way it points.
        std::os::unix::fs::symlink(&outside, realm.join("link")).unwrap();
        assert!(!root_inside_realm(&realm, &realm.join("link")));
        assert!(!root_inside_realm(&realm, &realm.join("link/child")));
        assert!(!root_inside_realm(
            &base.path().join("absent-realm"),
            "x".as_ref()
        ));
    }

    #[test]
    fn the_envelopes_nest_the_score_seat_only_in_brokkr_mode() {
        assert_eq!(direct_envelope_ms(60_000), 360_000);
        assert_eq!(brokkr_envelope_ms(60_000), 960_000);
        assert_eq!(
            brokkr_envelope_ms(BROKKR_SEAT_DEADLINE_MS),
            1_200_000 + 300_000 + 600_000
        );
        assert_eq!(direct_envelope_ms(u64::MAX), u64::MAX);
        assert_eq!(brokkr_envelope_ms(u64::MAX), u64::MAX);
    }
}

#[cfg(test)]
mod isolation_entry_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use swarmail_evals::runner::TrialResult;

    fn parse(args: &[&str]) -> Cmd {
        let mut all = vec!["swarmail-evals", "trial"];
        all.extend_from_slice(args);
        Cli::try_parse_from(all).expect("arguments parse").command
    }

    struct Ran {
        result: Result<Prepared, u8>,
        stdout: String,
        stderr: String,
    }

    fn run(args: &[&str], bin: Result<Option<PathBuf>, String>) -> Ran {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let result = prepare_trial(&parse(args), bin, &mut out, &mut err);
        Ran {
            result,
            stdout: String::from_utf8(out).unwrap(),
            stderr: String::from_utf8(err).unwrap(),
        }
    }

    fn row(stdout: &str) -> TrialResult {
        let lines: Vec<_> = stdout.lines().collect();
        assert_eq!(lines.len(), 1, "exactly one row: {stdout:?}");
        let row: TrialResult = serde_json::from_str(lines[0]).unwrap();
        row.validate().unwrap();
        row
    }

    fn a_binary() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = std::fs::canonicalize(dir.path()).unwrap().join("swarmail");
        std::fs::write(&path, b"not run").unwrap();
        (dir, path)
    }

    #[test]
    fn each_precondition_refuses_by_name_before_any_boundary_work() {
        let (dir, bin) = a_binary();
        let some = || Ok(Some(bin.clone()));
        let artifacts = dir.path().join("artifacts");
        type Case<'a> = (Vec<&'a str>, Result<Option<PathBuf>, String>, &'a str);
        let cases: Vec<Case> = vec![
            (
                vec!["--isolated"],
                Ok(None),
                "isolation_requires_swarmail_bin",
            ),
            (
                vec!["--isolated"],
                Err("program_missing".into()),
                "isolation_source_invalid",
            ),
            (
                vec!["--isolated", "--artifacts-dir", artifacts.to_str().unwrap()],
                some(),
                "isolation_artifacts_unsupported",
            ),
            (
                vec![
                    "--isolated",
                    "--agent",
                    "claude",
                    "--wrapper-profile",
                    "claude_2_1_310",
                ],
                some(),
                "isolation_wrapper_unsupported",
            ),
            (
                vec!["--isolated", "--isolated-expose", "relative/file"],
                some(),
                "isolation_expose_invalid",
            ),
            (
                vec!["--isolated", "--isolated-expose", "/definitely/not/here"],
                some(),
                "isolation_expose_invalid",
            ),
            (
                vec!["--isolated", "--", "/definitely/not/an/agent"],
                some(),
                "isolation_source_invalid",
            ),
            // An external program nobody exposed is refused by name.
            (
                vec!["--isolated", "--task", "signup", "--", "/bin/sh"],
                some(),
                "isolation_external_agent_unsupported",
            ),
            (
                vec!["--isolated", "--agent", "probe", "--", "/usr/bin/env"],
                some(),
                "isolation_external_agent_unsupported",
            ),
            // The order is the documented one, each fault shadowing the next:
            // artifacts before an unresolvable program,
            (
                vec![
                    "--isolated",
                    "--artifacts-dir",
                    artifacts.to_str().unwrap(),
                    "--",
                    "/definitely/not/an/agent",
                ],
                some(),
                "isolation_artifacts_unsupported",
            ),
            // a bad exposure before an unexposed program,
            (
                vec![
                    "--isolated",
                    "--isolated-expose",
                    "/definitely/not/here",
                    "--",
                    "/bin/sh",
                ],
                some(),
                "isolation_expose_invalid",
            ),
            // an unexposed program before an unusable Swarmail selector,
            (
                vec!["--isolated", "--", "/bin/sh"],
                Err("program_missing".into()),
                "isolation_external_agent_unsupported",
            ),
            // and a missing selector before everything but concurrency.
            (
                vec![
                    "--isolated",
                    "--artifacts-dir",
                    artifacts.to_str().unwrap(),
                    "--",
                    "/bin/sh",
                ],
                Ok(None),
                "isolation_requires_swarmail_bin",
            ),
            // The public refusal keeps its meaning and comes first, even
            // where a later precondition also fails.
            (
                vec!["--isolated", "--concurrency", "2"],
                Ok(None),
                "concurrency_unsupported",
            ),
        ];
        for (args, bin, reason) in cases {
            let ran = run(&args, bin);
            assert_eq!(ran.result.as_ref().err(), Some(&2), "{args:?}");
            assert!(
                ran.stderr.contains(&format!("harness error: {reason}\n")),
                "{args:?}: {}",
                ran.stderr
            );
            assert_eq!(row(&ran.stdout).outcome, Outcome::HarnessError, "{args:?}");
        }
        assert!(!artifacts.exists());
    }

    #[test]
    fn a_trial_without_the_flag_runs_in_process_and_never_touches_the_boundary() {
        let ran = run(&["--task", "signup", "--agent", "null"], Ok(None));
        assert!(matches!(ran.result, Ok(Prepared::Run(_))));
        assert!(ran.stdout.is_empty() && ran.stderr.is_empty());
        // The expose flag means nothing without the boundary.
        assert!(
            Cli::try_parse_from(["swarmail-evals", "trial", "--isolated-expose", "/x"]).is_err()
        );
    }

    #[test]
    fn a_valid_isolated_request_is_handed_to_the_controller_with_its_inner_argv() {
        let (_dir, bin) = a_binary();
        let ran = run(
            &["--task", "signup", "--agent", "oracle", "--isolated"],
            Ok(Some(bin.clone())),
        );
        assert!(ran.stdout.is_empty() && ran.stderr.is_empty());
        let Ok(Prepared::Isolate {
            req,
            request,
            inner,
        }) = ran.result
        else {
            panic!("expected an isolated launch");
        };
        assert_eq!(req.concurrency, Some(1));
        assert_eq!(request.swarmail_bin, bin);
        assert_eq!(request.runner, std::env::current_exe().unwrap());
        assert_eq!(inner[0], request.runner.clone().into_os_string());
        assert_eq!(inner[1], "trial");
        assert!(
            !inner
                .iter()
                .any(|a| a.to_string_lossy().contains("isolated"))
        );
    }

    fn executable(path: &std::path::Path) {
        std::fs::write(path, b"#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn an_exposed_external_program_passes_the_precondition_and_reaches_the_controller() {
        // `a_binary` names a canonical directory (macOS temporary
        // directories sit behind a symlink, which an exposure refuses).
        let (_dir, bin) = a_binary();
        let home = bin.parent().unwrap().to_path_buf();
        let program = home.join("agent");
        executable(&program);
        let program_arg = program.to_str().unwrap();
        let ran = run(
            &[
                "--task",
                "signup",
                "--agent",
                "probe",
                "--isolated",
                "--isolated-expose",
                program_arg,
                "--",
                program_arg,
                "--flag",
            ],
            Ok(Some(bin.clone())),
        );
        assert!(ran.stdout.is_empty() && ran.stderr.is_empty());
        let Ok(Prepared::Isolate { request, inner, .. }) = ran.result else {
            panic!("an exposed program reaches the controller");
        };
        assert_eq!(request.agent.as_deref(), Some(program.as_path()));
        assert!(request.expose.contains(&program));
        assert!(inner.iter().any(|a| a == "--flag"));

        // The same file reached through a symlinked directory: the inner
        // argv names the canonical path the bind uses, not the alias.
        let alias = home.join("alias");
        std::os::unix::fs::symlink(&home, &alias).unwrap();
        let through_alias = alias.join("agent");
        let ran = run(
            &[
                "--task",
                "signup",
                "--agent",
                "probe",
                "--isolated",
                "--isolated-expose",
                program_arg,
                "--",
                through_alias.to_str().unwrap(),
            ],
            Ok(Some(bin.clone())),
        );
        let Ok(Prepared::Isolate { request, inner, .. }) = ran.result else {
            panic!("{}", ran.stderr);
        };
        assert_eq!(request.agent.as_deref(), Some(program.as_path()));
        let after: Vec<_> = inner.iter().skip_while(|a| *a != "--").skip(1).collect();
        assert_eq!(after, [program.as_os_str()]);
    }

    fn all_fields() -> Vec<&'static str> {
        vec![
            "--task",
            "signup",
            "--agent",
            "probe",
            "--deadline-ms",
            "1234",
            "--concurrency",
            "1",
            "--artifacts-dir",
            "/a/b",
            "--seed",
            "seed-1",
            "--fixture-time",
            "2026-01-02T03:04:05Z",
            "--agent-model",
            "model-x",
            "--agent-config-id",
            "config-y",
            "--public-argv",
            "--wrapper-profile",
            "claude_2_1_310",
            "--worker-context",
            "context-z",
            "--isolated",
            "--isolated-expose",
            "/x/one",
            "--isolated-expose",
            "/x/two",
            "--",
            "agent",
            "--isolated",
            "--ro-bind",
            "/",
            "/",
            "--",
            "-x",
        ]
    }

    fn request_for(agent: Option<&str>) -> isolation::Request {
        isolation::Request {
            swarmail_bin: PathBuf::from("/b/swarmail"),
            runner: PathBuf::from("/b/swarmail-evals"),
            agent: agent.map(PathBuf::from),
            expose: Vec::new(),
        }
    }

    #[test]
    fn the_inner_request_round_trips_through_clap_without_the_boundary_flags() {
        let original = parse(&all_fields());
        let inner = inner_args(&original, &request_for(Some("/real/agent")));
        assert_eq!(inner[0], "/b/swarmail-evals");
        let mut again = vec![OsString::from("swarmail-evals")];
        again.extend(inner[1..].iter().cloned());
        let rendered = Cli::try_parse_from(again)
            .expect("the inner argv parses")
            .command;

        // The same request minus `isolated`/`isolated_expose`, with the bare
        // agent program replaced by the absolute one the controller found.
        let mut want = parse(&all_fields());
        let Cmd::Trial {
            isolated,
            isolated_expose,
            argv,
            ..
        } = &mut want
        else {
            unreachable!()
        };
        *isolated = false;
        isolated_expose.clear();
        argv[0] = OsString::from("/real/agent");
        assert_eq!(format!("{rendered:?}"), format!("{want:?}"));

        // The agent's own `--isolated`, `--ro-bind` and `--` survive literally.
        let Cmd::Trial { argv, .. } = &rendered else {
            unreachable!()
        };
        assert_eq!(
            argv.iter().map(|a| a.to_str().unwrap()).collect::<Vec<_>>(),
            [
                "/real/agent",
                "--isolated",
                "--ro-bind",
                "/",
                "/",
                "--",
                "-x"
            ]
        );
    }

    #[test]
    fn the_resolved_agent_replaces_the_program_whatever_the_caller_named() {
        let render = |args: &[&str], agent: Option<&str>| {
            let mut all = vec!["--isolated", "--"];
            all.extend_from_slice(args);
            let inner = inner_args(&parse(&all), &request_for(agent));
            inner
                .iter()
                .skip_while(|a| *a != "--")
                .skip(1)
                .map(|a| a.to_str().unwrap().to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            render(&["agent", "--flag"], Some("/real/agent")),
            ["/real/agent", "--flag"]
        );
        // An absolute name reached through a symlinked directory is
        // rendered as the canonical path the controller binds (R9).
        assert_eq!(
            render(&["/alias/agent"], Some("/real/agent")),
            ["/real/agent"]
        );
        assert_eq!(render(&["/given/agent"], None), ["/given/agent"]);
        assert_eq!(render(&["agent"], None), ["agent"]);
        // No agent argv, no separator.
        let inner = inner_args(
            &parse(&["--isolated", "--agent", "oracle"]),
            &request_for(None),
        );
        assert!(!inner.iter().any(|a| a == "--"));
        // A value that starts with a dash stays a value.
        let inner = inner_args(&parse(&["--isolated", "--task=-odd"]), &request_for(None));
        assert!(inner.iter().any(|a| a == "--task=-odd"));
    }

    // ---- the controller's refusals, through the parameter seam (AC-S2) --------

    #[cfg(target_os = "linux")]
    fn script(dir: &std::path::Path, version: &str, probe: &str, real: &str) -> PathBuf {
        let path = dir.join("bwrap");
        std::fs::write(
            &path,
            format!(
                "#!/bin/sh\ncase \"$1\" in --version) echo '{version}'; exit 0;; esac\nfor a in \"$@\"; do last=\"$a\"; done\nif [ \"$last\" = /usr/bin/true ]; then\n{probe}\nfi\n{real}\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        for _ in 0..500 {
            match std::process::Command::new(&path).arg("--version").output() {
                Err(e) if e.raw_os_error() == Some(libc::ETXTBSY) => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                _ => break,
            }
        }
        path
    }

    /// Millisecond bounds for the stand-ins: long enough for a shell script to
    /// finish, short enough that an expiry is a test, not a wait.
    fn test_bounds() -> isolation::Bounds {
        isolation::Bounds {
            envelope: Duration::from_secs(60),
            drain: Duration::from_secs(5),
        }
    }

    /// Drive a whole isolated request against a stand-in bwrap, through the
    /// production entry.
    fn through_the_controller(bwrap: &std::path::Path, sentinel: &std::path::Path) -> Ran {
        let (_dir, bin) = a_binary();
        let program = sentinel.parent().unwrap().join("agent");
        std::fs::write(
            &program,
            format!("#!/bin/sh\ntouch '{}'\n", sentinel.display()),
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let args = [
            "--task",
            "signup",
            "--agent",
            "probe",
            "--isolated",
            "--isolated-expose",
            program.to_str().unwrap(),
            "--",
            program.to_str().unwrap(),
        ];
        let prepared = prepare_trial(&parse(&args), Ok(Some(bin)), &mut out, &mut err)
            .unwrap_or_else(|code| {
                panic!("refused with {code}: {}", String::from_utf8_lossy(&err))
            });
        let Prepared::Isolate {
            req,
            request,
            inner,
        } = prepared
        else {
            panic!("not isolated")
        };
        let code = run_isolated(
            &req,
            &request,
            &inner,
            bwrap,
            test_bounds(),
            &mut out,
            &mut err,
        );
        Ran {
            result: Err(code),
            stdout: String::from_utf8(out).unwrap(),
            stderr: String::from_utf8(err).unwrap(),
        }
    }

    // Linux only: elsewhere every one of these refuses `platform` first,
    // which `macos_refuses_by_name_through_the_whole_entry` proves.
    #[cfg(target_os = "linux")]
    #[test]
    fn every_refused_boundary_is_a_named_harness_error_and_no_agent_runs() {
        let dir = tempfile::tempdir().unwrap();
        let agent_ran = dir.path().join("agent-ran");
        let touch = format!("touch '{}'; exit 0", agent_ran.display());
        let bad_probe = "echo 'bwrap: Creating new namespace failed: ENOSPC' >&2; exit 1";
        let stand_in = |name: &str, version: &str, probe: &str| {
            let home = dir.path().join(name);
            std::fs::create_dir(&home).unwrap();
            script(&home, version, probe, &touch)
        };
        let cases: Vec<(PathBuf, &str)> = vec![
            (
                PathBuf::from("/definitely/not/bwrap"),
                "boundary_unavailable:bwrap_absent",
            ),
            (
                stand_in("old", "bubblewrap 0.9.0", &touch),
                "boundary_unavailable:bwrap_version",
            ),
            (
                stand_in("refusing", "bubblewrap 0.11.1", bad_probe),
                "boundary_unavailable:bwrap_probe",
            ),
        ];
        for (bwrap, reason) in cases {
            let ran = through_the_controller(&bwrap, &agent_ran);
            assert_eq!(ran.result.as_ref().err(), Some(&2), "{reason}");
            assert!(
                ran.stderr.contains(&format!("harness error: {reason}\n")),
                "{reason}: {}",
                ran.stderr
            );
            let row = row(&ran.stdout);
            assert_eq!(row.outcome, Outcome::HarnessError);
            assert_eq!(row.task.as_deref(), Some("signup"));
            assert_eq!(row.agent.as_deref(), Some("probe"));
            assert_eq!(row.concurrency, 1);
            assert!(row.agent_exits.is_empty());
            assert!(!agent_ran.exists(), "{reason}: an agent was launched");
        }
    }

    /// The child half of the stderr test: only does anything when the parent
    /// test re-executes this binary for it, so the controller's own stderr
    /// (a real descriptor, not a captured buffer) can be read by the parent.
    #[cfg(target_os = "linux")]
    #[test]
    fn bwrap_stderr_child() {
        let (Some(bwrap), Some(out)) = (
            std::env::var_os("ISOLATION_STDERR_BWRAP"),
            std::env::var_os("ISOLATION_STDERR_OUT"),
        ) else {
            return;
        };
        let out = PathBuf::from(out);
        let ran = through_the_controller(std::path::Path::new(&bwrap), &out.join("agent-ran"));
        std::fs::write(out.join("row"), ran.stdout).unwrap();
        std::fs::write(out.join("diagnostic"), ran.stderr).unwrap();
        std::fs::write(out.join("code"), format!("{}", ran.result.err().unwrap())).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn bwrap_words_reach_the_controllers_stderr_and_never_the_row() {
        let dir = tempfile::tempdir().unwrap();
        let marker = "marker-4f1c9a";
        let bwrap = script(
            dir.path(),
            "bubblewrap 0.11.1",
            &format!("echo 'bwrap: {marker}' >&2; exit 1"),
            "exit 0",
        );
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "isolation_entry_tests::bwrap_stderr_child",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("ISOLATION_STDERR_BWRAP", &bwrap)
            .env("ISOLATION_STDERR_OUT", dir.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(&format!("bwrap: {marker}\n")),
            "bwrap's own words reach the controller's stderr: {stderr:?}"
        );
        let read = |name: &str| std::fs::read_to_string(dir.path().join(name)).unwrap();
        // The row and the controller's own diagnostic name the step and
        // carry nothing of bwrap's text (0075: finite categories).
        let (row_text, diagnostic) = (read("row"), read("diagnostic"));
        assert!(!row_text.contains(marker), "{row_text}");
        assert!(!diagnostic.contains(marker), "{diagnostic}");
        assert!(diagnostic.contains("harness error: boundary_unavailable:bwrap_probe\n"));
        assert_eq!(read("code"), "2");
        assert_eq!(row(&row_text).outcome, Outcome::HarnessError);
        assert!(!dir.path().join("agent-ran").exists());
    }

    #[test]
    fn the_controllers_envelope_is_the_trial_deadline_plus_the_matrix_grace() {
        let envelope = |task: Option<&str>, deadline_ms| {
            isolated_bounds(&TrialRequest {
                task: task.map(String::from),
                deadline_ms,
                ..Default::default()
            })
            .envelope
        };
        let grace = Duration::from_millis(isolation::TRIAL_GRACE_MS);
        // An explicit deadline wins, as it does for the matrix's children.
        assert_eq!(
            envelope(Some("signup"), Some(20_000)),
            Duration::from_secs(20) + grace
        );
        // Without one, the task's own.
        let own = tasks::find("signup").unwrap().deadline_ms;
        assert_eq!(
            envelope(Some("signup"), None),
            Duration::from_millis(own) + grace
        );
        // A task that does not resolve never gets a runner that runs; the
        // default deadline only bounds the refusal.
        for task in [None, Some("no-such-task")] {
            assert_eq!(
                envelope(task, None),
                Duration::from_millis(tasks::DEFAULT_DEADLINE_MS) + grace
            );
        }
        assert_eq!(
            isolated_bounds(&TrialRequest::default()).drain,
            Duration::from_secs(5)
        );
    }

    #[test]
    fn how_a_launch_ended_is_one_exit_code_and_at_most_one_named_row() {
        let req = TrialRequest {
            task: Some("signup".into()),
            agent: Some("probe".into()),
            ..Default::default()
        };
        let conclude_with = |launched| {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = conclude(&req, launched, &mut out, &mut err);
            (
                code,
                String::from_utf8(out).unwrap(),
                String::from_utf8(err).unwrap(),
            )
        };
        // A row the runner printed is mirrored; the controller adds nothing.
        for code in [0u8, 1, 2] {
            let (got, out, err) = conclude_with(Ok(isolation::Launched::Exited(code)));
            assert_eq!((got, out.as_str(), err.as_str()), (code, "", ""));
        }
        for (launched, name) in [
            (isolation::Launched::NoRow, "isolated_trial_no_row"),
            (
                isolation::Launched::Interrupted,
                "isolated_trial_interrupted",
            ),
        ] {
            let (code, out, err) = conclude_with(Ok(launched));
            assert_eq!(code, 2);
            assert_eq!(err, format!("swarmail-evals: harness error: {name}\n"));
            assert_eq!(row(&out).outcome, Outcome::HarnessError);
        }
        let (code, out, err) =
            conclude_with(Err(isolation::Refusal::Named("concurrent_trials_refused")));
        assert_eq!(code, 2);
        assert!(err.contains("concurrent_trials_refused"));
        assert_eq!(row(&out).outcome, Outcome::HarnessError);
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn macos_refuses_by_name_through_the_whole_entry() {
        let dir = tempfile::tempdir().unwrap();
        // macOS temporary directories sit under the /var -> /private/var
        // symlink, which --isolated-expose refuses; name the real path, as
        // `a_binary` does, so the platform refusal is what this observes.
        let sentinel = std::fs::canonicalize(dir.path()).unwrap().join("agent-ran");
        let ran = through_the_controller(std::path::Path::new("/usr/bin/bwrap"), &sentinel);
        assert_eq!(ran.result.as_ref().err(), Some(&2));
        assert!(
            ran.stderr
                .contains("harness error: boundary_unavailable:platform\n"),
            "{}",
            ran.stderr
        );
        assert_eq!(row(&ran.stdout).outcome, Outcome::HarnessError);
        assert!(!sentinel.exists());
    }
}
