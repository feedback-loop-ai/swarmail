//! G-11: an agent that can reach the gateway and nothing else.
//!
//! The agent of this test is this test program once more, in a network of its own that `bwrap`
//! makes. One socket file leads out of it, and the other end is the gateway. A machine on which that
//! cannot be made fails this test, since the rule is then not shown there.

use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::Command;
use std::{fs, io, thread};

use serde_json::{Value, json};

use crate::setup::{Setup, headers, send, setup};
use crate::{alpha, code};

const INSIDE: &str = "CODE_GATEWAY_CONFINED";

/// Copies both ways between two connections.
macro_rules! join {
    ($one:expr, $other:expr) => {{
        let (one, other) = ($one, $other);
        let copies = (one.try_clone(), other.try_clone());
        if let (Ok(mut from), Ok(mut to)) = copies {
            thread::spawn(move || {
                let (mut one, mut other) = (one, other);
                let _ = io::copy(&mut one, &mut other);
                let _ = other.shutdown(std::net::Shutdown::Write);
            });
            thread::spawn(move || {
                let _ = io::copy(&mut to, &mut from);
                let _ = from.shutdown(std::net::Shutdown::Write);
            });
        }
    }};
}

#[test]
fn a_confined_agent_reaches_the_gateway_and_not_the_mail_server() {
    if let Some(dir) = std::env::var_os(INSIDE) {
        return inside(Path::new(&dir));
    }
    let Setup {
        gateway,
        swarmail,
        world,
    } = setup();
    let by = alpha(&world, 9);
    let id = swarmail.seed("alpha", "Your code is 493817.");
    let shared = tempfile_dir(&world);
    let socket = UnixListener::bind(shared.join("gateway")).expect("a socket file");
    let address = gateway.address;
    thread::spawn(move || {
        for agent in socket.incoming().map_while(Result::ok) {
            if let Ok(gateway) = TcpStream::connect(address) {
                join!(agent, gateway);
            }
        }
    });
    let closed = [swarmail.http, swarmail.smtp, swarmail.pop3, gateway.address];
    let path = format!("/v1/mailboxes/alpha/messages/{}/code", id.as_str());
    let work = json!({
        "closed": closed.map(|port| port.to_string()),
        "path": path,
        "headers": headers(&by),
        "expected": code(id.as_str(), "493817"),
        "message": format!("/api/v1/messages/{}", id.as_str()),
    });
    fs::write(shared.join("work.json"), work.to_string()).expect("written");
    let output = Command::new("bwrap")
        .args(["--unshare-user", "--unshare-net", "--die-with-parent"])
        .args(["--dev-bind", "/", "/"])
        .arg(std::env::current_exe().expect("this program"))
        .args(["--exact", "--nocapture"])
        .arg("confined::a_confined_agent_reaches_the_gateway_and_not_the_mail_server")
        .env(INSIDE, &shared)
        .output()
        .expect("bwrap is installed");
    let text = String::from_utf8_lossy(&output.stdout);
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{text}{error}");
    assert!(text.contains("the agent has its code"), "{text}{error}");
    // From here the same ports answer, and Swarmail gives the whole message.
    for port in closed {
        assert!(TcpStream::connect(port).is_ok(), "{port}");
    }
    let whole = send(
        swarmail.http,
        "GET",
        &format!("/api/v1/messages/{}", id.as_str()),
        "",
        "",
    );
    assert_eq!(whole.status, 200);
    assert_eq!(world.receipts(), 1);
}

fn tempfile_dir(world: &code_gateway_testkit::grants::World) -> std::path::PathBuf {
    let dir = crate::setup::directory(world).join("agent");
    fs::create_dir(&dir).expect("a directory");
    dir
}

/// The agent.
fn inside(dir: &Path) {
    let work = fs::read(dir.join("work.json")).expect("the work");
    let work: Value = serde_json::from_slice(&work).expect("JSON");
    let text = |name: &str| work[name].as_str().expect("text").to_string();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a port");
    let gateway = listener.local_addr().expect("an address");
    let socket = dir.join("gateway");
    thread::spawn(move || {
        for client in listener.incoming().map_while(Result::ok) {
            if let Ok(outside) = UnixStream::connect(&socket) {
                join!(client, outside);
            }
        }
    });
    let reply = send(gateway, "GET", &text("path"), &text("headers"), "");
    assert_eq!((reply.status, reply.body), (200, text("expected")));
    for port in work["closed"].as_array().expect("ports") {
        let port: SocketAddr = port
            .as_str()
            .and_then(|port| port.parse().ok())
            .expect("a port");
        let refused = TcpStream::connect(port)
            .map(|_| ())
            .map_err(|error| error.kind());
        assert_eq!(refused, Err(ErrorKind::ConnectionRefused), "{port}");
    }
    // The way out leads to the gateway, which knows nothing of Swarmail's own interface.
    let reply = send(gateway, "GET", &text("message"), &text("headers"), "");
    assert_eq!((reply.status, reply.body.as_str()), (404, ""));
    println!("the agent has its code");
}
