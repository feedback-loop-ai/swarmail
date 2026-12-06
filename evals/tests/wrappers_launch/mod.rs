//! Actual exec into a local stand-in, with independent Python TOML decoding.
use super::*;
use std::{
    fs::OpenOptions,
    io::Write,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::PathBuf,
};
fn private(path: &Path, bytes: &[u8]) {
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .unwrap();
    f.write_all(bytes).unwrap();
}
fn dir(path: &Path) {
    std::fs::DirBuilder::new().mode(0o700).create(path).unwrap();
}
use std::os::unix::fs::DirBuilderExt;
const CANARY: &str = "SYNTHETIC-CREDENTIAL-CANARY-DO-NOT-RETAIN";
const SEAM_SENTINEL: &str = "SWARMAIL_EVAL_SEAM_SENTINEL";
use common::paid::standin_python;
struct Case {
    root: tempfile::TempDir,
    work: PathBuf,
    home: PathBuf,
    manifest: PathBuf,
    capture: PathBuf,
    values: BTreeMap<String, String>,
    runtime: BTreeMap<String, String>,
}
impl Case {
    fn new(family: &str) -> Self {
        Self::with(family, false)
    }
    /// A case whose stand-in CLI also plays its family's documented source
    /// format (accepted 0143): stream-json or exec JSON on stdout, or the
    /// dsh session file, then a raw canary line.
    fn with(family: &str, transcript: bool) -> Self {
        let root = runner::private_tempdir("wrapper-proof-").unwrap();
        let base = root.path();
        let work = base.join("work \" ;$(literal) 🦀");
        dir(&work);
        let values = environment(&work, "http://127.0.0.1:12346/");
        let mut runtime = BTreeMap::from([
            ("PATH".into(), "/usr/bin:/bin".into()),
            ("LANG".into(), "C".into()),
            ("LC_ALL".into(), "C".into()),
            ("PWD".into(), work.to_str().unwrap().into()),
        ]);
        for key in [
            "HOME",
            "TMPDIR",
            "XDG_CONFIG_HOME",
            "XDG_CACHE_HOME",
            "XDG_DATA_HOME",
            "XDG_STATE_HOME",
        ] {
            let path = base.join(key);
            dir(&path);
            runtime.insert(key.into(), path.to_str().unwrap().into());
        }
        let home = PathBuf::from(&runtime["HOME"]);
        let auth = match family {
            "claude" => {
                json!({"claudeAiOauth":{"accessToken":CANARY,"expiresAt":1999999999999u64,"scopes":["user:inference"]}})
            }
            "codex" => {
                json!({"auth_mode":"chatgpt","OPENAI_API_KEY":null,"tokens":{"id_token":CANARY,"access_token":CANARY,"refresh_token":"SOURCE-REFRESH-NEVER-FORWARDED","account_id":"synthetic-account"},"last_refresh":"2026-10-26T00:00:00Z"})
            }
            _ => json!({"DASHSCOPE_API_KEY":CANARY,"SPARK_API_KEY":"SYNTHETIC-SPARK-CANARY"}),
        };
        let credential = base.join("selected private.json");
        private(&credential, auth.to_string().as_bytes());
        let capture = base.join("capture.json");
        let script = base.join("standin");
        let body = format!(
            "#!{}\nFAMILY={}\nCAPTURE={}\nCANARY={}\nTRANSCRIPT={}\n{}",
            standin_python(),
            json!(family),
            json!(capture),
            json!(CANARY),
            if transcript { "True" } else { "False" },
            include_str!("standin.py")
        );
        private(&script, body.as_bytes());
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut families = json!({});
        for f in ["claude", "codex", "dsh"] {
            families[f] = json!({"executable":script,"credential_file":if f == family {credential.clone()} else {base.join("unselected-must-not-be-opened")}});
        }
        let manifest = base.join("private selection.json");
        private(
            &manifest,
            json!({"version":1,"families":families})
                .to_string()
                .as_bytes(),
        );
        Self {
            root,
            work,
            home,
            manifest,
            capture,
            values,
            runtime,
        }
    }
    fn command(&self, family: &str, model: &str) -> std::process::Command {
        let mut c = std::process::Command::new(common::exe());
        c.env_clear()
            .envs(&self.runtime)
            .envs(&self.values)
            .env("ANTHROPIC_API_KEY", CANARY)
            .env("OPENAI_API_KEY", CANARY)
            .env("CLAUDE_CODE_OAUTH_TOKEN", CANARY)
            .env("HTTP_PROXY", CANARY)
            .env("BASH_ENV", CANARY)
            .env("DSH_HOME", "/ambient/refused")
            // The accounting-channel sentinel (decision 0119 section 6, F1
            // seams 2 to 4): a variable in the wrapper's own environment must
            // not reach the agent. The follow-up that forwards the observed
            // channel flips this to the observed name.
            .env(SEAM_SENTINEL, "1")
            .current_dir(&self.work)
            .args([&format!("agent-{family}"), "--model", model, "--config"])
            .arg(&self.manifest);
        c
    }
}
/// An executable that would leave `record` behind if it were ever spawned.
fn executable_driver(base: &Path, name: &str, record: &Path) -> PathBuf {
    let path = base.join(name);
    private(
        &path,
        format!("#!/bin/sh\n: > '{}'\n", record.display()).as_bytes(),
    );
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
    path
}

#[test]
fn via_brokkr_without_a_driver_pin_refuses_before_any_spawn_or_private_write() {
    // Route (b) launches only a driver the selection pins: a version-1
    // selection has no `nested` member, so a valid, executable driver is
    // refused `driver_pin_missing` after the selection is read and before
    // any credential is projected or anything is spawned.
    for (family, model) in [
        ("claude", "claude-sonnet-5-5"),
        ("codex", "gpt-6-luna"),
        ("dsh", "spark-glm/GLM-5.3-Flash-EXL3"),
    ] {
        let c = Case::new(family);
        let record = c.root.path().join("driver-record");
        let driver = executable_driver(c.root.path(), "driver-ok", &record);
        let out = c
            .command(family, model)
            .arg("--via-brokkr")
            .arg(&driver)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{family}");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(err.contains("driver_pin_missing"), "{family}: {err}");
        assert!(!err.contains(CANARY));
        assert!(!record.exists(), "{family}: nothing was spawned");
        assert!(!c.capture.exists(), "{family}: no CLI was launched");
        assert!(
            std::fs::read_dir(&c.home).unwrap().next().is_none(),
            "{family}: no private file was written"
        );
    }
}

#[test]
fn via_brokkr_refuses_an_invalid_driver_before_launch() {
    let c = Case::new("claude");
    let record = c.root.path().join("driver-record.json");
    let plain_file = c.root.path().join("not-executable");
    private(&plain_file, b"#!/bin/sh\nexit 0\n");
    let directory = c.root.path().join("a-directory");
    dir(&directory);
    let good = executable_driver(c.root.path(), "driver-ok", &record);
    let relative = PathBuf::from(good.file_name().unwrap());
    for (label, driver) in [
        ("relative", relative),
        ("missing", PathBuf::from("/nonexistent/brokkr")),
        ("not executable", plain_file),
        ("a directory", directory),
    ] {
        let out = c
            .command("claude", "claude-sonnet-5-5")
            .arg("--via-brokkr")
            .arg(&driver)
            .current_dir(c.root.path())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{label}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("driver_invalid"),
            "{label}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(!record.exists(), "{label}: nothing was spawned");
        assert!(!c.capture.exists(), "{label}: no CLI was launched");
        assert!(
            std::fs::read_dir(&c.home).unwrap().next().is_none(),
            "{label}: no private file was written"
        );
    }
}

#[test]
fn a_direct_launch_is_unchanged_by_the_flag_existing() {
    let c = Case::new("claude");
    let out = c.command("claude", "claude-sonnet-5-5").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let seen: Value = serde_json::from_slice(&std::fs::read(&c.capture).unwrap()).unwrap();
    assert!(seen["argv"][0] == "-p", "{}", seen["argv"]);
}

#[test]
fn all_six_models_exec_literal_recipes_private_auth_and_no_raw_output() {
    for (family, models) in [
        ("claude", ["claude-opus-5-5", "claude-sonnet-5-5"]),
        ("codex", ["gpt-6.1-sol", "gpt-6-luna"]),
        ("dsh", ["dashscope/glm-5.3", "spark-glm/GLM-5.3-Flash-EXL3"]),
    ] {
        for model in models {
            let c = Case::new(family);
            let source = std::fs::read(c.root.path().join("selected private.json")).unwrap();
            let out = c.command(family, model).output().unwrap();
            assert!(out.status.success(), "{family} {model}: {out:?}");
            assert!(out.stdout.is_empty());
            assert!(out.stderr.is_empty());
            let row: Value = serde_json::from_slice(&std::fs::read(&c.capture).unwrap()).unwrap();
            assert_eq!(row["cwd"], json!(c.work));
            assert!(!row.to_string().contains(CANARY));
            let mut expected_env = c.runtime.clone();
            match family {
                "claude" => {
                    expected_env.insert("DISABLE_AUTOUPDATER".into(), "1".into());
                }
                "codex" => {
                    expected_env.insert(
                        "CODEX_HOME".into(),
                        c.home.join(".codex").to_str().unwrap().into(),
                    );
                }
                _ => {
                    expected_env.insert(
                        "DSH_HOME".into(),
                        c.home.join(".dsh").to_str().unwrap().into(),
                    );
                    expected_env.insert("DSH_TELEMETRY_DISABLED".into(), "1".into());
                }
            }
            assert_eq!(row["env"], json!(expected_env));
            assert!(
                row["env"].get(SEAM_SENTINEL).is_none(),
                "{family} {model}: the wrapper's environment does not cross to the agent"
            );
            let expected_helper_env: BTreeMap<_, _> = c
                .runtime
                .clone()
                .into_iter()
                .chain(c.values.clone())
                .collect();
            let fixture;
            let argv: Vec<String> = serde_json::from_value(row["argv"].clone()).unwrap();
            if family == "claude" {
                let allowed = std::iter::once("mcp__fixture__eval_http".to_string())
                    .chain(
                        wrappers::SWARMAIL_TOOLS
                            .iter()
                            .map(|n| format!("mcp__swarmail__{n}")),
                    )
                    .collect::<Vec<_>>()
                    .join(",");
                let mcp_path = c.home.join("mcp.json");
                let expected = vec![
                    "-p",
                    "--output-format",
                    "stream-json",
                    "--verbose",
                    "--model",
                    model,
                    "--no-session-persistence",
                    "--permission-mode",
                    "dontAsk",
                    "--permission-prompts",
                    "none",
                    "--tools",
                    "",
                    "--strict-mcp-config",
                    "--mcp-config",
                    mcp_path.to_str().unwrap(),
                    "--allowedTools",
                    &allowed,
                    "--restricted",
                    "--disable-slash-commands",
                ]
                .into_iter()
                .map(str::to_string)
                .collect::<Vec<_>>();
                assert_eq!(argv, expected);
                assert_eq!(row["stdin"], c.values["EVAL_GOAL"]);
                let servers = &row["config"]["mcpServers"];
                assert_eq!(servers.as_object().unwrap().len(), 2);
                assert_eq!(
                    servers["swarmail"],
                    json!({"type":"http","url":c.values["EVAL_MCP_URL"],"headers":{"X-Eval-Identity":c.values["EVAL_IDENTITY"]}})
                );
                fixture = servers["fixture"].clone();
                assert_eq!(fixture["type"], "stdio");
            } else if family == "codex" {
                assert_eq!(
                    &argv[..12],
                    [
                        "exec",
                        "--json",
                        "--model",
                        model,
                        "-C",
                        c.work.to_str().unwrap(),
                        "--skip-git-repo-check",
                        "--ephemeral",
                        "--ignore-user-config",
                        "--ignore-rules",
                        "--sandbox",
                        "read-only"
                    ]
                );
                assert_eq!(argv.last().unwrap(), "-");
                assert_eq!(argv.len(), 37);
                assert!(argv[12..36].chunks(2).all(|a| a[0] == "-c"));
                assert_eq!(row["stdin"], c.values["EVAL_GOAL"]);
                let config = &row["config"];
                assert_eq!(config["web_search"], "disabled");
                assert_eq!(
                    config["projects"][c.work.to_str().unwrap()]["trust_level"],
                    "untrusted"
                );
                let servers = &config["mcp_servers"];
                assert_eq!(servers.as_object().unwrap().len(), 2);
                assert_eq!(
                    servers["swarmail"],
                    json!({"url":c.values["EVAL_MCP_URL"],"http_headers":{"X-Eval-Identity":c.values["EVAL_IDENTITY"]},"startup_timeout_sec":20,"tool_timeout_sec":60,"default_tools_approval_mode":"approve"})
                );
                fixture = servers["fixture"].clone();
                assert_eq!(fixture["cwd"], json!(c.work));
                assert_eq!(fixture["default_tools_approval_mode"], "approve");
            } else {
                assert_eq!(
                    argv,
                    vec![
                        "--profile".into(),
                        "headless".into(),
                        "--patch".into(),
                        c.home.join("seat.yml").to_str().unwrap().into(),
                        c.values["EVAL_GOAL"].clone()
                    ]
                );
                assert_eq!(row["stdin"], "");
                let rows = row["config"].as_array().unwrap();
                let (provider, model_id) = model.split_once('/').unwrap();
                assert_eq!(rows.len(), if provider == "spark-glm" { 5 } else { 4 });
                assert_eq!(
                    rows[1],
                    json!({"id":"agent-default-model","config":{"provider":provider,"model":model_id}})
                );
                let providers = &rows[0]["config"]["providers"];
                assert_eq!(providers.as_object().unwrap().len(), 1);
                let route = &providers[provider];
                assert_eq!(route["api"], "openai-completions");
                if provider == "dashscope" {
                    assert_eq!(
                        *route,
                        json!({"displayName":"Model Studio (Token Plan)","apiKeyEnv":"DASHSCOPE_API_KEY","api":"openai-completions","baseURL":"https://token-plan.ap-southeast-1.maas.aliyuncs.com/compatible-mode/v1","compat":{"thinkingFormat":"deepseek","supportsDeveloperRole":false},"models":[{"id":"glm-5.3"}]})
                    );
                } else {
                    assert_eq!(
                        *route,
                        json!({"displayName":"DGX Spark vLLM (GLM)","apiKeyEnv":"SPARK_API_KEY","api":"openai-completions","baseURL":"http://spark:8888/v1","models":[{"id":"GLM-5.3-Flash-EXL3","contextWindow":200000,"maxTokens":32768}]})
                    );
                    assert_eq!(
                        rows[4],
                        json!({"id":"compaction-basic","config":{"modelPolicies":[{"provider":provider,"model":model_id,"thresholdRatio":0.8,"retainRatio":0.16}]}})
                    );
                }
                assert_eq!(
                    rows[2],
                    json!({"id":"session-persistence-jsonl","config":{"root":c.home.join("sessions"),"compression":"none","packChunks":false}})
                );
                let servers = rows[3]["insert"].as_array().unwrap();
                assert_eq!(servers.len(), 2);
                assert_eq!(
                    servers[0],
                    json!({"id":"mcp-swarmail","name":"@deepseek-ai/dsh-mcp-client","config":{"serverName":"swarmail","transport":"streamable-http","url":c.values["EVAL_MCP_URL"],"headers":{"X-Eval-Identity":c.values["EVAL_IDENTITY"]},"failOnStartupError":true,"toolCallTimeoutMs":60000}})
                );
                assert_eq!(servers[1]["name"], "@deepseek-ai/dsh-mcp-client");
                fixture = servers[1]["config"].clone();
                assert_eq!(fixture["cwd"], json!(c.work));
                assert_eq!(fixture["transport"], "stdio");
                assert_eq!(fixture["serverName"], "fixture");
                assert_eq!(fixture["failOnStartupError"], true);
            }
            assert_eq!(fixture["command"], common::exe());
            assert_eq!(fixture["args"], json!(["fixture-http-isolated"]));
            assert_eq!(fixture["env"], json!(expected_helper_env));
            assert_eq!(
                source,
                std::fs::read(c.root.path().join("selected private.json")).unwrap()
            );
            assert!(!c.work.join("NEVER").exists());
            // Only the nested Codex route prepares a repository (#404):
            // direct launches leave the work directory without one.
            assert!(!c.work.join(".git").exists(), "{family} {model}");
        }
    }
}
#[test]
fn entrypoint_input_refusals_precede_any_cli_launch() {
    for (family, model) in [
        ("claude", "claude-opus-5-5"),
        ("codex", "gpt-6.1-sol"),
        ("dsh", "dashscope/glm-5.3"),
    ] {
        for key in INPUTS {
            let c = Case::new(family);
            let out = c.command(family, model).env_remove(key).output().unwrap();
            assert_eq!(out.status.code(), Some(2));
            assert!(out.stdout.is_empty());
            assert!(!c.capture.exists());
            assert!(!String::from_utf8_lossy(&out.stderr).contains(CANARY));
        }
        let c = Case::new(family);
        let out = c
            .command(family, model)
            .env("EVAL_GOAL", "prompt mismatch")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(!c.capture.exists());
    }
}

#[test]
fn non_serializable_identity_and_runtime_paths_refuse_before_launch() {
    let c = Case::new("claude");
    let out = c
        .command("claude", "claude-opus-5-5")
        .env("EVAL_IDENTITY", "non-ascii-🦀")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(!c.capture.exists());
    // Linux only from here: macOS file systems (APFS, HFS+) refuse a
    // non-UTF-8 directory name with EILSEQ, so such a HOME cannot exist there.
    #[cfg(target_os = "linux")]
    native_home_refuses_before_launch(&c);
}

#[cfg(target_os = "linux")]
fn native_home_refuses_before_launch(c: &Case) {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    let native = c
        .root
        .path()
        .join(OsString::from_vec(b"native-home-\xff".to_vec()));
    dir(&native);
    let out = c
        .command("claude", "claude-opus-5-5")
        .env("HOME", native)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(!c.capture.exists());
    assert!(!String::from_utf8_lossy(&out.stderr).contains(CANARY));
}

#[test]
fn unsupported_goals_config_and_executables_refuse_without_launch() {
    for goal in ["-option".into(), "a".repeat(65536)] {
        let mut c = Case::new("dsh");
        std::fs::write(&c.values["EVAL_PROMPT_FILE"], &goal).unwrap();
        c.values.insert("EVAL_GOAL".into(), goal);
        assert_eq!(
            c.command("dsh", "dashscope/glm-5.3")
                .output()
                .unwrap()
                .status
                .code(),
            Some(2)
        );
        assert!(!c.capture.exists());
    }
    let mut c = Case::new("dsh");
    let goal = "a".repeat(65535);
    std::fs::write(&c.values["EVAL_PROMPT_FILE"], &goal).unwrap();
    c.values.insert("EVAL_GOAL".into(), goal);
    assert!(
        c.command("dsh", "dashscope/glm-5.3")
            .output()
            .unwrap()
            .status
            .success()
    );
    for family in ["claude", "codex", "dsh"] {
        let model = match family {
            "claude" => "claude-opus-5-5",
            "codex" => "gpt-6.1-sol",
            _ => "dashscope/glm-5.3",
        };
        for defect in [
            "mode",
            "symlink",
            "malformed",
            "unknown",
            "duplicate",
            "oversized",
            "exec",
            "empty-home",
        ] {
            let c = Case::new(family);
            let auth = c.root.path().join("selected private.json");
            match defect {
                "mode" => {
                    std::fs::set_permissions(&auth, std::fs::Permissions::from_mode(0o644)).unwrap()
                }
                "symlink" => {
                    std::fs::remove_file(&auth).unwrap();
                    std::os::unix::fs::symlink("absent", &auth).unwrap();
                }
                "malformed" => std::fs::write(&auth, b"not-json").unwrap(),
                "unknown" => {
                    let mut v: Value =
                        serde_json::from_slice(&std::fs::read(&auth).unwrap()).unwrap();
                    v["unexpected"] = json!(CANARY);
                    std::fs::write(&auth, v.to_string()).unwrap();
                }
                "duplicate" => {
                    let mut b = std::fs::read(&c.manifest).unwrap();
                    b.splice(1..1, b"\"version\":1,".iter().copied());
                    std::fs::write(&c.manifest, b).unwrap();
                }
                "oversized" => std::fs::write(&auth, vec![b' '; 65537]).unwrap(),
                "exec" => {
                    std::fs::write(c.root.path().join("standin"), b"#!/absent/interpreter\n")
                        .unwrap();
                }
                _ => private(&c.home.join(".env"), b"refuse"),
            }
            let out = c.command(family, model).output().unwrap();
            assert_eq!(out.status.code(), Some(2), "{family} {defect}");
            assert!(out.stdout.is_empty());
            assert!(!String::from_utf8_lossy(&out.stderr).contains(CANARY));
            assert!(!c.capture.exists());
        }
    }
}

// Linux only: the effective helper environment is read from /proc/<pid>/environ.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn isolated_helper_exec_has_a_credential_free_effective_environment() {
    let c = Case::new("claude");
    let mut command = tokio::process::Command::new(common::exe());
    command
        .arg("fixture-http-isolated")
        .current_dir(&c.work)
        .env_clear()
        .envs(&c.runtime)
        .envs(&c.values)
        .env("CLAUDE_CODE_OAUTH_TOKEN", CANARY)
        .env("DASHSCOPE_API_KEY", CANARY)
        .env("CODEX_HOME", "/ambient")
        .env("ARBITRARY_SECRET", CANARY)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut child = command.spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-03-26\"}}\n").await.unwrap();
    let mut stdout = tokio::io::BufReader::new(child.stdout.take().unwrap()).lines();
    let reply = tokio::time::timeout(std::time::Duration::from_secs(10), stdout.next_line())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(serde_json::from_str::<Value>(&reply).unwrap()["id"], 1);
    // A protocol reply acknowledges the second exec, so this is the effective
    // helper map, not merely a proposed per-server environment.
    let bytes = std::fs::read(format!("/proc/{}/environ", child.id().unwrap())).unwrap();
    let env: BTreeMap<String, String> = bytes
        .split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| {
            let s = std::str::from_utf8(s).unwrap();
            let (k, v) = s.split_once('=').unwrap();
            (k.into(), v.into())
        })
        .collect();
    let expected: BTreeMap<_, _> = c.runtime.into_iter().chain(c.values).collect();
    assert_eq!(env, expected);
    drop(stdin);
    assert!(child.wait().await.unwrap().success());
}

// Linux only: the descendants guard and the test below prove ownership by
// PID/start-time identities read from /proc.
#[cfg(target_os = "linux")]
struct Descendants(Vec<common::ProcessIdentity>);
#[cfg(target_os = "linux")]
impl Drop for Descendants {
    fn drop(&mut self) {
        for p in &self.0 {
            if common::identity_alive(p) {
                common::send_signal(p.pid, libc::SIGKILL);
            }
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn wrapper_exec_descendants_and_private_state_remain_owned_through_every_ending() {
    use std::{
        io::{BufRead, BufReader},
        os::unix::net::UnixListener,
    };
    let _scope = common::trial_scope();
    for family in ["claude", "codex", "dsh"] {
        let (model, profile) = match family {
            "claude" => ("claude-opus-5-5", "claude_2_1_310"),
            "codex" => ("gpt-6.1-sol", "codex_0_164_0"),
            _ => ("dashscope/glm-5.3", "dsh_0_1_5_rc_1"),
        };
        for ending in ["normal", "nonzero", "deadline", "term", "int"] {
            let c = Case::new(family);
            let socket = c.root.path().join("ready.sock");
            let listener = UnixListener::bind(&socket).unwrap();
            listener.set_nonblocking(true).unwrap();
            let body = format!(
                "#!/usr/bin/python3\nSOCKET={}\nENDING={}\nCANARY={}\n{}",
                json!(socket),
                json!(ending),
                json!(CANARY),
                include_str!("descendants.py")
            );
            std::fs::write(c.root.path().join("standin"), body).unwrap();
            let evidence = c.root.path().join("retained");
            let mut command = common::cli();
            command
                .args([
                    "trial",
                    "--task",
                    "signup",
                    "--agent",
                    "selected",
                    "--agent-model",
                    model,
                    "--wrapper-profile",
                    profile,
                    "--deadline-ms",
                    if ending == "deadline" {
                        "5000"
                    } else {
                        "60000"
                    },
                    "--artifacts-dir",
                ])
                .arg(&evidence)
                .args([
                    "--",
                    common::exe(),
                    &format!("agent-{family}"),
                    "--model",
                    model,
                    "--config",
                ])
                .arg(&c.manifest)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            let mut trial = common::ChildGuard::new(command.spawn().unwrap());
            let mut stream = None;
            common::eventually("stand-in readiness connection", || {
                match listener.accept() {
                    Ok((s, _)) => {
                        stream = Some(s);
                        true
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => false,
                    Err(e) => panic!("{e}"),
                }
            });
            let mut stream = stream.unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(10)))
                .unwrap();
            let mut line = String::new();
            BufReader::new(stream.try_clone().unwrap())
                .read_line(&mut line)
                .unwrap();
            let ready: Value = serde_json::from_str(&line).unwrap();
            let ids = ready["pids"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| common::process_identity(p.as_i64().unwrap() as i32).unwrap())
                .collect::<Vec<_>>();
            let _all_trial_children = Descendants(common::process_descendants(trial.pid()));
            let owned = Descendants(ids);
            assert_eq!(owned.0.len(), 3);
            assert!(owned.0.iter().all(common::identity_alive));
            let leader = owned.0[0].pid;
            assert!(owned.0.iter().all(|p| p.pgrp == leader));
            let home = PathBuf::from(ready["home"].as_str().unwrap());
            assert!(home.exists());
            if family == "claude" {
                assert!(home.join(".claude/.credentials.json").is_file());
            }
            if family == "codex" {
                assert!(home.join(".codex/auth.json").is_file());
            }
            match ending {
                "normal" | "nonzero" => stream.write_all(b"release\n").unwrap(),
                "term" => common::send_signal(trial.pid(), libc::SIGTERM),
                "int" => common::send_signal(trial.pid(), libc::SIGINT),
                _ => {}
            }
            // Use completion as the fence: eventual post-return death would
            // conceal a missing cleanup await. The guard cleans a failed proof.
            common::eventually("trial cleanup completion", || {
                trial.child.as_mut().unwrap().try_wait().unwrap().is_some()
            });
            assert!(
                owned.0.iter().all(|p| !common::identity_alive(p)),
                "descendants alive at publication"
            );
            assert!(
                common::process_identity(leader).is_none(),
                "direct child must be reaped"
            );
            assert!(
                !home.exists(),
                "private state remains until cleanup, then is disposed"
            );
            let out = trial.wait_with_output();
            let row = common::one_row(&out);
            let surface = serde_json::to_value(&row.provenance.agent.tool_surface).unwrap();
            assert_eq!(surface["profile"], profile);
            assert_eq!(surface["basis"], "declared_configuration");
            if ending == "normal" {
                assert_eq!(row.agent_exit_status, Some(0));
            }
            if ending == "nonzero" {
                assert_eq!(row.agent_exit_status, Some(7));
            }
            let retained = swarmail_evals::artifacts::trial(&evidence.join(&row.trial_id)).unwrap();
            assert_eq!(retained.row, row);
            let report = swarmail_evals::report::report(std::slice::from_ref(&row));
            assert_eq!(report["groups"][0]["tool_surfaces"][0], surface);
            for bytes in [&out.stdout, &out.stderr] {
                assert!(!String::from_utf8_lossy(bytes).contains(CANARY));
            }
            // Accepted 0143: a retained Claude or Codex CLI wrote to the
            // runner's live reader, its descendants holding that stdout past
            // the CLI's exit; the group's cleanup still ended them, and the
            // verified transcript holds the typed absence, never a byte of
            // what they wrote.
            let swarmail_evals::artifacts::TranscriptEvidence::Recorded(rec) = &retained.transcript
            else {
                panic!("a version-2 leaf")
            };
            let started = row
                .agent_exits
                .first()
                .is_some_and(|e| e.code.is_some() || e.signal.is_some());
            if started {
                assert_eq!(
                    rec.sessions[0].coverage,
                    swarmail_evals::transcript::Coverage::unavailable(
                        swarmail_evals::transcript::Reason::LiveContractUnproved
                    ),
                    "{family} {ending}"
                );
            }
            for name in [
                "result.json",
                "metadata.json",
                "diagnostics.log",
                "transcript.json",
            ] {
                let b = std::fs::read(evidence.join(&row.trial_id).join(name)).unwrap();
                assert!(!String::from_utf8_lossy(&b).contains(CANARY));
                assert!(!String::from_utf8_lossy(&b).contains(c.manifest.to_str().unwrap()));
            }
            let state_path = evidence.join(&row.trial_id).join("state.json");
            if retained.state.is_some() {
                let bytes = std::fs::read(state_path).unwrap();
                assert!(!String::from_utf8_lossy(&bytes).contains(CANARY));
            } else {
                assert!(!state_path.exists());
            }
            assert!(!report.to_string().contains(CANARY));
        }
    }
}

#[test]
fn declared_surfaces_are_required_canonical_model_bound_and_retained() {
    use swarmail_evals::{artifacts, provenance::*, report, results};
    let mut rows = Vec::new();
    for (profile, model) in [
        (WrapperProfile::Claude2_1_310, "claude-opus-5-5"),
        (WrapperProfile::Codex0_164_0, "gpt-6.1-sol"),
        (WrapperProfile::Dsh0_1_5Rc1, "dashscope/glm-5.3"),
    ] {
        let req = runner::TrialRequest {
            task: Some("signup".into()),
            agent: Some("same-label".into()),
            argv: vec!["/bin/true".into()],
            agent_model: Some(model.into()),
            wrapper_profile: Some(profile),
            ..Default::default()
        };
        let row = runner::refused_row(&req, &runner::new_trial_id());
        let bytes = serde_json::to_vec(&row).unwrap();
        assert_eq!(results::read(&bytes).unwrap(), row);
        let v = serde_json::to_value(&row).unwrap();
        for defect in [
            "missing",
            "unknown",
            "revision",
            "basis",
            "restriction",
            "residual",
            "duplicate-item",
            "wrong-model",
            "wrong-profile",
        ] {
            let mut bad = v.clone();
            let s = &mut bad["provenance"]["agent"]["tool_surface"];
            match defect {
                "missing" => {
                    bad["provenance"]["agent"]
                        .as_object_mut()
                        .unwrap()
                        .remove("tool_surface");
                }
                "unknown" => s["unknown"] = json!(true),
                "revision" => s["revision"] = json!(2),
                "basis" => s["basis"] = json!("observed"),
                "restriction" => s["restrictions"][0] = json!("made up"),
                "residual" => s["residuals"] = json!([]),
                "duplicate-item" => {
                    let a = s["restrictions"].as_array_mut().unwrap();
                    a.push(a[0].clone());
                }
                "wrong-model" => {
                    bad["provenance"]["agent"]["model"]["value"] = json!("unsupported")
                }
                _ => s["profile"] = json!("unknown"),
            }
            assert!(
                results::read(&serde_json::to_vec(&bad).unwrap()).is_err(),
                "{defect}"
            );
        }
        let mut duplicate = String::from_utf8(bytes.clone()).unwrap();
        duplicate = duplicate.replacen("\"revision\":1", "\"revision\":1,\"revision\":1", 1);
        assert!(results::read(duplicate.as_bytes()).is_err());
        let root = runner::private_tempdir("surface-proof-").unwrap();
        artifacts::retain_trial(root.path(), &row, None, None, None).unwrap();
        assert_eq!(
            artifacts::trial(&root.path().join(&row.trial_id))
                .unwrap()
                .row,
            row
        );
        rows.push(row);
    }
    let report = report::report(&rows);
    assert_eq!(report["groups"].as_array().unwrap().len(), 1);
    assert_eq!(
        report["groups"][0]["tool_surfaces"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(report["groups"][0]["attempts"], 3);
    assert_eq!(report["groups"][0]["harness_errors"], 3);
    assert_eq!(report["groups"][0]["success_rate"], Value::Null);
    assert!(
        report["tool_surface_note"]
            .as_str()
            .unwrap()
            .contains("asymmetric")
    );
    for (req, expected) in [
        (
            runner::TrialRequest {
                task: Some("signup".into()),
                agent: Some("oracle".into()),
                ..Default::default()
            },
            ToolSurface::BuiltinNotApplicable,
        ),
        (
            runner::TrialRequest {
                task: Some("signup".into()),
                agent: Some("claude-opus".into()),
                argv: vec!["/bin/true".into()],
                ..Default::default()
            },
            ToolSurface::ExternalUnknown,
        ),
        (runner::TrialRequest::default(), ToolSurface::InvalidRequest),
    ] {
        let row = runner::refused_row(&req, &runner::new_trial_id());
        assert_eq!(row.provenance.agent.tool_surface, expected);
        assert!(results::read(&serde_json::to_vec(&row).unwrap()).is_ok());
    }
    for declaration in [
        r#"[{"label":"oracle","argv":[],"wrapper_profile":"claude_2_1_310"}]"#,
        r#"[{"label":"external","argv":["/bin/true"],"model":"gpt-6.1-sol","wrapper_profile":"claude_2_1_310"}]"#,
    ] {
        assert!(report::parse_agents(declaration).is_err());
    }
}

#[test]
fn claude_explicit_allowance_matches_real_swarmail_tools_list() {
    let _scope = common::trial_scope();
    let c = Case::new("claude");
    let script = c.root.path().join("standin");
    let mut body = std::fs::read_to_string(&script).unwrap();
    body.push_str(r#"
import urllib.request
url = config['mcpServers']['swarmail']['url']
def rpc(method, params):
    request=urllib.request.Request(url,data=json.dumps({'jsonrpc':'2.0','id':1,'method':method,'params':params}).encode(),headers={'Content-Type':'application/json'})
    with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(request) as response: return json.load(response)['result']
rpc('initialize',{'protocolVersion':'2025-03-26','capabilities':{},'clientInfo':{'name':'offline-parity','version':'1'}})
names=sorted(t['name'] for t in rpc('tools/list',{})['tools'])
result['server_tools']=names
pathlib.Path(CAPTURE).write_text(json.dumps(result))
"#);
    std::fs::write(script, body).unwrap();
    let out = common::cli()
        .args([
            "trial",
            "--task",
            "signup",
            "--agent",
            "parity",
            "--agent-model",
            "claude-opus-5-5",
            "--wrapper-profile",
            "claude_2_1_310",
            "--",
            common::exe(),
            "agent-claude",
            "--model",
            "claude-opus-5-5",
            "--config",
        ])
        .arg(&c.manifest)
        .output()
        .unwrap();
    let row = common::one_row(&out);
    assert_eq!(row.agent_exit_status, Some(0));
    let captured: Value = serde_json::from_slice(&std::fs::read(c.capture).unwrap()).unwrap();
    let mut expected = wrappers::SWARMAIL_TOOLS.to_vec();
    expected.sort();
    assert_eq!(captured["server_tools"], json!(expected));
}

#[test]
fn fresh_controls_authorize_the_six_selected_standin_cells_and_a_failure_report() {
    use swarmail_evals::{artifacts, baseline, provenance::*, report, tasks::Outcome};
    let _scope = common::trial_scope();
    let owner = runner::private_tempdir("baseline-launch-proof-").unwrap();
    let claude = Case::new("claude");
    let codex = Case::new("codex");
    let dsh = Case::new("dsh");
    let mut families = json!({});
    for (family, case) in [("claude", &claude), ("codex", &codex), ("dsh", &dsh)] {
        let manifest: Value =
            serde_json::from_slice(&std::fs::read(&case.manifest).unwrap()).unwrap();
        families[family] = manifest["families"][family].clone();
    }
    let manifest = owner.path().join("selected.json");
    private(
        &manifest,
        json!({"version":1,"families":families})
            .to_string()
            .as_bytes(),
    );
    let mut plan = baseline::Plan::new(owner.path());
    // Exercise the same owners on one catalogue task, not a different paid
    // plan in the product. The actual dry-run independently pins 32/480.
    plan.tasks = vec!["signup".into()];
    plan.control_rows = 2;
    plan.paid_repetitions = 1;
    plan.paid_rows = 6;
    let agents = owner.path().join("controls-agents.json");
    private(&agents, &serde_json::to_vec(&plan.control_agents).unwrap());
    let retained = owner.path().join("controls");
    let out = common::cli()
        .args([
            "matrix",
            "--tasks",
            "signup",
            "--trials",
            "1",
            "--deadline-ms",
            "600000",
            "--agents",
        ])
        .arg(&agents)
        .arg("--artifacts-dir")
        .arg(&retained)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let controls = baseline::rows(&out.stdout).unwrap();
    let matrix_root = std::fs::read_dir(&retained)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let matrix: artifacts::MatrixPlan = decode(
        &artifacts::read_file(&matrix_root, "matrix-plan.json", artifacts::PLAN_LIMIT).unwrap(),
    )
    .unwrap();
    let h = controls[0].provenance.harness.clone();
    let p = &controls[0].provenance.target;
    let target = ExecutableIdentity {
        executable_sha256: p.executable_sha256.clone(),
        build_commit: p.build_commit.clone(),
        source_dirty: p.source_dirty.clone(),
    };
    baseline::validate_controls(&controls, &matrix, &plan, 1, &h, &target).unwrap();
    assert_eq!(artifacts::matrix(&matrix_root).unwrap().len(), 2);
    assert!(!claude.capture.exists() && !codex.capture.exists() && !dsh.capture.exists());
    let effective = plan
        .effective_agents(Path::new(common::exe()), &manifest)
        .unwrap();
    let selected = owner.path().join("selected-agents.json");
    private(&selected, &serde_json::to_vec(&effective).unwrap());
    let retained = owner.path().join("paid");
    let out = common::cli()
        .args([
            "matrix",
            "--tasks",
            "signup",
            "--trials",
            "1",
            "--deadline-ms",
            "600000",
            "--agents",
        ])
        .arg(&selected)
        .arg("--artifacts-dir")
        .arg(&retained)
        .output()
        .unwrap();
    let paid = baseline::rows(&out.stdout).unwrap();
    assert_eq!(paid.len(), 6);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        paid.iter()
            .all(|r| r.outcome == Outcome::Fail && r.agent_exit_status == Some(0))
    );
    let root = std::fs::read_dir(retained)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let matrix: artifacts::MatrixPlan =
        decode(&artifacts::read_file(&root, "matrix-plan.json", artifacts::PLAN_LIMIT).unwrap())
            .unwrap();
    baseline::validate_accounting(&paid, &matrix, &effective, &plan.tasks, 1, &h, &target).unwrap();
    let replay = artifacts::matrix(&root).unwrap();
    assert!(
        replay
            .iter()
            .zip(&paid)
            .all(|(a, b)| a.original_result == *b)
    );
    let report = report::report(&paid);
    assert_eq!(report["groups"].as_array().unwrap().len(), 6);
    assert!(
        report["tool_surface_note"]
            .as_str()
            .unwrap()
            .contains("asymmetric")
    );
    assert!(claude.capture.exists() && codex.capture.exists() && dsh.capture.exists());
    assert!(!String::from_utf8_lossy(&out.stdout).contains(CANARY));
    assert!(!report.to_string().contains(CANARY));
}

#[test]
fn closed_private_records_refuse_semantic_credential_and_selection_errors_before_staging() {
    for (family, model, defects) in [
        (
            "claude",
            "claude-opus-5-5",
            vec![
                "empty-token",
                "nul-token",
                "scopes",
                "expiry",
                "negative-expiry",
                "extra-refresh",
            ],
        ),
        (
            "codex",
            "gpt-6.1-sol",
            vec![
                "mode",
                "api-key",
                "timestamp",
                "id-token",
                "access-token",
                "refresh-token",
                "account-id",
                "extra-token",
            ],
        ),
        (
            "dsh",
            "dashscope/glm-5.3",
            vec!["empty-key", "empty-other-key", "nul-key", "wrong-type"],
        ),
    ] {
        for defect in defects {
            let c = Case::new(family);
            let path = c.root.path().join("selected private.json");
            let mut record: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            match (family, defect) {
                ("claude", "empty-token") => record["claudeAiOauth"]["accessToken"] = json!(""),
                ("claude", "nul-token") => {
                    record["claudeAiOauth"]["accessToken"] = json!("invalid\0token")
                }
                ("claude", "scopes") => {
                    record["claudeAiOauth"]["scopes"] = json!(["user:inference", "user:profile"])
                }
                ("claude", "expiry") => {
                    record["claudeAiOauth"]["expiresAt"] = json!(9007199254740992u64)
                }
                ("claude", "negative-expiry") => record["claudeAiOauth"]["expiresAt"] = json!(-1),
                ("claude", _) => record["claudeAiOauth"]["refreshToken"] = json!(CANARY),
                ("codex", "mode") => record["auth_mode"] = json!("apikey"),
                ("codex", "api-key") => record["OPENAI_API_KEY"] = json!(CANARY),
                ("codex", "timestamp") => record["last_refresh"] = json!("not-a-time"),
                ("codex", "id-token") => record["tokens"]["id_token"] = json!(""),
                ("codex", "access-token") => record["tokens"]["access_token"] = json!(""),
                ("codex", "refresh-token") => record["tokens"]["refresh_token"] = json!(""),
                ("codex", "account-id") => record["tokens"]["account_id"] = json!(""),
                ("codex", _) => record["tokens"]["unknown"] = json!(CANARY),
                (_, "empty-key") => record["DASHSCOPE_API_KEY"] = json!(""),
                (_, "empty-other-key") => record["SPARK_API_KEY"] = json!(""),
                (_, "nul-key") => record["DASHSCOPE_API_KEY"] = json!("invalid\0key"),
                _ => record["DASHSCOPE_API_KEY"] = json!(false),
            }
            let before = record.to_string();
            std::fs::write(&path, &before).unwrap();
            let out = c.command(family, model).output().unwrap();
            assert_eq!(out.status.code(), Some(2), "{family} {defect}");
            assert!(out.stdout.is_empty());
            assert!(!c.capture.exists());
            assert!(std::fs::read_dir(&c.home).unwrap().next().is_none());
            assert_eq!(std::fs::read(&path).unwrap(), before.as_bytes());
            assert!(!String::from_utf8_lossy(&out.stderr).contains(CANARY));
        }
    }
    for defect in [
        "version",
        "family",
        "extra",
        "relative-executable",
        "relative-credential",
    ] {
        let c = Case::new("claude");
        let mut record: Value =
            serde_json::from_slice(&std::fs::read(&c.manifest).unwrap()).unwrap();
        match defect {
            "version" => record["version"] = json!(2),
            "family" => {
                record["families"].as_object_mut().unwrap().remove("dsh");
            }
            "extra" => record["families"]["claude"]["env"] = json!({"secret":CANARY}),
            "relative-executable" => record["families"]["claude"]["executable"] = json!("relative"),
            _ => record["families"]["claude"]["credential_file"] = json!("relative"),
        }
        std::fs::write(&c.manifest, record.to_string()).unwrap();
        let out = c.command("claude", "claude-opus-5-5").output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(!c.capture.exists());
        assert!(std::fs::read_dir(c.home).unwrap().next().is_none());
        assert!(!String::from_utf8_lossy(&out.stderr).contains(CANARY));
    }
}

/// Rewrite a case's selection as the paid version 2, pinning its stand-in.
fn paid_selection(c: &Case, family: &str, sha256: &str) {
    let v1: Value = serde_json::from_slice(&std::fs::read(&c.manifest).unwrap()).unwrap();
    let selected = &v1["families"][family];
    let profile = match family {
        "claude" => swarmail_evals::provenance::WrapperProfile::Claude2_1_329,
        "codex" => swarmail_evals::provenance::WrapperProfile::Codex0_172_0,
        _ => swarmail_evals::provenance::WrapperProfile::Dsh0_2_2Rc1,
    };
    let mut v2 = json!({"version":2,"families":{family:{
        "executable": native_standin(c),
        "credential_file": selected["credential_file"],
        "profile": profile,
        "cli_version": profile.cli_version(),
        "cli_sha256": sha256,
        "auth_shape": wrappers::auth_shape(family),
    }}});
    // dsh runs as an interpreted package (accepted 0137's 2026-11-23
    // amendment): the stand-in is its node runtime, given the entry first.
    if family == "dsh" {
        let pin = dsh_pin(c);
        v2["families"]["dsh"]["executable"] = json!(pin.entry_path());
        v2["families"]["dsh"]["cli_sha256"] = json!(pin.identity());
        v2["families"]["dsh"]["interpreted"] = json!(pin);
    }
    std::fs::remove_file(&c.manifest).unwrap();
    private(&c.manifest, v2.to_string().as_bytes());
}
/// The dsh package a paid selection pins with the native stand-in as its
/// runtime: an entry file and its manifest.
fn dsh_pin(c: &Case) -> swarmail_evals::interpreted::Pin {
    use std::os::unix::fs::PermissionsExt as _;
    let root = c.root.path().join("dsh-package");
    if !root.exists() {
        std::fs::create_dir_all(root.join("bin")).unwrap();
        for dir in [root.clone(), root.join("bin")] {
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        std::fs::write(root.join("bin/dsh.js"), "// dsh entry\n").unwrap();
        std::fs::set_permissions(
            root.join("bin/dsh.js"),
            std::fs::Permissions::from_mode(0o644),
        )
        .unwrap();
    }
    swarmail_evals::interpreted::pin(&native_standin(c), "v22.11.0", &root, "bin/dsh.js").unwrap()
}
/// The native stand-in a paid selection pins (a pinned CLI must be a native
/// image), forwarding to the case's capturing Python stand-in. This proves
/// the launch boundary (pin recheck, projection, validity), not CLI
/// identity: a forwarder's pin covers only the forwarder.
fn native_standin(c: &Case) -> PathBuf {
    let native = c.root.path().join("standin-native");
    if !native.exists() {
        let script = std::fs::read(c.root.path().join("standin")).unwrap();
        common::paid::install_native(&native, &script);
    }
    native
}
fn replace_private(path: &Path, bytes: &[u8]) {
    std::fs::remove_file(path).unwrap();
    private(path, bytes);
}

/// Hold 1 on a73ac17a, on every platform: with neither the coordinator's
/// grant nor the recipe's read-only binds, a direct paid launch refuses
/// before any credential is read or HOME written. Nothing here needs the
/// grant or /proc, so macOS runs it too.
#[test]
fn a_bare_paid_launch_refuses_unbound_on_every_platform() {
    for (family, model) in [
        ("claude", "claude-opus-5-5"),
        ("dsh", "spark-glm/GLM-5.3-Flash-EXL3"),
    ] {
        let c = Case::new(family);
        let script = native_standin(&c);
        paid_selection(
            &c,
            family,
            &swarmail_evals::identity::file_hash(&script).unwrap(),
        );
        let out = c.command(family, model).output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{err}");
        // Claude's and codex's read-only recipe auth awaits an operator
        // ruling; dsh's selection lies outside any recipe HOME here.
        let unbound = if family == "dsh" {
            "paid_unbound: recipe_bind_home_unknown"
        } else {
            "paid_unbound: recipe_auth_unruled"
        };
        assert!(err.contains(unbound), "{err}");
        assert!(!err.contains(CANARY));
        assert!(!c.capture.exists());
        assert!(std::fs::read_dir(&c.home).unwrap().next().is_none());
    }
}

/// The wrapper's wiring of the declared inventory (the panel's low on
/// c93e3931): a dsh selection under a source HOME's
/// `.config/swarmail-evals` makes the real wrapper resolve all thirteen
/// read-only entries against that HOME. With one declared source (`~/.volta`)
/// absent it refuses `recipe_bind_missing`; once every source exists, the
/// host's own writable mounts refuse `recipe_bind_writable` instead. Both
/// before any credential read or HOME write. The mount table is /proc's.
/// An empty inventory turns the first refusal into `recipe_bind_writable`.
/// A host lacking a DNS input skips it, except on GitHub's runners
/// (`GITHUB_ACTIONS=true`), where it fails.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "bind ownership is read from /proc (Linux)"
)]
#[test]
fn a_recipe_selection_reproves_every_declared_home_source() {
    // A host without every DNS input refuses on that input first, which
    // would hide the HOME inventory: the proof needs a host that has them
    // (CI's runners and the operator's host do; a bare sandbox may not).
    // On GitHub's runners (`GITHUB_ACTIONS=true`, which they alone set; a
    // delivery seat sets `CI` too) a missing input fails instead, so the
    // proof never passes there by skipping (the panel's low on 9f28d4e8).
    let missing: Vec<_> = swarmail_evals::binds::DNS
        .iter()
        .filter(|p| !Path::new(p).exists())
        .collect();
    if !missing.is_empty() {
        assert!(
            std::env::var("GITHUB_ACTIONS").as_deref() != Ok("true"),
            "GitHub's runner must execute this proof, but it lacks {missing:?}"
        );
        eprintln!("skipped: this host lacks the DNS inputs {missing:?}");
        return;
    }
    let mut c = Case::new("dsh");
    let script = native_standin(&c);
    paid_selection(
        &c,
        "dsh",
        &swarmail_evals::identity::file_hash(&script).unwrap(),
    );
    let source = c.root.path().join("source-home");
    for d in [
        "",
        ".config",
        ".config/swarmail-evals",
        ".local",
        ".local/share",
        ".local/share/brokkr-0.17.0",
        ".local/share/claude",
        ".local/bin",
        ".claude",
        ".codex",
        ".dsh",
        ".dsh/profiles",
    ] {
        dir(&source.join(d));
    }
    private(&source.join(".claude.json"), b"{}");
    private(&source.join(".dsh/spark.env"), b"");
    let selection = source.join(".config/swarmail-evals/selection.json");
    private(&selection, &std::fs::read(&c.manifest).unwrap());
    c.manifest = selection;
    let launch = |want: &str| {
        let out = c
            .command("dsh", "spark-glm/GLM-5.3-Flash-EXL3")
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{err}");
        assert!(
            err.contains(&format!("paid_unbound: {want}")),
            "{want}: {err}"
        );
        assert!(!err.contains(CANARY));
        assert!(!c.capture.exists());
        assert!(std::fs::read_dir(&c.home).unwrap().next().is_none());
    };
    launch("recipe_bind_missing");
    dir(&source.join(".volta"));
    launch("recipe_bind_writable");
}

/// Proposed 0137 at the launch boundary: a version-2 selection recheck the
/// pinned bytes immediately before exec, projects only the selected dsh
/// route's attested key, and refuses an expired login or an absent family
/// without launching; version 1 callers are unchanged (tests above). Every
/// launch here goes through the coordinator's grant, which is Linux's; the
/// portable refusal of a bare launch is the test above.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "bind ownership is read from /proc (Linux)"
)]
#[test]
fn paid_selection_rechecks_the_pin_and_validity_before_exec() {
    let refused = |c: &Case, extra: &[String], family: &str, model: &str, code: &str| {
        let _ = std::fs::remove_file(&c.capture);
        // Each launch needs a fresh HOME; the previous one staged into it.
        for entry in std::fs::read_dir(&c.home).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                std::fs::remove_dir_all(&path).unwrap();
            } else {
                std::fs::remove_file(&path).unwrap();
            }
        }
        // Every launch here asks the coordinator's grant stand-in: a bare
        // paid launch is the recipe route, refused below.
        let (mut cmd, grant) = bound(c, family, model);
        let grant = match extra {
            [flag, value] if *flag == swarmail_evals::runner::PAID_LAUNCH_ARG => {
                cmd = c.command(family, model);
                cmd.args(extra);
                value.clone()
            }
            _ => grant,
        };
        let out = nested::granted(&cmd, 1, &grant).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{code}: {out:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains(code), "{code}: {err}");
        assert!(!err.contains(CANARY));
        assert!(!c.capture.exists(), "{code}: no CLI launch");
    };
    for (family, model) in [
        ("claude", "claude-opus-5-5"),
        ("dsh", "dashscope/glm-5.3"),
        ("dsh", "spark-glm/GLM-5.3-Flash-EXL3"),
    ] {
        let c = Case::new(family);
        let script = native_standin(&c);
        let credential = c.root.path().join("selected private.json");
        let future = 4_102_444_800u64; // 2100-01-01
        if family == "dsh" {
            replace_private(
                &credential,
                json!({"DASHSCOPE_API_KEY":{"key":CANARY,"valid_through":future},"SPARK_API_KEY":{"key":"SYNTHETIC-SPARK-CANARY","valid_through":future}})
                    .to_string()
                    .as_bytes(),
            );
        }
        paid_selection(
            &c,
            family,
            &swarmail_evals::identity::file_hash(&script).unwrap(),
        );
        let (cmd, grant) = bound(&c, family, model);
        let out = nested::granted(&cmd, 1, &grant).output().unwrap();
        assert!(out.status.success(), "{family} {model}: {out:?}");
        assert!(c.capture.exists());
        // The pinned runtime ran the pinned entry directly, no shim between.
        if family == "dsh" {
            let seen: Value = serde_json::from_slice(&std::fs::read(&c.capture).unwrap()).unwrap();
            assert_eq!(seen["argv"][0], json!(dsh_pin(&c).entry_path()));
            assert_eq!(seen["argv"][1], "--profile");
        }
        // The selected route's key alone reached the CLI (the stand-in checks
        // the projection); an expired attestation refuses before exec.
        if family == "dsh" {
            let route = if model.starts_with("dashscope") {
                json!({"DASHSCOPE_API_KEY":{"key":CANARY,"valid_through":1},"SPARK_API_KEY":{"key":"SYNTHETIC-SPARK-CANARY","valid_through":future}})
            } else {
                json!({"DASHSCOPE_API_KEY":{"key":CANARY,"valid_through":future},"SPARK_API_KEY":{"key":"SYNTHETIC-SPARK-CANARY","valid_through":1}})
            };
            replace_private(&credential, route.to_string().as_bytes());
            refused(&c, &[], family, model, "private_credential_expired");
        }
        // A coordinator's run binding wins over the mutable selection: a
        // selection re-pinned since the manifest refuses, a login valid less
        // long than the chunk was admitted for refuses, and half a binding
        // refuses.
        if family == "claude" {
            let pin = swarmail_evals::identity::file_hash(&script).unwrap();
            let flag = swarmail_evals::runner::PAID_LAUNCH_ARG.to_string();
            let bound = |s: &str, t: u64| [flag.clone(), format!("{s}:{t}")];
            refused(
                &c,
                &bound(&"1".repeat(64), 0),
                family,
                model,
                "wrapper_contract_drift",
            );
            refused(
                &c,
                &bound(&pin, future),
                family,
                model,
                "private_credential_margin",
            );
            refused(
                &c,
                &[flag.clone(), pin.clone()],
                family,
                model,
                "wrapper_paid_binding_invalid",
            );
            refused(
                &c,
                &[flag.clone(), format!("{pin}:soon")],
                family,
                model,
                "wrapper_paid_binding_invalid",
            );
            refused(
                &c,
                &bound("not-a-digest", 0),
                family,
                model,
                "wrapper_paid_binding_invalid",
            );
            // Valid for the bounded exchange, not through the current second
            // alone: the coordinator reads its clock again on the request.
            let [flag, binding] = bound(&pin, launch_horizon());
            let mut cmd = c.command(family, model);
            cmd.args([&flag, &binding]);
            let mut cmd = nested::granted(&cmd, 1, &binding);
            for entry in std::fs::read_dir(&c.home).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    std::fs::remove_dir_all(&path).unwrap();
                } else {
                    std::fs::remove_file(&path).unwrap();
                }
            }
            let _ = std::fs::remove_file(&c.capture);
            let out = cmd.output().unwrap();
            assert!(out.status.success(), "bound launch: {out:?}");
        }
        // A CLI replaced after preflight never runs under the pinned identity.
        if family == "dsh" {
            // An interpreted package changed since preflight refuses at exec.
            let entry = dsh_pin(&c).entry_path();
            paid_selection(&c, family, "");
            std::fs::write(&entry, "// replaced\n").unwrap();
            refused(&c, &[], family, model, "wrapper_cli_package_file_changed");
            std::fs::write(&entry, "// dsh entry\n").unwrap();
        } else {
            paid_selection(&c, family, &"0".repeat(64));
            refused(&c, &[], family, model, "wrapper_cli_digest_mismatch");
        }
        // A family the paid selection does not name has no contract.
        let other = if family == "claude" {
            "codex"
        } else {
            "claude"
        };
        let other_model = if other == "codex" {
            "gpt-6-luna"
        } else {
            "claude-opus-5-5"
        };
        refused(&c, &[], other, other_model, "wrapper_contract_missing");
    }
    // Codex: an access token whose exp has passed refuses before exec.
    let c = Case::new("codex");
    let credential = c.root.path().join("selected private.json");
    use base64::Engine as _;
    let e = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    // Synthetic equipment (its signature is the canary), so the seam lets
    // it through to the expiry check it is here to prove.
    let stale = format!(
        "{}.{}.{}",
        e.encode("{}"),
        e.encode(r#"{"exp":1}"#),
        e.encode(CANARY)
    );
    replace_private(
        &credential,
        json!({"auth_mode":"chatgpt","OPENAI_API_KEY":null,"tokens":{"id_token":CANARY,"access_token":stale,"refresh_token":"r","account_id":"a"},"last_refresh":"2026-11-22T00:00:00Z"})
            .to_string()
            .as_bytes(),
    );
    let script = native_standin(&c);
    paid_selection(
        &c,
        "codex",
        &swarmail_evals::identity::file_hash(&script).unwrap(),
    );
    refused(&c, &[], "codex", "gpt-6-luna", "private_credential_expired");
}
/// A direct paid launch with the coordinator's binding for the current
/// selection, valid from now for an hour: the command and the grant it asks
/// for, one string for both.
fn bound(c: &Case, family: &str, model: &str) -> (std::process::Command, String) {
    let sha = swarmail_evals::wrappers::contract_identity(&c.manifest, family, false)
        .unwrap_or_else(|_| "0".repeat(64));
    let grant = format!("{sha}:{}", launch_horizon());
    let mut cmd = c.command(family, model);
    cmd.arg(swarmail_evals::runner::PAID_LAUNCH_ARG).arg(&grant);
    (cmd, grant)
}
/// The last second an intended-valid binding is admitted: an hour past the
/// epoch it is built at, far beyond the bounded child exchange, and inside
/// every positive fixture's login (claude's ends in 2033, dsh's in 2100).
/// A binding through the current second alone expired whenever a second
/// ticked between building it and the coordinator's answer (`grant::answer`
/// reads its own clock), which refused a valid request as
/// `paid_grant_refused` on a loaded host.
fn launch_horizon() -> u64 {
    common::paid::now() + common::paid::HOUR
}
#[path = "mount_proof.rs"]
mod mount_proof;
#[path = "nested.rs"]
mod nested;
#[path = "real_driver.rs"]
mod real_driver;
#[path = "release_seam.rs"]
mod release_seam;
#[path = "retained.rs"]
mod retained;
#[path = "transcripts.rs"]
mod transcripts;
