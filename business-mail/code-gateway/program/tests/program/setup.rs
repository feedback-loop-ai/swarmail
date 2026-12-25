//! A running gateway before a real Swarmail, and a plain HTTP client.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use code_gateway_core::Connection;
use code_gateway_testkit::grants::{Party, World, policy};
use code_gateway_testkit::swarmail::Swarmail;
use serde_json::{Value, json};

pub const CALLERS: [Party; 2] = [Party::Agent, Party::Helper];

/// A token that protects nothing.
pub fn token(caller: &str) -> String {
    format!("{caller}-{}", "0123456789abcdef".repeat(2))
}

pub fn write_private(path: &Path, text: &str) {
    fs::write(path, text).expect("written");
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).expect("private");
}

/// Writes every file that the configuration names, and gives the configuration.
pub fn configuration(world: &World, swarmail: SocketAddr) -> Value {
    let dir = directory(world);
    fs::write(dir.join("policy.json"), policy()).expect("written");
    let callers = CALLERS.map(|party| {
        let file = format!("{}.token", party.name());
        write_private(&dir.join(&file), &(token(party.name()) + "\n"));
        let key = party.key().key_id().to_string();
        (
            party.name().to_string(),
            json!({"key": key, "token_file": file}),
        )
    });
    json!({
        "listen": "127.0.0.1:0",
        "swarmail": swarmail.to_string(),
        "ledger": "ledger.sqlite",
        "policy": "policy.json",
        "tenant": null,
        "callers": Value::Object(callers.into_iter().collect()),
        "longest_wait_seconds": 60,
        "max_revocation_age_seconds": 60,
        "max_waits": 8,
        "max_waits_per_caller": 2,
    })
}

pub fn directory(world: &World) -> PathBuf {
    world.path().parent().expect("a directory").into()
}

pub fn program(world: &World, configuration: &Value) -> Command {
    let path = directory(world).join("gateway.json");
    fs::write(&path, configuration.to_string()).expect("written");
    let mut command = Command::new(env!("CARGO_BIN_EXE_code-gateway"));
    command.arg(path).env_clear().stdin(Stdio::null());
    command
}

pub struct Gateway {
    child: Child,
    pub address: SocketAddr,
    log: PathBuf,
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Gateway {
    pub fn start(world: &World, configuration: &Value) -> Self {
        let log = directory(world).join("gateway.log");
        let mut child = program(world, configuration)
            .stdout(Stdio::piped())
            .stderr(fs::File::create(&log).expect("a log"))
            .spawn()
            .expect("the gateway starts");
        let mut line = String::new();
        let output = child.stdout.take().expect("piped");
        BufReader::new(output).read_line(&mut line).expect("a line");
        let address = line.trim().rsplit("//").next().expect("an address");
        let address = address.parse();
        let address = address.unwrap_or_else(|_| panic!("{line}{:?}", fs::read_to_string(&log)));
        Self {
            child,
            address,
            log,
        }
    }

    pub fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Everything that it wrote after its first line.
    pub fn log(&self) -> String {
        fs::read_to_string(&self.log).expect("a log")
    }

    pub fn rest(&self, by: &Connection, method: &str, path: &str) -> Reply {
        send(self.address, method, path, &headers(by), "")
    }

    pub fn read(&self, by: &Connection, mailbox: &str, message: &str) -> Reply {
        let path = format!("/v1/mailboxes/{mailbox}/messages/{message}/code");
        self.rest(by, "GET", &path)
    }

    pub fn wait(&self, by: &Connection, mailbox: &str, seconds: u64) -> Reply {
        let path = format!("/v1/mailboxes/{mailbox}/wait?timeout_seconds={seconds}");
        self.rest(by, "POST", &path)
    }

    pub fn rpc(&self, by: &Connection, message: &str) -> Reply {
        send(self.address, "POST", "/mcp", &headers(by), message)
    }

    /// The text that a tool gives.
    pub fn tool(&self, by: &Connection, name: &str, arguments: &Value) -> String {
        let params = json!({"name": name, "arguments": arguments});
        let call = json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": params});
        let reply = self.rpc(by, &call.to_string());
        assert_eq!(reply.status, 200, "{reply:?}");
        let reply = reply.json();
        let result = &reply["result"];
        let text = result["content"][0]["text"].as_str();
        let text = text.unwrap_or_else(|| panic!("{reply}")).to_string();
        let good = ["code", "ended"].map(|outcome| format!(r#""outcome":"{outcome}""#));
        let failed = !good.iter().any(|outcome| text.contains(outcome));
        // Nothing but the text and the mark.
        let whole = json!({"content": [{"type": "text", "text": text}], "isError": failed});
        assert_eq!(*result, whole);
        text
    }
}

pub fn headers(by: &Connection) -> String {
    let token = token(&by.caller);
    let permission = &by.permission;
    format!("authorization: Bearer {token}\r\nhandfest-permission: {permission}\r\n")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    /// The headers without the date.
    pub head: String,
    pub body: String,
}

impl Reply {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or_else(|_| panic!("{self:?}"))
    }
}

pub fn send(to: SocketAddr, method: &str, path: &str, headers: &str, body: &str) -> Reply {
    let mut stream = TcpStream::connect(to).expect("the gateway listens");
    let limit = Some(Duration::from_secs(90));
    stream.set_read_timeout(limit).expect("a limit");
    let length = body.len();
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nhost: {to}\r\nconnection: close\r\n{headers}\
         content-length: {length}\r\n\r\n{body}"
    )
    .expect("sent");
    let mut reply = String::new();
    stream.read_to_string(&mut reply).expect("a reply");
    let (head, body) = reply.split_once("\r\n\r\n").expect("a whole reply");
    let lines = head.lines().filter(|line| !line.starts_with("date:"));
    Reply {
        status: head[9..12].parse().expect("a status"),
        head: lines.collect::<Vec<_>>().join("\n"),
        body: body.into(),
    }
}

/// Swarmail, a ledger and the gateway between them.
pub struct Setup {
    pub gateway: Gateway,
    pub swarmail: Swarmail,
    pub world: World,
}

pub fn setup() -> Setup {
    setup_with(|_| {})
}

pub fn setup_with(change: impl FnOnce(&mut Value)) -> Setup {
    let (world, swarmail) = (World::create(), Swarmail::start());
    let mut configuration = configuration(&world, swarmail.http);
    change(&mut configuration);
    let gateway = Gateway::start(&world, &configuration);
    Setup {
        gateway,
        swarmail,
        world,
    }
}
