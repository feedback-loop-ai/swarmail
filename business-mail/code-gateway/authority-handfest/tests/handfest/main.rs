//! The adapter over real grants, revocations and a ledger file.

#[cfg(target_os = "linux")]
mod full_disk;
mod mail_cases;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use code_gateway_authority_handfest::HandfestAuthority;
use code_gateway_contract::{AuthorityWorld, authority_contract};
use code_gateway_core::{Authority, Connection, Down, Judged, MailboxName, MessageId};
use code_gateway_testkit::grants::{Party, START, World, connection, terms};
use handfest_anchors::SignedMandate;
use handfest_pep::{Clock, MonotonicClock, RegistrationId};

fn mailbox(name: &str) -> MailboxName {
    MailboxName::parse(name).expect("a mailbox name")
}

fn message() -> MessageId {
    MessageId::parse("00000000-0000-7000-8000-000000000001").expect("an ID")
}

type Answer = Result<Judged<&'static str>, Down>;
const GIVEN: Answer = Ok(Judged::HandedOver("given"));
const REFUSED: Answer = Ok(Judged::Refused);

fn read(authority: &mut impl Authority, by: &Connection, name: &str) -> Answer {
    authority.read(
        by,
        &mailbox(name),
        &message(),
        || Some("given"),
        |value| value,
    )
}

fn deliver<A: Authority>(authority: &mut A, wait: A::Wait) -> Answer {
    authority.deliver(wait, &message(), || Some("given"), |value| value)
}

fn wait(authority: &mut impl Authority<Wait = RegistrationId>, by: &Connection) -> RegistrationId {
    match authority.register(by, &mailbox("alpha")) {
        Ok(Judged::HandedOver(wait)) => wait,
        other => panic!("the wait did not open: {other:?}"),
    }
}

#[test]
fn keeps_the_rules_of_an_authority() {
    authority_contract(World::create);
}

/// Reads once and expects one record for the answer.
#[track_caller]
fn assert_read(world: &World, by: &Connection, name: &str, expected: Answer) {
    let before = world.records();
    assert_eq!(read(&mut world.authority(), by, name), expected);
    assert_eq!(world.records(), before + 1);
}

#[test]
fn a_permission_can_be_passed_on_with_less_and_not_with_more() {
    let world = World::create();
    let root = world.root(&terms("alpha", 3));
    let helper = |chain: &[SignedMandate]| connection(Party::Helper, chain);
    let narrower = world.child(&root, &terms("alpha", 1));
    assert_read(&world, &helper(&narrower), "alpha", GIVEN);
    assert_read(&world, &helper(&narrower), "alpha", REFUSED);
    let longer = 4_000_000_001;
    let parties = (Party::Agent, Party::Helper);
    let wider = [
        ("a mailbox", world.child(&root, &terms("*", 1))),
        ("another mailbox", world.child(&root, &terms("bravo", 1))),
        ("uses", world.child(&root, &terms("alpha", 4))),
        (
            "time",
            world.grant(&root, parties, &terms("alpha", 1), longer),
        ),
        (
            "an action",
            world.child(
                &root,
                &terms("alpha", 1).replace("mail.code.read", "mail.*"),
            ),
        ),
    ];
    for (more, chain) in wider {
        for name in ["alpha", "bravo"] {
            println!("a child that adds {more} asks for {name}");
            assert_read(&world, &helper(&chain), name, REFUSED);
        }
    }
    // What the child used counts for the parent too.
    let agent = connection(Party::Agent, &root);
    assert_read(&world, &agent, "alpha", GIVEN);
    assert_read(&world, &agent, "alpha", GIVEN);
    assert_read(&world, &agent, "alpha", REFUSED);
}

#[test]
fn only_the_owner_gives_and_only_the_named_caller_uses() {
    let world = World::create();
    let terms = terms("alpha", 5);
    let good = world.root(&terms);
    let stranger = (Party::Stranger, Party::Agent);
    let stolen = world.grant(&[], stranger, &terms, 4_000_000_000);
    assert_read(&world, &connection(Party::Agent, &stolen), "alpha", REFUSED);
    assert_read(&world, &connection(Party::Helper, &good), "alpha", REFUSED);
    assert_read(&world, &connection(Party::Agent, &good), "alpha", GIVEN);
}

#[test]
fn a_permission_that_is_no_list_of_grants_is_a_recorded_refusal() {
    let world = World::create();
    let good = connection(Party::Agent, &world.root(&terms("alpha", 5)));
    let padded = good.permission.clone() + &" ".repeat(64 * 1024);
    for permission in ["", "[]", "{}", "null", "[null]", padded.as_str()] {
        let by = Connection {
            permission: permission.into(),
            ..good.clone()
        };
        assert_read(&world, &by, "alpha", REFUSED);
    }
}

#[test]
fn a_caller_that_is_not_configured_gets_nothing() {
    let world = World::create();
    let mut by = connection(Party::Agent, &world.root(&terms("alpha", 5)));
    by.caller = "nobody".into();
    let mut authority = world.authority();
    assert_eq!(read(&mut authority, &by, "alpha"), Err(Down));
    assert!(authority.register(&by, &mailbox("alpha")).is_err());
    assert_eq!(world.records(), 0);
}

#[test]
fn a_grant_reaches_no_mailbox_with_a_similar_name() {
    let world = World::create();
    for (granted, others) in [
        ("alpha", ["alpha2", "alph", "a.alpha", "alpha."]),
        (
            "pilot+codes@example.org",
            [
                "pilot@example.org",
                "codes@example.org",
                "pilot+codes@example.or",
                "pilot+codes@example.orgs",
            ],
        ),
    ] {
        let by = connection(Party::Agent, &world.root(&terms(granted, 9)));
        assert_read(&world, &by, granted, GIVEN);
        for other in others {
            assert_read(&world, &by, other, REFUSED);
        }
    }
}

#[test]
fn an_expired_permission_reads_nothing_and_ends_its_wait() {
    let world = World::create();
    let parties = (Party::Owner, Party::Agent);
    let chain = world.grant(&[], parties, &terms("alpha", 5), START + 30);
    let by = connection(Party::Agent, &chain);
    let mut authority = world.authority();
    let waiting = wait(&mut authority, &by);
    world.time.pass(29);
    assert_eq!(read(&mut authority, &by, "alpha"), GIVEN);
    assert_eq!(deliver(&mut authority, waiting), GIVEN);
    world.time.pass(1);
    assert_eq!(read(&mut authority, &by, "alpha"), REFUSED);
    assert_eq!(deliver(&mut authority, waiting), REFUSED);
}

#[test]
fn a_check_ends_a_revoked_wait_with_one_record_and_no_mail() {
    let world = World::create();
    let by = connection(Party::Agent, &world.root(&terms("alpha", 5)));
    let mut authority = world.authority();
    let waiting = wait(&mut authority, &by);
    assert_eq!(authority.check(), Ok(()));
    assert_eq!(world.records(), 0);
    world.revoke(&by);
    assert_eq!(authority.check(), Ok(()));
    assert_eq!(world.records(), 1);
    assert_eq!(deliver(&mut authority, waiting), REFUSED);
    assert_eq!(world.records(), 1);
}

#[test]
fn a_full_house_is_an_outage_and_an_ended_wait_makes_room() {
    let world = World::create();
    let by = connection(Party::Agent, &world.root(&terms("alpha", 5)));
    let mut authority = world.authority();
    let first = wait(&mut authority, &by);
    let _second = wait(&mut authority, &by);
    assert_eq!(authority.register(&by, &mailbox("alpha")), Err(Down));
    assert_eq!(authority.end(first), Ok(()));
    let _third = wait(&mut authority, &by);
}

/// Otherwise the place that a refused delivery frees would tell that a message with a code has come.
#[test]
fn a_wait_keeps_its_place_until_the_gateway_ends_it() {
    let world = World::create();
    let by = connection(Party::Agent, &world.root(&terms("alpha", 1)));
    let mut authority = world.authority();
    let (first, second) = (wait(&mut authority, &by), wait(&mut authority, &by));
    assert_eq!(read(&mut authority, &by, "alpha"), GIVEN);
    assert_eq!(deliver(&mut authority, first), REFUSED);
    assert_eq!(deliver(&mut authority, second), REFUSED);
    assert_eq!(authority.register(&by, &mailbox("alpha")), Err(Down));
    assert_eq!(authority.end(first), Ok(()));
    let _third = wait(&mut authority, &by);
}

#[test]
fn a_clock_that_goes_back_is_an_outage_and_is_logged_once() {
    let world = World::create();
    world.time.pass(500);
    let by = connection(Party::Agent, &world.root(&terms("alpha", 9)));
    let mut authority = world.authority();
    let (lost, also_lost) = (wait(&mut authority, &by), wait(&mut authority, &by));
    world.time.back(100);
    assert_eq!(authority.check(), Ok(()));
    assert_eq!(deliver(&mut authority, lost), REFUSED);
    assert_eq!(authority.register(&by, &mailbox("alpha")), Err(Down));
    assert_eq!(world.faults.borrow().len(), 1, "{:?}", world.faults);
    assert_eq!(authority.end(lost), Err(Down));
    world.time.pass(101);
    let open = wait(&mut authority, &by);
    // The wait that the clock ended stays lost, although the gate opens others again.
    assert_eq!(authority.end(also_lost), Err(Down));
    assert_eq!(authority.end(open), Ok(()));
}

/// Goes back by a second after so many readings.
#[derive(Clone, Default)]
struct Steps(Rc<Cell<Option<u32>>>);

impl Clock for Steps {
    fn now_unix(&self) -> i64 {
        let left = self.0.get();
        self.0.set(left.map(|left| left.saturating_sub(1)));
        START + 500 - i64::from(left.is_some_and(|left| left <= 1))
    }
}

impl MonotonicClock for Steps {
    fn monotonic_now(&self) -> Duration {
        Duration::from_secs(9)
    }
}

#[test]
fn a_clock_step_inside_a_call_is_told_to_every_wait_that_it_ends() {
    let mut ended = 0;
    for readings in 1..6 {
        let world = World::create();
        let [used, good] = [1, 9].map(|uses| {
            let root = world.root(&terms("alpha", uses));
            connection(Party::Agent, &root)
        });
        let clock = Steps::default();
        let clocks = (clock.clone(), clock.clone());
        let authority = HandfestAuthority::open(world.settings(), clocks, Box::new(|_| {}));
        let mut authority = authority.expect("an authority");
        let (first, second) = (wait(&mut authority, &used), wait(&mut authority, &good));
        assert_eq!(read(&mut authority, &used, "alpha"), GIVEN);
        clock.0.set(Some(readings));
        let _ = deliver(&mut authority, first);
        let _ = authority.check();
        if deliver(&mut authority, second) != GIVEN {
            ended += 1;
            assert_eq!(authority.end(second), Err(Down), "{readings} readings");
        }
    }
    assert!(ended >= 3, "{ended}");
}

#[test]
fn the_ledger_serves_again_after_an_outage() {
    let world = World::create();
    let by = connection(Party::Agent, &world.root(&terms("alpha", 9)));
    let mut authority = world.authority();
    let waiting = wait(&mut authority, &by);
    world.set_down(true);
    assert_eq!(authority.check(), Err(Down));
    assert_eq!(read(&mut authority, &by, "alpha"), Err(Down));
    assert_eq!(deliver(&mut authority, waiting), Err(Down));
    assert!(world.faults.borrow().len() >= 3, "each failure is logged");
    // As the core does after an outage of a delivery.
    assert_eq!(authority.end(waiting), Ok(()));
    world.set_down(false);
    assert_eq!(read(&mut authority, &by, "alpha"), GIVEN);
    let waiting = wait(&mut authority, &by);
    assert_eq!(deliver(&mut authority, waiting), GIVEN);
    assert_eq!(authority.check(), Ok(()));
}

#[test]
fn no_record_and_no_fault_holds_what_was_handed_over() {
    const WITNESS: &str = "witness-93517";
    let world = World::create();
    let by = connection(Party::Agent, &world.root(&terms("alpha", 9)));
    let mut authority = world.authority();
    let waiting = wait(&mut authority, &by);
    let shown = authority.read(
        &by,
        &mailbox("alpha"),
        &message(),
        || Some(WITNESS),
        |code| code,
    );
    assert_eq!(shown, Ok(Judged::HandedOver(WITNESS)));
    let shown = authority.deliver(waiting, &message(), || Some(WITNESS), |code| code);
    assert_eq!(shown, Ok(Judged::HandedOver(WITNESS)));
    let ledger = std::fs::read(world.path()).expect("the ledger file");
    let holds = |text: &str| {
        ledger
            .windows(text.len())
            .any(|part| part == text.as_bytes())
    };
    assert!(!holds(WITNESS));
    // The search would find it: the message is named in the record.
    assert!(holds(message().as_str()));
    assert!(world.faults.borrow().is_empty());
}

#[test]
fn the_definition_has_one_action() {
    let definition = code_gateway_authority_handfest::definition();
    assert_eq!(definition.id(), "business-mail.code.v1");
    let text: serde_json::Value =
        serde_json::from_slice(code_gateway_authority_handfest::DEFINITION).expect("JSON");
    let actions = text["actions"].as_object().expect("actions");
    assert_eq!(actions.keys().collect::<Vec<_>>(), ["mail.code.read"]);
}
