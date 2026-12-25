//! A real Swarmail on ports of its own.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU8, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use code_gateway_core::MessageId;

const BOUND: Duration = Duration::from_secs(30);

/// Waits for a condition, and fails if it does not come.
///
/// # Panics
///
/// It did not come in time.
pub fn until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + BOUND;
    while !done() {
        assert!(Instant::now() < deadline, "not in time: {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

/// A loopback address that no other Swarmail of these tests has, so that tests which run at once
/// cannot take a port from each other.
fn own_address() -> Ipv4Addr {
    static NEXT: AtomicU8 = AtomicU8::new(1);
    let [_, high, middle, low] = std::process::id().to_be_bytes();
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    Ipv4Addr::new(127, 64 | (high << 4) | (middle & 0x0f), low, number)
}

/// Three ports that are free on this address.
fn ports(address: Ipv4Addr) -> [SocketAddr; 3] {
    let listeners = [(); 3].map(|()| TcpListener::bind((address, 0)).expect("a free port"));
    listeners.map(|listener| listener.local_addr().expect("an address"))
}

/// A running, unmodified Swarmail. `SWARMAIL_BIN` names its program.
pub struct Swarmail {
    child: Child,
    pub http: SocketAddr,
    pub smtp: SocketAddr,
    pub pop3: SocketAddr,
}

impl Drop for Swarmail {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Swarmail {
    /// The ID of its process.
    #[must_use]
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// # Panics
    ///
    /// It does not start.
    #[must_use]
    pub fn start() -> Self {
        let program = std::env::var_os("SWARMAIL_BIN");
        let program = program.expect("SWARMAIL_BIN has to name the swarmail program");
        let [http, smtp, pop3] = ports(own_address());
        let child = Command::new(program)
            .env_clear()
            .args(["serve", "--http-listen", &http.to_string()])
            .args(["--smtp-listen", &smtp.to_string()])
            .args(["--pop3-listen", &pop3.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("swarmail starts");
        let mut swarmail = Self {
            child,
            http,
            smtp,
            pop3,
        };
        until("swarmail listens", || {
            let ended = swarmail.child.try_wait().expect("a child");
            assert!(ended.is_none(), "swarmail ended at once");
            [http, smtp, pop3]
                .iter()
                .all(|port| TcpStream::connect(port).is_ok())
        });
        swarmail
    }

    /// Stores a message without SMTP.
    ///
    /// # Panics
    ///
    /// Swarmail does not take it.
    #[must_use]
    pub fn seed(&self, mailbox: &str, text: &str) -> MessageId {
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

    /// Sends one message by SMTP. `content` is the whole of it, headers first.
    ///
    /// # Panics
    ///
    /// Swarmail does not take it.
    pub fn send(&self, to: &str, content: &str) {
        let mut stream = TcpStream::connect(self.smtp).expect("swarmail listens");
        let mut replies = BufReader::new(stream.try_clone().expect("a copy"));
        let content = content.replace('\n', "\r\n") + "\r\n.";
        let commands = [
            ("", "220"),
            ("HELO localhost", "250"),
            ("MAIL FROM:<sender@example.net>", "250"),
            (&format!("RCPT TO:<{to}>"), "250"),
            ("DATA", "354"),
            (&content, "250"),
        ];
        for (command, expected) in commands {
            if !command.is_empty() {
                write!(stream, "{command}\r\n").expect("sent");
            }
            let mut reply = String::new();
            replies.read_line(&mut reply).expect("a reply");
            assert!(reply.starts_with(expected), "{reply}");
        }
    }

    pub fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
