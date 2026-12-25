//! The contract of a mailbox against a real Swarmail, whose program `SWARMAIL_BIN` names.
//!
//! The adapter reaches it through a relay on loopback, which a test can cut. Swarmail goes on
//! accepting mail meanwhile.

use std::cell::RefCell;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use code_gateway_contract::{MailboxWorld, mailbox_contract};
use code_gateway_core::{Down, Mailbox, MessageId};
use code_gateway_mailbox_swarmail::{StartError, SwarmailMailbox};
use code_gateway_testkit::swarmail::{Swarmail, until};

/// The open connections of a relay, or none while it is cut.
type Open = Arc<Mutex<Option<Vec<TcpStream>>>>;

const READ_TIME: Duration = Duration::from_secs(5);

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
        SwarmailMailbox::connect(self.relay.address, READ_TIME).expect("swarmail answers")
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
    let error = SwarmailMailbox::connect(([192, 0, 2, 1], 8025).into(), READ_TIME).err();
    assert_eq!(error, Some(StartError::NotLoopback));
}

/// A stand-in that answers its health at once if it is well, states a huge length for one message,
/// and says nothing of another.
fn stand_in(well: bool) -> SocketAddr {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a free port");
    let address = listener.local_addr().expect("an address");
    let serve = move |mut client: TcpStream| {
        let mut buffer = [0; 4096];
        while let Ok(length @ 1..) = client.read(&mut buffer) {
            let request = String::from_utf8_lossy(&buffer[..length]).into_owned();
            let reply = if request.contains("/feed ") {
                "HTTP/1.1 200 OK\r\n\r\nevent: begin\ndata: {}\n\nevent: end\ndata: {}\n\n"
            } else if request.contains("/healthz ") && well {
                "HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n"
            } else if request.contains(HUGE) {
                "HTTP/1.1 200 OK\r\ncontent-length: 99000000\r\n\r\n{"
            } else {
                continue;
            };
            if client.write_all(reply.as_bytes()).is_err() {
                return;
            }
        }
    };
    thread::spawn(move || {
        for client in listener.incoming().map_while(Result::ok) {
            thread::spawn(move || serve(client));
        }
    });
    address
}

const HUGE: &str = "00000000-0000-7000-8000-000000000001";
const SLOW: &str = "00000000-0000-7000-8000-000000000002";

#[test]
fn one_huge_or_slow_message_is_no_outage_and_a_hanging_server_is() {
    let brief = Duration::from_millis(300);
    let [huge, slow] = [HUGE, SLOW].map(|id| MessageId::parse(id).expect("an ID"));
    let well = SwarmailMailbox::connect(stand_in(true), brief).expect("it answers");
    assert_eq!(well.message(&huge), Ok(None));
    let start = Instant::now();
    for _ in 0..1000 {
        assert_eq!(well.message(&huge), Ok(None));
    }
    assert!(start.elapsed() < brief / 10, "it is asked for again");
    assert_eq!(well.message(&slow), Ok(None));
    let hanging = SwarmailMailbox::connect(stand_in(false), brief).expect("it answers");
    let start = Instant::now();
    assert_eq!(hanging.message(&slow), Err(Down));
    assert!(start.elapsed() < 3 * brief, "{:?}", start.elapsed());
}
