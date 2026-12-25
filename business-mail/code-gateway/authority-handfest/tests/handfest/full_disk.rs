//! A full disk stops the authority. It serves again, waits included, once there is room.
//!
//! A limit on the file size stands in for the full disk. It holds for a whole process, so the test
//! runs in one of its own, in which the signal of that limit is ignored.

use std::fs;
use std::process::{Command, id};

use code_gateway_contract::AuthorityWorld;
use code_gateway_core::{Authority, Connection, Judged, MailboxName, MessageId};
use code_gateway_testkit::grants::{Party, World, connection, terms};

const INSIDE: &str = "CODE_GATEWAY_FULL_DISK";

fn limit(size: &str) {
    let mut command = Command::new("prlimit");
    let status = command.args(["--pid", &id().to_string(), &format!("--fsize={size}:")]);
    assert!(status.status().expect("prlimit runs").success());
}

/// The answer to one read, or none if the ledger failed.
fn read(authority: &mut impl Authority, by: &Connection) -> Option<Judged<()>> {
    let message = MessageId::parse("00000000-0000-7000-8000-000000000001").expect("an ID");
    let mailbox = MailboxName::parse("alpha").expect("a name");
    let read = authority.read(by, &mailbox, &message, || Some(()), |()| ());
    read.ok()
}

#[test]
fn a_full_disk_stops_it_only_while_it_is_full() {
    if std::env::var_os(INSIDE).is_none() {
        let output = Command::new("sh")
            .args(["-c", "trap '' XFSZ; exec \"$0\" \"$@\""])
            .arg(std::env::current_exe().expect("this program"))
            .args([
                "--exact",
                "full_disk::a_full_disk_stops_it_only_while_it_is_full",
            ])
            .env(INSIDE, "1")
            .output()
            .expect("sh runs");
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{text}");
        assert!(text.contains("1 passed"), "{text}");
        return;
    }
    let world = World::create();
    let by = connection(Party::Agent, &world.root(&terms("alpha", 900)));
    let mut authority = world.authority();
    let mailbox = MailboxName::parse("alpha").expect("a name");
    let message = MessageId::parse("00000000-0000-7000-8000-000000000002").expect("an ID");
    let wait = |authority: &mut <World as AuthorityWorld>::Authority| {
        let wait = authority.register(&by, &mailbox).expect("no outage");
        match wait {
            Judged::HandedOver(wait) => wait,
            Judged::Refused => panic!("refused"),
        }
    };
    let (first, second) = (wait(&mut authority), wait(&mut authority));
    let given = Ok(Judged::HandedOver(()));

    let size = fs::metadata(world.path()).expect("the ledger").len();
    limit(&size.to_string());
    let served = (0..200).take_while(|_| read(&mut authority, &by).is_some());
    let served = served.count();
    assert!(served < 200, "the limit was never reached");
    let deliver = |authority: &mut <World as AuthorityWorld>::Authority, wait| {
        authority.deliver(wait, &message, || Some(()), |()| ())
    };
    let delivered = (0..200).take_while(|_| deliver(&mut authority, first).is_ok());
    assert!(delivered.count() < 200, "the limit was never reached");
    assert_eq!(read(&mut authority, &by), None, "it is still full");

    limit("unlimited");
    assert_eq!(read(&mut authority, &by), Some(Judged::HandedOver(())));
    assert_eq!(authority.check(), Ok(()));
    assert_eq!(deliver(&mut authority, second), given);
}
