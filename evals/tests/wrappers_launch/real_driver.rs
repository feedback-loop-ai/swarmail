//! Route (b) through the real brokkr v0.17.0 driver (local proof). The
//! release is not in the tree, so these run only with `EVAL_BROKKR_DRIVER`
//! naming the extracted executable; they are ignored otherwise, never
//! silently passed. Inert stand-in CLIs play each harness: no credential,
//! no network beyond loopback, no paid session.
use super::nested::Nested;
use super::*;
use swarmail_evals::runner::{LaunchReport, launch_report_of};
use swarmail_evals::usage::{Fact, Reason};

fn release() -> PathBuf {
    let path = PathBuf::from(std::env::var_os("EVAL_BROKKR_DRIVER").expect("EVAL_BROKKR_DRIVER"));
    // The pin: the executable extracted from the archive whose SHA256SUMS
    // line wrappers::DRIVER_ARCHIVE_SHA256 records.
    let sha = swarmail_evals::identity::file_hash(&path).unwrap();
    assert_eq!(
        sha,
        wrappers::DRIVER_RELEASE_SHA256,
        "not the v0.17.0 release"
    );
    path
}

/// Ignored on every platform unless asked for: the release asset is Linux
/// x86_64 only, and no hard `cfg` leaves its helpers dead elsewhere.
#[test]
#[ignore = "needs the staged brokkr v0.17.0 release in EVAL_BROKKR_DRIVER (Linux x86_64)"]
fn the_release_driver_launches_each_inert_cli_on_the_host_route() {
    let driver = release();
    for (family, model) in super::nested::CASES {
        let n = Nested::new(family, model);
        let record = n.c.root.path().join("cli-record.json");
        let body = format!(
            "#!{}\nFAMILY={}\nRECORD={}\n{}",
            standin_python(),
            json!(family),
            json!(record),
            include_str!("inert_cli.py")
        );
        std::fs::remove_file(&n.cli).unwrap();
        let hop = PathBuf::from(format!("{}.hop", n.cli.display()));
        std::fs::remove_file(&hop).unwrap();
        common::paid::install_native(&n.cli, body.as_bytes());
        // The release itself, copied under the case so its pin's ancestors
        // are the case's own.
        std::fs::remove_file(&n.driver).unwrap();
        std::fs::copy(&driver, &n.driver).unwrap();
        std::fs::set_permissions(&n.driver, std::fs::Permissions::from_mode(0o700)).unwrap();
        n.reselect();
        let (code, err, report) = n.launch(json!({"mode": "real"}));
        assert_eq!(code, Some(0), "{family}: {err}");
        let LaunchReport::Nested(receipt) = launch_report_of(&report) else {
            panic!("{family}: {}", String::from_utf8_lossy(&report));
        };
        assert_eq!(receipt.disposition, "completed", "{family}");
        let f = receipt.facts;
        match family {
            // Input is inclusive of the cache read (10 + 3).
            "claude" => {
                assert_eq!(f.input_tokens, Fact::Present { value: 13 });
                assert_eq!(f.output_tokens, Fact::Present { value: 5 });
                assert_eq!(f.cache_write_tokens, Fact::Present { value: 2 });
                assert_eq!(f.num_turns, Fact::Present { value: 1 });
                assert_eq!(f.total_cost_usd, Fact::Present { value: 0.0125 });
            }
            "codex" => {
                assert_eq!(f.input_tokens, Fact::Present { value: 20 });
                assert_eq!(f.output_tokens, Fact::Present { value: 6 });
                assert_eq!(f.cache_read_tokens, Fact::Present { value: 8 });
            }
            // The inert dsh writes no session file: its final step is
            // recognised and carries no count.
            _ => assert_eq!(
                f.input_tokens,
                Fact::Unavailable {
                    reason: Reason::FieldAbsent
                }
            ),
        }
        let rec: Value = serde_json::from_slice(&std::fs::read(&record).unwrap()).unwrap();
        let env = &rec["env"];
        // Resolved through the controlled PATH and the driver's override,
        // the pinned program ran: dsh's runtime was given the pinned entry
        // first, with no script of ours between them.
        let cli_dir = n.cli.parent().unwrap().display().to_string();
        assert!(
            env["PATH"].as_str().unwrap().starts_with(&cli_dir),
            "{family}"
        );
        if family == "dsh" {
            assert_eq!(rec["argv"][0], json!(n.dsh_pin().entry_path()));
            assert_eq!(env["SPARK_API_KEY"], "<present>");
            assert!(env.get("DASHSCOPE_API_KEY").is_none());
        }
        assert_eq!(env["HOME"], json!(n.c.home), "{family}");
        assert_eq!(rec["fd3"], Value::Null, "{family}: the launch pipe leaked");
        assert_eq!(
            rec["fd4"],
            Value::Null,
            "{family}: the grant endpoint leaked"
        );
        assert!(!env.to_string().contains(CANARY));
        // The result was written inside the work directory (codex under
        // its selected sandbox class), and the DNS inputs were readable.
        // Whether a write is refused is not read from `os.access` on the
        // host's files: the recipe route's read-only binds are proven by a
        // real mount (`evals/tests/wrappers_launch/mount_proof.rs`).
        let result = rec["result_path"].as_str().unwrap();
        assert!(result.starts_with(n.c.work.to_str().unwrap()), "{family}");
        for (path, access) in rec["dns"].as_object().unwrap() {
            assert_eq!(access[0], json!(true), "{family}: {path}");
        }
    }
}

/// What the wrapper handed its driver on one launch, as the stand-in
/// recorded it: the cleared environment, argv, work directory and start.
struct Handed {
    env: Vec<(String, String)>,
    argv: Vec<String>,
    cwd: PathBuf,
    start: Value,
    charter: String,
}

/// Launch `n` through the wrapper over the stand-in driver and keep what
/// the wrapper handed it.
fn handed(n: &Nested, family: &str) -> Handed {
    let (code, err, _) =
        n.launch(json!({"mode": "complete", "finals": [super::nested::smoke_final(family)]}));
    assert_eq!(code, Some(0), "{family}: {err}");
    let rec: Value =
        serde_json::from_slice(&std::fs::read(n.c.root.path().join("driver-record.json")).unwrap())
            .unwrap();
    let env = rec["env"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string()))
        .collect();
    Handed {
        env,
        argv: serde_json::from_value(rec["argv"].clone()).unwrap(),
        cwd: PathBuf::from(rec["cwd"].as_str().unwrap()),
        start: rec["start"].clone(),
        charter: rec["charter"].as_str().unwrap().to_string(),
    }
}

/// The family's home beneath `home`, as 0145's table names it.
fn family_home(home: &Path, family: &str) -> PathBuf {
    swarmail_evals::transcript::nested::home_of(family)
        .iter()
        .fold(home.to_path_buf(), |p, c| p.join(c))
}

/// Re-drive `driver` with exactly the handed environment, argv and work
/// directory over forge-driver/v1, with the handed start and a fresh result
/// path inside the work directory. Returns the exchange's ending, the
/// descriptor its validated checkpoints name (the wrapper's own rule) and
/// whether the fresh result was written.
fn replay(
    driver: &Path,
    family: &str,
    h: &Handed,
) -> (
    Result<swarmail_evals::driver::Disposition, swarmail_evals::driver::ProtocolError>,
    swarmail_evals::transcript::nested::Descriptor,
    bool,
) {
    use std::io::Write as _;
    use swarmail_evals::driver::{self, Disposition, Identity, StartInput};
    use swarmail_evals::transcript::nested::{self, Ending};
    let input = &h.start["input"];
    let text = |k: &str| input[k].as_str().unwrap().to_string();
    let workdir = PathBuf::from(text("workdir"));
    let result = workdir.join("replayed-result.json");
    let _ = std::fs::remove_file(&result);
    let role = PathBuf::from(text("role_path"));
    if !role.exists() {
        std::fs::create_dir_all(role.parent().unwrap()).unwrap();
        std::fs::write(&role, &h.charter).unwrap();
    }
    let start = StartInput {
        feature: text("feature"),
        phase: text("phase"),
        seat: text("seat"),
        role_path: text("role_path"),
        workdir: text("workdir"),
        result_path: result.display().to_string(),
        allowed_results: serde_json::from_value(input["allowed_results"].clone()).unwrap(),
        context: input["context"].clone(),
    };
    let id = Identity {
        effect_id: h.start["effect_id"].as_str().unwrap().into(),
        attempt_id: h.start["attempt_id"].as_str().unwrap().into(),
        seat: h.start["seat"].as_str().unwrap().into(),
    };
    let mut child = std::process::Command::new(driver)
        .args(&h.argv)
        .current_dir(&h.cwd)
        .env_clear()
        .envs(h.env.iter().map(|(k, v)| (k, v)))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take();
    let reader = std::io::BufReader::new(child.stdout.take().unwrap());
    let (ex, out) = driver::run(
        reader,
        id,
        &start,
        |bytes, last| {
            let w = stdin.as_mut().ok_or(std::io::ErrorKind::BrokenPipe)?;
            w.write_all(&bytes)?;
            w.flush()?;
            if last {
                stdin = None;
            }
            Ok(())
        },
        || {},
    );
    drop(stdin);
    let began = std::time::Instant::now();
    while child.try_wait().unwrap().is_none() {
        if began.elapsed() > std::time::Duration::from_secs(60) {
            child.kill().unwrap();
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let ending = match out {
        Ok(Disposition::Completed) => Ending::Completed,
        Ok(_) => Ending::Failed,
        Err(_) => Ending::Broken,
    };
    let d = nested::descriptor(family, ex.checkpoints(), ending);
    (out, d, result.exists())
}

/// The replay itself, over the stand-in driver: what the wrapper handed it,
/// replayed verbatim, reaches a completed exchange with an in-workdir
/// result, and the stand-in's descriptor (its home derived from the HOME it
/// was given) names the trial's private HOME plus the family's root. This
/// proves the equipment the ignored release proof below relies on; the
/// stand-in's home is its own construction, never evidence of the release.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "bind ownership is read from /proc (Linux)"
)]
#[test]
fn a_replay_of_the_wrappers_driver_inputs_reads_the_reported_home() {
    use swarmail_evals::transcript::nested::Descriptor;
    for (family, model) in super::nested::CASES {
        let n = Nested::new(family, model);
        let h = handed(&n, family);
        let home = h.env.iter().find(|(k, _)| k == "HOME").unwrap().1.clone();
        assert_eq!(Path::new(&home), n.c.home.as_path(), "{family}");
        let mode = json!({"mode": "complete", "descriptor": true, "finals": [super::nested::smoke_final(family)]});
        let _ = std::fs::remove_file(&n.mode);
        private(&n.mode, mode.to_string().as_bytes());
        let (out, d, wrote) = replay(&n.driver, family, &h);
        assert_eq!(
            out,
            Ok(swarmail_evals::driver::Disposition::Completed),
            "{family}"
        );
        assert!(wrote, "{family}: no in-workdir result");
        let Descriptor::Named { home, finished, .. } = d else {
            panic!("{family}: {d:?}")
        };
        assert!(finished, "{family}");
        assert!(
            Path::new(&home)
                .components()
                .eq(family_home(&n.c.home, family).components()),
            "{family}: {home}"
        );
    }
}

/// The offline home proof against the real release (0145, #426): the
/// wrapper's driver inputs for each family, captured through the stand-in,
/// replayed to the digest-verified brokkr 0.17.0 over the inert CLIs. Every
/// family whose release run names a descriptor must name the trial's
/// private HOME plus the family's root, component by component, after a
/// completed exchange with an in-workdir result; a family whose run names
/// none is reported as unobserved (`--nocapture`), never counted. It proves
/// where the release *says* the file is under the wrapper's environment,
/// not that a paid session's file lands there: that live proof is still
/// outstanding for every family (`evals/wrappers.md`).
#[test]
#[ignore = "needs the staged brokkr v0.17.0 release in EVAL_BROKKR_DRIVER (Linux x86_64)"]
fn the_release_driver_reports_each_familys_home_under_the_wrappers_environment() {
    use swarmail_evals::transcript::nested::Descriptor;
    let driver = release();
    let mut observed = Vec::new();
    let mut unobserved = Vec::new();
    for (family, model) in super::nested::CASES {
        let n = Nested::new(family, model);
        let h = handed(&n, family);
        let record = n.c.root.path().join("cli-record.json");
        let body = format!(
            "#!{}\nFAMILY={}\nRECORD={}\n{}",
            standin_python(),
            json!(family),
            json!(record),
            include_str!("inert_cli.py")
        );
        std::fs::remove_file(&n.cli).unwrap();
        let hop = PathBuf::from(format!("{}.hop", n.cli.display()));
        let _ = std::fs::remove_file(&hop);
        common::paid::install_native(&n.cli, body.as_bytes());
        let (out, d, wrote) = replay(&driver, family, &h);
        assert_eq!(
            out,
            Ok(swarmail_evals::driver::Disposition::Completed),
            "{family}"
        );
        assert!(wrote, "{family}: no in-workdir result");
        match d {
            Descriptor::Named { home, .. } => {
                assert!(
                    Path::new(&home)
                        .components()
                        .eq(family_home(&n.c.home, family).components()),
                    "{family}: the release reported {home}"
                );
                observed.push(family);
            }
            Descriptor::Absent => unobserved.push(family),
            Descriptor::Invalid => panic!("{family}: an invalid descriptor"),
        }
    }
    eprintln!("release descriptor homes: observed {observed:?}, not named {unobserved:?}");
}
