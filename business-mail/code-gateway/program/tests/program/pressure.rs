//! One caller, one mail or one hanging server does no harm to the others.

use std::fmt::Write as _;
use std::io::{ErrorKind, Read};
use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::{AtomicBool, Ordering};

use code_gateway_testkit::swarmail::Swarmail;

use super::*;

/// Sends one signal to a process.
fn signal(name: &str, pid: u32) {
    let mut kill = Command::new("kill");
    let status = kill.args([&format!("-{name}"), &pid.to_string()]).status();
    assert!(status.expect("kill runs").success());
}

/// The answer to a second wait of a caller with one place, whose limit is used up, once a message
/// with this text may have come for its first wait.
fn second_wait(text: Option<&str>) -> (String, String) {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup_with(|configuration| configuration["max_waits_per_caller"] = json!(1));
    let by = alpha(&world, 1);
    let id = swarmail.seed("alpha", "Your code is 1111.");
    assert_eq!(gateway.read(&by, "alpha", id.as_str()).status, 200);
    let mut second = String::new();
    let first = during(
        || gateway.wait(&by, "alpha", 5),
        || {
            if let Some(text) = text {
                let _ = swarmail.seed("alpha", text);
                thread::sleep(Duration::from_millis(700));
            }
            second = gateway.wait(&by, "alpha", 1).body;
        },
    );
    (first.body, second)
}

#[test]
fn a_used_up_caller_does_not_learn_that_a_code_has_come() {
    let expected = (ENDED.to_string(), UNAVAILABLE.to_string());
    thread::scope(|scope| {
        let texts = [None, Some("Hello."), Some("Your code is 3333.")];
        for text in texts {
            let expected = &expected;
            scope.spawn(move || assert_eq!(second_wait(text), *expected, "{text:?}"));
        }
    });
}

#[test]
fn a_huge_mail_holds_up_nobody() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let (by, other) = (alpha(&world, 9), permitted(&world, "default", 9));
    // Each of these bytes takes six in Swarmail's reply.
    let lines = ("\u{1}".repeat(900) + "\n").repeat(14_000);
    let content = format!("From: a@example.net\nSubject: x\n\n{lines}");
    thread::scope(|scope| {
        let held = scope.spawn(|| gateway.wait(&other, "default", 20).body);
        let waiting = scope.spawn(|| gateway.wait(&by, "alpha", 20));
        thread::sleep(Duration::from_millis(500));
        swarmail.send("alpha@example.org", &content);
        let id = swarmail.seed("alpha", "Your code is 3333.");
        let reply = waiting.join().expect("an answer");
        assert_eq!(reply.body, code(id.as_str(), "3333"));
        // The wait that the mail was for goes on, and gets the next code.
        swarmail.send("alpha@example.org", "Subject: x\n\nYour code is 4444.");
        let body = held.join().expect("an answer");
        assert!(body.contains(r#""code":"4444""#), "{body}");
    });
}

#[test]
fn idle_connections_are_bounded_and_closed() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let by = alpha(&world, 9);
    let first = TcpStream::connect(gateway.address).expect("the gateway listens");
    let over = AtomicBool::new(false);
    // Each holds its connection as long as the gateway lets it, and then takes a new one.
    let hold = || {
        while !over.load(Ordering::Relaxed) {
            let Ok(mut stream) = TcpStream::connect(gateway.address) else {
                return;
            };
            let limit = Some(Duration::from_secs(1));
            stream.set_read_timeout(limit).expect("set");
            let silent = |error: std::io::Error| error.kind() == ErrorKind::WouldBlock;
            while !over.load(Ordering::Relaxed) {
                if !stream.read(&mut [0]).is_err_and(silent) {
                    break;
                }
            }
        }
    };
    let reply = thread::scope(|scope| {
        let waiting = scope.spawn(|| gateway.wait(&by, "alpha", 30));
        thread::sleep(Duration::from_millis(500));
        for _ in 0..500 {
            scope.spawn(hold);
        }
        thread::sleep(Duration::from_secs(2));
        let files = fs::read_dir(format!("/proc/{}/fd", gateway.pid())).expect("its files");
        let files = files.count();
        let _ = swarmail.seed("alpha", "Your code is 4444.");
        let reply = waiting.join().expect("an answer");
        over.store(true, Ordering::Relaxed);
        // 128 connections, 8 for the waits, and what the program itself has open.
        assert!((100..200).contains(&files), "{files} open files");
        reply
    });
    assert!(reply.body.contains(r#""code":"4444""#), "{reply:?}");
    let limit = Some(Duration::from_secs(10));
    first.set_read_timeout(limit).expect("set");
    let closed = (&first).read(&mut [0]);
    assert!(
        !closed.is_err_and(|error| error.kind() == ErrorKind::WouldBlock),
        "a connection without a request stays open"
    );
}

#[test]
fn a_hanging_mail_server_does_not_delay_a_revocation() {
    const AGE: u64 = 4;
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup_with(|configuration| configuration["max_revocation_age_seconds"] = json!(AGE));
    let (by, reader) = (alpha(&world, 9), permitted(&world, "bravo", 99));
    let id = swarmail.seed("bravo", "Your code is 3333.");
    let over = AtomicBool::new(false);
    thread::scope(|scope| {
        scope.spawn(|| gateway.wait(&by, "alpha", 12));
        thread::sleep(Duration::from_millis(500));
        signal("STOP", swarmail.pid());
        for _ in 0..3 {
            scope.spawn(|| {
                while !over.load(Ordering::Relaxed) {
                    assert_eq!(
                        gateway.read(&reader, "bravo", id.as_str()).body,
                        UNAVAILABLE
                    );
                }
            });
        }
        thread::sleep(Duration::from_millis(100));
        world.revoke(&by);
        let revoked = Instant::now();
        let is_recorded = || world.denials().iter().any(|code| code == "RevokedMandate");
        while !is_recorded() && revoked.elapsed() < Duration::from_secs(AGE) {
            thread::sleep(Duration::from_millis(20));
        }
        let in_time = revoked.elapsed() < Duration::from_secs(AGE);
        // The other threads end before anything can fail here.
        over.store(true, Ordering::Relaxed);
        assert!(in_time, "the revocation was noticed too late");
    });
    signal("CONT", swarmail.pid());
}

#[test]
fn a_flood_of_one_caller_leaves_the_others_their_places() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let by = alpha(&world, 1000);
    let id = swarmail.seed("alpha", "Your code is 3333.");
    let mut bad = world.unverified();
    bad.caller = Party::Helper.name().into();
    let over = AtomicBool::new(false);
    thread::scope(|scope| {
        for _ in 0..100 {
            scope.spawn(|| {
                while !over.load(Ordering::Relaxed) {
                    let _ = gateway.read(&bad, "alpha", id.as_str());
                }
            });
        }
        thread::sleep(Duration::from_millis(300));
        let reads = (0..50).map(|_| gateway.read(&by, "alpha", id.as_str()).status);
        let failed = reads.filter(|status| *status != 200).count();
        over.store(true, Ordering::Relaxed);
        assert_eq!(failed, 0);
    });
}

#[test]
fn slow_reads_of_one_caller_take_turns_with_the_others() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let id = swarmail.seed("alpha", "Your code is 3333.");
    let by = alpha(&world, 9);
    let root = world.root(&terms("default", 9999));
    let slow = connection(Party::Helper, &world.child(&root, &terms("default", 9999)));
    let text = "Hello, a long mail.\n".repeat(200_000);
    let reply = during(
        || gateway.wait(&slow, "default", 30),
        || {
            swarmail.send(
                "a@example.org",
                &format!("Subject: x\n\nYour code is 4444.\n{text}"),
            )
        },
    );
    let huge = reply.json()["message"].as_str().expect("an ID").to_string();
    let timed = |by, mailbox, id| {
        let start = Instant::now();
        (gateway.read(by, mailbox, id).status, start.elapsed())
    };
    let (status, one) = timed(&slow, "default", &huge);
    assert_eq!(status, 200);
    let over = AtomicBool::new(false);
    thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                while !over.load(Ordering::Relaxed) {
                    timed(&slow, "default", &huge);
                }
            });
        }
        thread::sleep(4 * one);
        let (status, took) = timed(&by, "alpha", id.as_str());
        over.store(true, Ordering::Relaxed);
        // It stands behind the read that is served and one more, and not behind all eight.
        assert_eq!(status, 200);
        assert!(took < 5 * one, "{took:?}, and one slow read takes {one:?}");
    });
}

#[test]
fn slow_reads_do_not_hold_back_the_mail_for_a_wait() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let root = world.root(&terms("default", 9999));
    let slow = connection(Party::Helper, &world.child(&root, &terms("default", 9999)));
    let (by, over) = (alpha(&world, 9), AtomicBool::new(false));
    let text = "Hello, a long mail.\n".repeat(200_000);
    let content = format!("Subject: x\n\nYour code is 4444.\n{text}");
    let reply = during(
        || gateway.wait(&slow, "default", 30),
        || swarmail.send("a@example.org", &content),
    );
    let long = reply.json()["message"].as_str().expect("an ID").to_string();
    let read = || {
        let start = Instant::now();
        gateway.read(&slow, "default", &long);
        start.elapsed()
    };
    let one = read();
    thread::scope(|scope| {
        let waiting = scope.spawn(|| gateway.wait(&by, "alpha", 60).body);
        // It has to be open before the mail comes, so it does not stand behind a slow read.
        thread::sleep(Duration::from_millis(500));
        for _ in 0..8 {
            scope.spawn(|| {
                while !over.load(Ordering::Relaxed) {
                    read();
                }
            });
        }
        thread::sleep(Duration::from_secs(1));
        for _ in 0..60 {
            let _ = swarmail.seed("alpha", "Hello.");
        }
        let start = Instant::now();
        let id = swarmail.seed("alpha", "Your code is 3333.");
        let body = waiting.join().expect("an answer");
        let took = start.elapsed();
        over.store(true, Ordering::Relaxed);
        assert_eq!(body, code(id.as_str(), "3333"));
        // One message after each read would take sixty of them.
        assert!(took < 20 * one, "{took:?}, and one slow read takes {one:?}");
    });
}

#[test]
fn each_request_in_line_is_answered_while_the_mail_server_hangs() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup_with(|configuration| configuration["longest_wait_seconds"] = json!(2));
    let by = alpha(&world, 99);
    let id = swarmail.seed("alpha", "Your code is 3333.");
    signal("STOP", swarmail.pid());
    let read = || gateway.read(&by, "alpha", id.as_str()).body;
    let replies = thread::scope(|scope| {
        let reads = [(); 8].map(|()| scope.spawn(read));
        reads.map(std::thread::ScopedJoinHandle::join)
    });
    signal("CONT", swarmail.pid());
    for reply in replies {
        assert_eq!(reply.expect("an answer"), UNAVAILABLE);
    }
}

#[test]
fn half_a_request_keeps_its_connection_for_a_short_time_only() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let id = swarmail.seed("alpha", "Your code is 3333.");
    let by = alpha(&world, 9);
    let head = format!(
        "POST /mcp HTTP/1.1\r\nHost: x\r\n{}Content-Length: 100\r\n\r\n{{",
        headers(&world.unverified())
    );
    let halves: Vec<_> = (0..200)
        .map(|_| {
            let mut stream = TcpStream::connect(gateway.address).expect("it listens");
            stream.write_all(head.as_bytes()).expect("sent");
            stream
        })
        .collect();
    let start = Instant::now();
    assert_eq!(gateway.read(&by, "alpha", id.as_str()).status, 200);
    // All places are taken twice, for five seconds each.
    assert!(
        start.elapsed() < Duration::from_secs(15),
        "{:?}",
        start.elapsed()
    );
    drop(halves);
}

#[test]
fn asking_for_the_head_uses_nothing() {
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let id = swarmail.seed("alpha", "Your code is 493817.");
    let by = alpha(&world, 1);
    let path = format!("/v1/mailboxes/alpha/messages/{}/code", id.as_str());
    assert_eq!(gateway.rest(&by, "HEAD", &path).status, 405);
    assert_eq!(world.records(), 0);
    assert_eq!(
        gateway.read(&by, "alpha", id.as_str()).body,
        code(id.as_str(), "493817")
    );
}

#[test]
fn a_ledger_is_private_and_each_caller_has_its_own_name_and_key() {
    let (world, swarmail) = (World::create(), Swarmail::start());
    let good = configuration(&world, swarmail.http);
    let mut fresh = good.clone();
    fresh["ledger"] = json!("fresh.sqlite");
    let mut gateway = Gateway::start(&world, &fresh);
    let ledger = fs::metadata(directory(&world).join("fresh.sqlite")).expect("a ledger");
    assert_eq!(ledger.permissions().mode() & 0o777, 0o600);
    gateway.stop();

    let refused = |command: Command| {
        let output = outcome(command);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        String::from_utf8(output.stderr).expect("text")
    };
    let mut same_key = good.clone();
    same_key["callers"]["helper"]["key"] = good["callers"]["agent"]["key"].clone();
    let error = refused(program(&world, &same_key));
    assert!(error.contains("another caller has it too"), "{error}");

    let mut twice = String::new();
    let entry = &good["callers"]["agent"];
    write!(twice, r#""callers":{{"agent":{entry},"#).expect("text");
    let twice = good.to_string().replace(r#""callers":{"#, &twice);
    let command = program(&world, &good);
    fs::write(directory(&world).join("gateway.json"), twice).expect("written");
    let error = refused(command);
    assert!(error.contains("a caller is there twice"), "{error}");

    fs::set_permissions(world.path(), fs::Permissions::from_mode(0o644)).expect("set");
    let error = refused(program(&world, &good));
    assert!(error.contains("ledger: others than its owner"), "{error}");
}
