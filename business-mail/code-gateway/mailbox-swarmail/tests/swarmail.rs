//! The contract of a mailbox against a real Swarmail, whose program `SWARMAIL_BIN` names.
//!
//! The adapter reaches it through a relay on loopback, which a test can cut. Swarmail goes on
//! accepting mail meanwhile.

use std::cell::RefCell;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use code_gateway_contract::{MailboxWorld, mailbox_contract};
use code_gateway_core::MessageId;
use code_gateway_mailbox_swarmail::{StartError, SwarmailMailbox};

const BOUND: Duration = Duration::from_secs(30);

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + BOUND;
    while !done() {
        assert!(Instant::now() < deadline, "not in time: {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

/// An address on loopback that was free a moment ago.
fn free() -> SocketAddr {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a free port");
    listener.local_addr().expect("an address")
}

struct Swarmail {
    child: Child,
    http: SocketAddr,
}

impl Drop for Swarmail {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Swarmail {
    fn start() -> Self {
        let program = std::env::var_os("SWARMAIL_BIN");
        let program = program.expect("SWARMAIL_BIN has to name the swarmail program");
        let http = free();
        let child = Command::new(program)
            .env_clear()
            .args(["serve", "--http-listen", &http.to_string()])
            .args(["--smtp-listen", "127.0.0.1:0"])
            .args(["--pop3-listen", "127.0.0.1:0"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("swarmail starts");
        let mut swarmail = Self { child, http };
        until("swarmail listens", || {
            let ended = swarmail.child.try_wait().expect("a child");
            assert!(ended.is_none(), "swarmail ended at once");
            TcpStream::connect(http).is_ok()
        });
        swarmail
    }

    fn seed(&self, mailbox: &str, text: &str) -> MessageId {
        let body = format!(r#"{{"to":"agent@example.org","text":"{text}"}}"#);
        let mut stream = TcpStream::connect(self.http).expect("swarmail listens");
        write!(
            stream,
            "POST /api/v1/inboxes/{mailbox}/seed HTTP/1.1\r\nhost: {}\r\nconnection: close\r\n\
             content-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
            self.http,
            body.len()
        )
        .expect("sent");
        let mut reply = String::new();
        stream.read_to_string(&mut reply).expect("a reply");
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        let (_, rest) = reply.split_once(r#""id":""#).expect("an ID");
        MessageId::parse(&rest[..36]).expect("an ID in the accepted form")
    }
}

/// The open connections of a relay, or none while it is cut.
type Open = Arc<Mutex<Option<Vec<TcpStream>>>>;

struct Relay {
    address: SocketAddr,
    open: Open,
}

impl Relay {
    fn start(to: SocketAddr) -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a free port");
        let address = listener.local_addr().expect("an address");
        let open: Open = Arc::new(Mutex::new(Some(Vec::new())));
        let shared = open.clone();
        thread::spawn(move || {
            for client in listener.incoming().map_while(Result::ok) {
                // While it is cut, a connection is closed at once.
                let mut open = shared.lock().expect("the relay");
                let Some(open) = open.as_mut() else { continue };
                let Ok(server) = TcpStream::connect(to) else {
                    continue;
                };
                let copies = [&client, &server].map(|stream| stream.try_clone().expect("a copy"));
                open.extend(copies);
                // Swarmail accepts only its own address as the host.
                let hosts = (address.to_string(), to.to_string());
                let (from, into) = [&client, &server]
                    .map(|s| s.try_clone().expect("a copy"))
                    .into();
                thread::spawn(move || copy(from, into, Some(&hosts)));
                thread::spawn(move || copy(server, client, None));
            }
        });
        Self { address, open }
    }

    fn cut(&self, cut: bool) {
        let mut open = self.open.lock().expect("the relay");
        for stream in open.take().into_iter().flatten() {
            let _ = stream.shutdown(Shutdown::Both);
        }
        *open = (!cut).then(Vec::new);
    }
}

fn copy(mut from: TcpStream, mut into: TcpStream, hosts: Option<&(String, String)>) {
    let mut buffer = [0; 1 << 16];
    while let Ok(length @ 1..) = from.read(&mut buffer) {
        let bytes = match hosts {
            Some((relay, server)) => {
                let text = std::str::from_utf8(&buffer[..length]).expect("a request is text");
                text.replace(relay, server).into_bytes()
            }
            None => buffer[..length].to_vec(),
        };
        if into.write_all(&bytes).is_err() {
            break;
        }
    }
    let _ = into.shutdown(Shutdown::Both);
}

struct World {
    swarmail: Swarmail,
    relay: Relay,
    last: RefCell<Option<MessageId>>,
}

fn world() -> World {
    let swarmail = Swarmail::start();
    let relay = Relay::start(swarmail.http);
    World {
        swarmail,
        relay,
        last: RefCell::default(),
    }
}

impl MailboxWorld for World {
    type Mailbox = SwarmailMailbox;

    fn mailbox(&self) -> SwarmailMailbox {
        SwarmailMailbox::connect(self.relay.address).expect("swarmail answers")
    }

    fn accept(&self, mailbox: &str, codes: &[&str]) -> MessageId {
        let lines = codes.iter().map(|code| format!("Your code is {code}. "));
        let text = lines.collect::<String>() + "Hello.";
        let id = self.swarmail.seed(mailbox, &text);
        self.last.replace(Some(id.clone()));
        id
    }

    fn set_down(&self, down: bool) {
        self.relay.cut(down);
    }

    fn settle(&self, mailbox: &mut SwarmailMailbox) {
        let up = self.relay.open.lock().expect("the relay").is_some();
        until("the adapter sees the present state", || {
            let last = self.last.borrow();
            let seen = last.as_ref().is_none_or(|last| mailbox.has_seen(last));
            mailbox.is_connected() == up && (seen || !up)
        });
    }
}

#[test]
fn the_swarmail_adapter_keeps_the_contract() {
    mailbox_contract(world);
}

#[test]
fn only_a_server_on_loopback_is_used() {
    let error = SwarmailMailbox::connect(([192, 0, 2, 1], 8025).into()).err();
    assert_eq!(error, Some(StartError::NotLoopback));
}
