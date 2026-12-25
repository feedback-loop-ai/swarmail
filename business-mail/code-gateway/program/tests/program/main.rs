//! The program as it runs: a real Swarmail behind it, real grants, and HTTP before it.
//! `SWARMAIL_BIN` names a built `swarmail`.

#[cfg(target_os = "linux")]
mod confined;
mod pressure;
mod setup;

use std::fs;
use std::io::Write;
use std::net::{Shutdown, TcpStream};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use code_gateway_contract::AuthorityWorld;
use code_gateway_core::{Connection, MailboxName};
use code_gateway_testkit::grants::{Party, World, connection, terms};
use code_gateway_testkit::swarmail::until;
use serde_json::{Value, json};
use setup::{Gateway, write_private};
use setup::{Setup, configuration, directory, headers, program, send, setup, setup_with, token};

const REFUSED: &str = r#"{"outcome":"refused"}"#;
const BAD_REQUEST: &str = r#"{"outcome":"bad_request"}"#;
const UNAVAILABLE: &str = r#"{"outcome":"unavailable"}"#;
const ENDED: &str = r#"{"outcome":"ended"}"#;

fn permitted(world: &World, mailbox: &str, uses: u32) -> Connection {
    world.permitted(&MailboxName::parse(mailbox).expect("a name"), uses)
}

fn alpha(world: &World, uses: u32) -> Connection {
    permitted(world, "alpha", uses)
}

fn code(message: &str, code: &str) -> String {
    json!({"outcome": "code", "message": message, "code": code}).to_string()
}

/// Runs `then` once a wait has had the time to open. A wait that opens late still gets its message
/// or its revocation by the rules that the core's own tests check, so no result depends on this.
fn during<T: Send + std::fmt::Debug>(wait: impl FnOnce() -> T + Send, then: impl FnOnce()) -> T {
    thread::scope(|scope| {
        let waiting = scope.spawn(wait);
        thread::sleep(Duration::from_millis(700));
        if waiting.is_finished() {
            let answer = waiting.join().expect("an answer");
            panic!("the wait was answered at once: {answer:?}");
        }
        then();
        waiting.join().expect("an answer")
    })
}

#[test]
fn a_read_gives_the_message_and_its_code_and_nothing_else() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let id = swarmail.seed("alpha", "Your code is 493817.");
    let by = alpha(&world, 2);
    let reply = gateway.read(&by, "alpha", id.as_str());
    assert_eq!(
        (reply.status, reply.body),
        (200, code(id.as_str(), "493817"))
    );
    let mut names: Vec<_> = reply
        .head
        .lines()
        .skip(1)
        .filter_map(|line| line.split(':').next())
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "cache-control",
            "connection",
            "content-length",
            "content-type"
        ]
    );
    let arguments = json!({"mailbox": "alpha", "message": id.as_str()});
    assert_eq!(
        gateway.tool(&by, "read_code", &arguments),
        code(id.as_str(), "493817")
    );
    assert_eq!(world.records(), 2);
    // Both interfaces used the one permission.
    assert_eq!(gateway.read(&by, "alpha", id.as_str()).body, REFUSED);
}

#[test]
fn every_refusal_is_the_same_on_both_interfaces() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let good = swarmail.seed("alpha", "Your code is 493817.");
    let none = swarmail.seed("alpha", "Hello.");
    let several = swarmail.seed("alpha", "Your code is 4938. Your code is 1122.");
    let elsewhere = swarmail.seed("bravo", "Your code is 493817.");
    let unknown = "00000000-0000-7000-8000-ffffffffffff";
    let by = alpha(&world, 100);
    let root = world.root(&terms("alpha", 50));
    let widened = connection(Party::Helper, &world.child(&root, &terms("*", 1)));
    let used = alpha(&world, 1);
    assert_eq!(gateway.read(&used, "alpha", good.as_str()).status, 200);
    let revoked = alpha(&world, 7);
    world.revoke(&revoked);
    let mut nothing = by.clone();
    nothing.permission.clear();
    let mut borrowed = by.clone();
    borrowed.caller = Party::Helper.name().into();
    let mut replies = Vec::new();
    for (case, by, message) in [
        ("no code", &by, none.as_str()),
        ("several codes", &by, several.as_str()),
        ("a message of another mailbox", &by, elsewhere.as_str()),
        ("an unknown message", &by, unknown),
        ("a widened permission", &widened, good.as_str()),
        ("a used-up permission", &used, good.as_str()),
        ("a revoked permission", &revoked, good.as_str()),
        ("a changed permission", &world.unverified(), good.as_str()),
        ("no permission", &nothing, good.as_str()),
        ("the permission of another caller", &borrowed, good.as_str()),
    ] {
        let before = world.records();
        let reply = gateway.read(by, "alpha", message);
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (403, REFUSED),
            "{case}"
        );
        replies.push(reply);
        let arguments = json!({"mailbox": "alpha", "message": message});
        assert_eq!(gateway.tool(by, "read_code", &arguments), REFUSED, "{case}");
        assert_eq!(world.records(), before + 2, "{case}");
    }
    replies.dedup();
    assert_eq!(
        replies.len(),
        1,
        "a refusal differs in its headers: {replies:?}"
    );
}

#[test]
fn a_request_without_an_accepted_form_is_judged_by_nobody() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let id = swarmail.seed("alpha", "Your code is 493817.");
    let (by, id) = (alpha(&world, 9), id.as_str());
    for path in [
        format!("/v1/mailboxes/Alpha/messages/{id}/code"),
        format!("/v1/mailboxes/%61lpha%2F/messages/{id}/code"),
        format!("/v1/mailboxes/%ff/messages/{id}/code"),
        "/v1/mailboxes/alpha/messages/1/code".into(),
    ] {
        let reply = gateway.rest(&by, "GET", &path);
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (400, BAD_REQUEST),
            "{path}"
        );
    }
    for terms in [
        "",
        "?timeout_seconds=0",
        "?timeout_seconds=61",
        "?timeout_seconds=-1",
        "?timeout_seconds=1&x=1",
    ] {
        let reply = gateway.rest(&by, "POST", &format!("/v1/mailboxes/alpha/wait{terms}"));
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (400, BAD_REQUEST),
            "{terms}"
        );
    }
    for (tool, arguments) in [
        ("read_code", json!({"mailbox": "alpha"})),
        ("read_code", json!({"mailbox": "Alpha", "message": id})),
        (
            "read_code",
            json!({"mailbox": "alpha", "message": id, "permission": "x"}),
        ),
        ("read_code", json!(null)),
        (
            "wait_for_code",
            json!({"mailbox": "alpha", "timeout_seconds": 0}),
        ),
        (
            "wait_for_code",
            json!({"mailbox": "alpha", "timeout_seconds": "9"}),
        ),
    ] {
        assert_eq!(
            gateway.tool(&by, tool, &arguments),
            BAD_REQUEST,
            "{tool} {arguments}"
        );
    }
    // A list of the values, or a member that is there twice.
    let object = format!(r#"{{"mailbox":"alpha","message":"{id}"}}"#);
    let list = format!(r#"["alpha","{id}"]"#);
    let twice = format!(r#"{{"mailbox":"bravo","mailbox":"alpha","message":"{id}"}}"#);
    for arguments in [&list, &twice] {
        let params = format!(r#"{{"name":"read_code","arguments":{arguments}}}"#);
        let call = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{params}}}"#);
        let reply = gateway.rpc(&by, &call).body;
        assert!(reply.contains("bad_request"), "{arguments}: {reply}");
    }
    let params = format!(r#"{{"name":"read_code","arguments":{object}}}"#);
    for call in [
        format!(r#"["2.0",1,"tools/call",{params}]"#),
        format!(r#"{{"jsonrpc":"2.0","id":1,"id":2,"method":"tools/call","params":{params}}}"#),
    ] {
        let reply = gateway.rpc(&by, &call).body;
        assert!(reply.contains("-32600"), "{call}: {reply}");
    }
    assert_eq!(world.records(), 0);
}

#[test]
fn only_a_known_token_is_a_caller() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let id = swarmail.seed("alpha", "Your code is 493817.");
    let by = alpha(&world, 9);
    let path = format!("/v1/mailboxes/alpha/messages/{}/code", id.as_str());
    let permission = format!("handfest-permission: {}\r\n", by.permission);
    let bearer = |token: &str| format!("authorization: Bearer {token}\r\n");
    let good = token("agent");
    for (status, authorization) in [
        (200, bearer(&good)),
        (401, String::new()),
        (401, bearer("")),
        (401, bearer(&good[1..])),
        (401, bearer(&(good.clone() + "x"))),
        (401, bearer(&good.replace("agent", "agenT"))),
        (401, format!("authorization: Basic {good}\r\n")),
        (401, bearer(&good) + &bearer(&good)),
        (403, bearer(&good) + "origin: http://127.0.0.1\r\n"),
    ] {
        let headers = authorization.clone() + &permission;
        for (method, path, body) in [
            ("GET", path.as_str(), ""),
            (
                "POST",
                "/mcp",
                r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
            ),
        ] {
            let reply = send(gateway.address, method, path, &headers, body);
            assert_eq!(reply.status, status, "{authorization}");
            assert_eq!(reply.body.is_empty(), status != 200, "{authorization}");
        }
    }
    assert_eq!(world.records(), 1);
    // A known caller without any permission is judged like one with a bad permission.
    let reply = send(gateway.address, "GET", &path, &bearer(&good), "");
    assert_eq!((reply.status, reply.body.as_str()), (403, REFUSED));
    assert_eq!(world.records(), 2);
}

#[test]
fn there_is_a_read_and_a_wait_and_nothing_more() {
    let Setup {
        gateway,
        swarmail: _running,
        world,
    } = setup();
    let by = alpha(&world, 9);
    let ask = |method: &str, params: Value| {
        let message = json!({"jsonrpc": "2.0", "id": "a", "method": method, "params": params});
        gateway.rpc(&by, &message.to_string()).json()
    };
    let tools = ask("tools/list", json!({}));
    let tools = tools["result"]["tools"].as_array().expect("tools");
    let names: Vec<_> = tools
        .iter()
        .map(|tool| tool["name"].as_str().expect("a name"))
        .collect();
    assert_eq!(names, ["read_code", "wait_for_code"]);
    for (asked, given) in [
        ("2025-03-26", "2025-03-26"),
        ("2025-06-18", "2025-06-18"),
        ("1999-01-01", "2025-06-18"),
    ] {
        let started = ask("initialize", json!({"protocolVersion": asked}));
        assert_eq!(started["result"]["protocolVersion"], given);
        assert_eq!(started["result"]["capabilities"], json!({"tools": {}}));
    }
    assert_eq!(ask("ping", json!({}))["result"], json!({}));
    for (method, params, error) in [
        (
            "tools/call",
            json!({"name": "swarmail_get_email", "arguments": {}}),
            -32602,
        ),
        ("resources/list", json!({}), -32601),
    ] {
        assert_eq!(ask(method, params)["error"]["code"], error, "{method}");
    }
    for (text, error) in [
        ("{", -32700),
        ("[]", -32600),
        ("{}", -32600),
        (r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#, -32600),
    ] {
        assert_eq!(
            gateway.rpc(&by, text).json()["error"]["code"],
            error,
            "{text}"
        );
    }
    let noted = gateway.rpc(
        &by,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    );
    assert_eq!((noted.status, noted.body.as_str()), (202, ""));
    let long = " ".repeat(17 * 1024);
    assert_eq!(gateway.rpc(&by, &long).status, 413);
    for (method, path, status) in [
        ("GET", "/", 404),
        ("GET", "/v1/mailboxes", 404),
        ("GET", "/v1/mailboxes/alpha/messages", 404),
        ("GET", "/api/v1/feed", 404),
        ("GET", "/mcp", 405),
        ("DELETE", "/v1/mailboxes/alpha/wait?timeout_seconds=1", 405),
    ] {
        let reply = gateway.rest(&by, method, path);
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (status, ""),
            "{method} {path}"
        );
    }
    assert_eq!(world.records(), 0);
}

#[test]
fn a_wait_gets_the_code_that_arrives_and_ends_without_one() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let by = alpha(&world, 9);
    let _ = swarmail.seed("alpha", "Your code is 1111.");
    // Swarmail shows a message a moment after it took it, and until then it counts as the next.
    until("the gateway has seen the first message", || {
        gateway.wait(&by, "alpha", 1).body == ENDED
    });
    let before = world.records();
    let mut sent = None;
    let reply = during(
        || gateway.wait(&by, "alpha", 60),
        || {
            let _ = swarmail.seed("bravo", "Your code is 2222.");
            sent = Some(swarmail.seed("alpha", "Your code is 3333."));
        },
    );
    let id = sent.take().expect("sent");
    assert_eq!((reply.status, reply.body), (200, code(id.as_str(), "3333")));
    let arguments = json!({"mailbox": "alpha", "timeout_seconds": 60});
    let text = during(
        || gateway.tool(&by, "wait_for_code", &arguments),
        || sent = Some(swarmail.seed("alpha", "Your code is 4444.")),
    );
    assert_eq!(text, code(sent.expect("sent").as_str(), "4444"));
    let start = Instant::now();
    let reply = gateway.wait(&by, "alpha", 1);
    assert_eq!((reply.status, reply.body.as_str()), (200, ENDED));
    assert!(start.elapsed() >= Duration::from_secs(1));
    let arguments = json!({"mailbox": "alpha", "timeout_seconds": 1});
    assert_eq!(gateway.tool(&by, "wait_for_code", &arguments), ENDED);
    assert_eq!(world.records(), before + 2);
}

#[test]
fn a_revoked_wait_gets_nothing_and_hears_it_at_its_own_time() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let by = alpha(&world, 9);
    let start = Instant::now();
    let reply = during(
        || gateway.wait(&by, "alpha", 4),
        || {
            world.revoke(&by);
            let _ = swarmail.seed("alpha", "Your code is 3333.");
        },
    );
    assert_eq!((reply.status, reply.body.as_str()), (200, ENDED));
    assert!(start.elapsed() >= Duration::from_secs(4));
    assert_eq!(gateway.wait(&by, "alpha", 4).body, REFUSED);
}

#[test]
fn an_idle_wait_is_ended_within_the_revocation_age() {
    let Setup {
        gateway,
        swarmail: _running,
        world,
    } = setup_with(|configuration| {
        configuration["max_revocation_age_seconds"] = json!(4);
    });
    let by = alpha(&world, 9);
    during(
        || gateway.wait(&by, "alpha", 6),
        || {
            world.revoke(&by);
            let revoked = Instant::now();
            // No mail comes. The record shows that the check has ended it.
            until("the wait is ended", || world.records() == 1);
            assert!(
                revoked.elapsed() < Duration::from_secs(4),
                "{:?}",
                revoked.elapsed()
            );
        },
    );
}

#[test]
fn a_caller_who_hangs_up_makes_room() {
    let Setup {
        gateway,
        swarmail: _running,
        world,
    } = setup_with(|configuration| {
        configuration["max_waits_per_caller"] = json!(1);
    });
    let by = alpha(&world, 9);
    let path = "/v1/mailboxes/alpha/wait?timeout_seconds=60";
    let mut held = None;
    until("one caller holds the only place", || {
        let mut stream = TcpStream::connect(gateway.address).expect("the gateway listens");
        write!(
            stream,
            "POST {path} HTTP/1.1\r\nhost: x\r\n{}\r\n",
            headers(&by)
        )
        .expect("sent");
        let full = gateway.wait(&by, "alpha", 1).body == UNAVAILABLE;
        // The second request may have been the faster one. Then the first has its answer.
        stream.set_nonblocking(true).expect("set");
        let waiting = stream.peek(&mut [0]).is_err();
        held = Some(stream);
        full && waiting
    });
    let stream = held.expect("a connection");
    stream.shutdown(Shutdown::Both).expect("closed");
    until("there is room", || {
        gateway.wait(&by, "alpha", 1).body == ENDED
    });
}

#[test]
fn an_outage_is_said_and_gives_no_code() {
    let Setup {
        gateway,
        mut swarmail,
        world,
    } = setup();
    let by = alpha(&world, 9);
    let id = swarmail.seed("alpha", "Your code is 493817.");
    let id = id.as_str();
    world.set_down(true);
    let reply = gateway.read(&by, "alpha", id);
    assert_eq!((reply.status, reply.body.as_str()), (503, UNAVAILABLE));
    assert!(
        gateway.log().contains("code-gateway: ledger: "),
        "{}",
        gateway.log()
    );
    world.set_down(false);
    assert_eq!(gateway.read(&by, "alpha", id).body, code(id, "493817"));
    swarmail.stop();
    let arguments = json!({"mailbox": "alpha", "message": id});
    assert_eq!(gateway.read(&by, "alpha", id).body, UNAVAILABLE);
    assert_eq!(gateway.tool(&by, "read_code", &arguments), UNAVAILABLE);
    until("a wait says it too", || {
        gateway.wait(&by, "alpha", 1).body == UNAVAILABLE
    });
}

/// Each part of the message has a word of its own, and none of them is anywhere afterwards.
#[test]
fn nothing_of_a_message_but_its_code_leaves_the_mail_server() {
    const WORDS: [&str; 9] = [
        "zqsender",
        "zqreplyto",
        "zqsubject",
        "zqheader",
        "zqtext",
        "zqhtml",
        "zqlink",
        "zqfile",
        "zqcontent",
    ];
    let Setup {
        mut gateway,
        swarmail,
        world,
    } = setup();
    let by = permitted(&world, "default", 9);
    let message = "From: zqsender <zqsender@example.net>\nReply-To: zqreplyto@example.net\n\
        Subject: zqsubject Your code is 773355\nX-Note: zqheader\nMIME-Version: 1.0\n\
        Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/plain\n\n\
        zqtext Your code is 773355.\n--b\nContent-Type: text/html\n\n\
        <p>zqhtml Your code is 773355. <a href=\"https://example.net/zqlink\">go</a></p>\n--b\n\
        Content-Type: text/plain; name=zqfile.txt\n\
        Content-Disposition: attachment; filename=zqfile.txt\n\nzqcontent\n--b--";
    let reply = during(
        || gateway.wait(&by, "default", 60),
        || swarmail.send("alpha@example.org", message),
    );
    let id = reply.json()["message"]
        .as_str()
        .expect("a message")
        .to_string();
    assert_eq!(reply.body, code(&id, "773355"));
    let used = permitted(&world, "default", 1);
    let mut seen = format!("{reply:?}");
    for by in [&by, &used, &used, &world.unverified()] {
        seen += &format!("{:?}", gateway.read(by, "default", &id));
        let arguments = json!({"mailbox": "default", "message": id});
        seen += &gateway.tool(by, "read_code", &arguments);
    }
    seen += &format!("{:?}", gateway.wait(&by, "default", 1));
    gateway.stop();
    let ledger = fs::read(world.path()).expect("the ledger");
    let kept = String::from_utf8_lossy(&ledger).into_owned() + &gateway.log();
    assert!(kept.contains(&id), "the search looks at the right file");
    // Swarmail has every word, so each was really there to be left out.
    let stored = send(
        swarmail.http,
        "GET",
        &format!("/api/v1/messages/{id}"),
        "",
        "",
    )
    .body;
    let raw = send(
        swarmail.http,
        "GET",
        &format!("/api/v1/messages/{id}/raw"),
        "",
        "",
    )
    .body;
    for word in WORDS {
        assert!(
            (stored.clone() + &raw).contains(word),
            "{word} was never stored"
        );
        assert!(!seen.contains(word), "{word} was answered");
        assert!(!kept.contains(word), "{word} was kept");
    }
    assert!(!kept.contains("773355"), "the code was kept");
}

/// What a program that should end at once gives. One that runs on is stopped, and has no exit code.
fn outcome(mut command: Command) -> Output {
    let command = command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().expect("it runs");
    let deadline = Instant::now() + Duration::from_secs(20);
    while child.try_wait().expect("a child").is_none() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    let _ = child.kill();
    child.wait_with_output().expect("its output")
}

#[test]
fn it_does_not_start_on_a_configuration_that_it_cannot_keep() {
    let world = World::create();
    let swarmail = code_gateway_testkit::swarmail::Swarmail::start();
    let good = configuration(&world, swarmail.http);
    let dir = directory(&world);
    write_private(&dir.join("short.token"), "short");
    write_private(&dir.join("open.token"), &token("open"));
    let open = std::os::unix::fs::PermissionsExt::from_mode(0o640);
    fs::set_permissions(dir.join("open.token"), open).expect("set");
    let changes: [(&str, &str, Value); 15] = [
        ("/listen", "listen: not a loopback", json!("0.0.0.0:0")),
        ("/swarmail", "not on loopback", json!("192.0.2.1:8025")),
        ("/policy", "policy: ", json!("none.json")),
        ("/policy", "policy: ", json!("gateway.json")),
        ("/policy", "missing field `policy`", Value::Null),
        ("/tenant", "policy and tenant: ", json!("acme")),
        ("/ledger", "ledger: ", json!("policy.json")),
        ("/callers", "callers: none", json!({})),
        ("/callers/agent/key", "key of agent: ", json!("agent")),
        (
            "/callers/agent/token_file",
            "another caller has it too",
            json!("helper.token"),
        ),
        (
            "/callers/agent/token_file",
            "not 32 or more",
            json!("short.token"),
        ),
        (
            "/callers/agent/token_file",
            "others than its owner",
            json!("open.token"),
        ),
        (
            "/longest_wait_seconds",
            "longest_wait_seconds: not from 1 to 86400",
            json!(0),
        ),
        (
            "/longest_wait_seconds",
            "longest_wait_seconds: not from 1 to 86400",
            json!(u64::MAX),
        ),
        (
            "/max_revocation_age_seconds",
            "the limits of waits: ",
            json!(0),
        ),
    ];
    for (place, reason, value) in changes {
        let mut changed = good.clone();
        if value.is_null() {
            changed
                .as_object_mut()
                .expect("an object")
                .remove(&place[1..]);
        } else {
            *changed.pointer_mut(place).expect("an entry") = value;
        }
        let output = outcome(program(&world, &changed));
        let error = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{place}: {error}");
        assert!(error.contains(reason), "{place}: {error}");
        assert!(output.stdout.is_empty(), "{place}");
    }
    let mut extra = good.clone();
    extra["authority"] = json!("none");
    let output = outcome(program(&world, &extra));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown field `authority`"));
    drop(Gateway::start(&world, &good));
}
