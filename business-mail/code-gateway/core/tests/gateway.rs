use std::time::Duration;

use code_gateway_contract::{
    AuthorityWorld, MailboxWorld, TestAuthority, TestAuthorityWorld, TestMailbox, TestMailboxWorld,
};
use code_gateway_core::{
    Answer, Code, Connection, Gateway, Limits, MailboxName, MessageId, Outlet, ReadRequest, WaitId,
    WaitRequest, WaitStart,
};

const LIMITS: Limits = Limits {
    longest_wait: Duration::from_secs(60),
    check_every: Duration::from_secs(1),
    overtime: Duration::from_secs(3),
    backlog: 200,
};

#[derive(Default)]
struct Sent(Vec<(WaitId, Answer)>);

impl Outlet for Sent {
    fn send(&mut self, wait: WaitId, answer: Answer) {
        self.0.push((wait, answer));
    }
}

struct World {
    authority: TestAuthorityWorld,
    mail: TestMailboxWorld,
    gateway: Gateway<TestAuthority, TestMailbox>,
    sent: Sent,
}

fn world() -> World {
    let (authority, mail) = (TestAuthorityWorld::default(), TestMailboxWorld::default());
    let gateway = Gateway::new(authority.authority(), mail.mailbox(), LIMITS).expect("up");
    let sent = Sent::default();
    World {
        authority,
        mail,
        gateway,
        sent,
    }
}

impl World {
    fn caller(&self, mailbox: &str, uses: u32) -> Connection {
        let mailbox = MailboxName::parse(mailbox).expect("a name");
        self.authority.permitted(&mailbox, uses)
    }

    fn read(&mut self, caller: &Connection, mailbox: &str, message: &str) -> Answer {
        self.gateway.read(caller, ReadRequest { mailbox, message })
    }

    fn start(&mut self, caller: &Connection, mailbox: &str, seconds: u64) -> WaitStart {
        let timeout = Duration::from_secs(seconds);
        let request = WaitRequest { mailbox, timeout };
        self.gateway.wait(caller, request, Duration::ZERO)
    }

    fn wait(&mut self, caller: &Connection, mailbox: &str) -> WaitId {
        match self.start(caller, mailbox, 10) {
            WaitStart::Waiting(id) => id,
            WaitStart::Answered(answer) => panic!("no wait but {answer:?}"),
        }
    }

    fn tick(&mut self, seconds: u64) -> Vec<(WaitId, Answer)> {
        let now = Duration::from_secs(seconds);
        while self.gateway.tick(now, &mut self.sent) {}
        std::mem::take(&mut self.sent.0)
    }
}

fn code(message: &MessageId, digits: &str) -> Answer {
    Answer::Code {
        message: message.clone(),
        code: Code::parse(digits).expect("a code"),
    }
}

#[test]
fn a_permitted_read_gives_the_one_code() {
    let mut world = world();
    let caller = world.caller("alpha", 2);
    let single = world.mail.accept("alpha", &["493817"]);
    let repeated = world.mail.accept("alpha", &["0042", "0042"]);
    let answer = world.read(&caller, "alpha", single.as_str());
    assert_eq!(answer, code(&single, "493817"));
    let answer = world.read(&caller, "alpha", repeated.as_str());
    assert_eq!(answer, code(&repeated, "0042"));
}

#[test]
fn every_reason_gives_the_one_refusal_and_a_record() {
    let mut world = world();
    let good = world.mail.accept("alpha", &["493817"]);
    let elsewhere = world.mail.accept("bravo", &["112233"]);
    let none = world.mail.accept("alpha", &[]);
    let several = world.mail.accept("alpha", &["1111", "2222"]);
    let letters = world.mail.accept("alpha", &["AB12CD"]);
    let unknown = "00000000-0000-7000-8000-ffffffffffff";
    let caller = world.caller("alpha", 100);
    let (used, revoked) = (world.caller("alpha", 0), world.caller("alpha", 5));
    world.authority.revoke(&revoked);
    let other = world.caller("bravo", 5);
    let unverified = world.authority.unverified();
    for (case, caller, message) in [
        ("message of another mailbox", &caller, elsewhere.as_str()),
        ("no code", &caller, none.as_str()),
        ("several codes", &caller, several.as_str()),
        ("letters", &caller, letters.as_str()),
        ("unknown message", &caller, unknown),
        ("used up", &used, good.as_str()),
        ("revoked", &revoked, good.as_str()),
        ("permission for another mailbox", &other, good.as_str()),
        ("unverified", &unverified, good.as_str()),
    ] {
        let before = world.authority.records();
        assert_eq!(
            world.read(caller, "alpha", message),
            Answer::Refused,
            "{case}"
        );
        assert_eq!(world.authority.records(), before + 1, "{case}");
    }
}

#[test]
fn a_request_without_an_accepted_form_is_judged_by_nobody() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    let good = world.mail.accept("alpha", &["493817"]);
    let id = good.as_str();
    let long = "a".repeat(129);
    let upper = id.to_uppercase();
    for mailbox in [
        "",
        "Alpha",
        " alpha",
        "alpha/bravo",
        "..",
        "alph\u{e4}",
        "a*",
        &long,
    ] {
        assert_eq!(
            world.read(&caller, mailbox, id),
            Answer::BadRequest,
            "{mailbox}"
        );
        let start = world.start(&caller, mailbox, 10);
        assert_eq!(start, WaitStart::Answered(Answer::BadRequest), "{mailbox}");
    }
    let braces = format!("{{{id}}}");
    for message in [
        "",
        "1",
        &id[1..],
        &id.replace('-', "0"),
        &braces,
        "../x",
        &upper,
    ] {
        // An ID of digits alone has the same form in both cases.
        if message == id {
            continue;
        }
        assert_eq!(
            world.read(&caller, "alpha", message),
            Answer::BadRequest,
            "{message}"
        );
    }
    for seconds in [0, 61] {
        let start = world.start(&caller, "alpha", seconds);
        assert_eq!(start, WaitStart::Answered(Answer::BadRequest), "{seconds}");
    }
    assert_eq!(world.authority.records(), 0);
}

#[test]
fn an_outage_is_unavailable_and_gives_no_code() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    let good = world.mail.accept("alpha", &["493817"]);
    world.mail.set_down(true);
    assert_eq!(
        world.read(&caller, "alpha", good.as_str()),
        Answer::Unavailable
    );
    let start = world.start(&caller, "alpha", 10);
    assert_eq!(start, WaitStart::Answered(Answer::Unavailable));
    world.mail.set_down(false);
    world.authority.set_down(true);
    assert_eq!(
        world.read(&caller, "alpha", good.as_str()),
        Answer::Unavailable
    );
    let start = world.start(&caller, "alpha", 10);
    assert_eq!(start, WaitStart::Answered(Answer::Unavailable));
    let (authority, mail) = (world.authority.authority(), world.mail.mailbox());
    world.mail.set_down(true);
    assert!(Gateway::new(authority, mail, LIMITS).is_err());
}

#[test]
fn a_wait_gets_the_first_code_that_arrives_after_it_opened() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    world.mail.accept("alpha", &["1111"]);
    let wait = world.wait(&caller, "alpha");
    assert_eq!(world.tick(1), []);
    world.mail.accept("bravo", &["2222"]);
    world.mail.accept("alpha", &[]);
    let first = world.mail.accept("alpha", &["3333"]);
    world.mail.accept("alpha", &["4444"]);
    assert_eq!(world.tick(2), [(wait, code(&first, "3333"))]);
    assert_eq!(world.authority.open_waits(), 0);
    assert_eq!(world.tick(20), [], "a wait is answered once");
}

#[test]
fn each_wait_of_a_mailbox_is_judged_for_itself() {
    let mut world = world();
    let (one, two) = (world.caller("alpha", 5), world.caller("alpha", 5));
    let (first, second) = (world.wait(&one, "alpha"), world.wait(&two, "alpha"));
    world.authority.revoke(&one);
    let message = world.mail.accept("alpha", &["3333"]);
    assert_eq!(world.tick(1), [(second, code(&message, "3333"))]);
    assert_eq!(world.tick(10), [(first, Answer::Ended)]);
}

#[test]
fn a_later_wait_does_not_get_an_earlier_message() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    let first = world.wait(&caller, "alpha");
    let message = world.mail.accept("alpha", &["3333"]);
    let second = world.wait(&caller, "alpha");
    assert_eq!(world.tick(1), [(first, code(&message, "3333"))]);
    assert_eq!(world.tick(10), [(second, Answer::Ended)]);
}

#[test]
fn a_wait_that_opens_while_a_message_is_pending_does_not_get_it() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    let first = world.wait(&caller, "alpha");
    let message = world.mail.accept("alpha", &["3333"]);
    world.mail.set_unreadable(true);
    let second = world.wait(&caller, "alpha");
    assert_eq!(world.tick(1), []);
    world.mail.set_unreadable(false);
    assert_eq!(world.tick(2), [(first, code(&message, "3333"))]);
    assert_eq!(world.tick(10), [(second, Answer::Ended)]);
}

#[test]
fn much_mail_is_offered_one_message_at_a_time() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    let wait = world.wait(&caller, "alpha");
    world.mail.accept("alpha", &[]);
    world.mail.accept("bravo", &["1111"]);
    let message = world.mail.accept("alpha", &["3333"]);
    let now = Duration::from_secs(1);
    assert!(world.gateway.tick(now, &mut world.sent));
    assert_eq!(world.sent.0, []);
    assert!(!world.gateway.tick(now, &mut world.sent));
    assert_eq!(world.sent.0, [(wait, code(&message, "3333"))]);
}

#[test]
fn much_mail_for_one_mailbox_does_not_delay_another() {
    let mut world = world();
    let (one, other) = (world.caller("alpha", 5), world.caller("bravo", 5));
    let (_first, second) = (world.wait(&one, "alpha"), world.wait(&other, "bravo"));
    for _ in 0..100 {
        world.mail.accept("alpha", &[]);
    }
    let message = world.mail.accept("bravo", &["3333"]);
    for _ in 0..2 {
        assert!(world.gateway.tick(Duration::from_secs(1), &mut world.sent));
    }
    assert_eq!(world.sent.0, [(second, code(&message, "3333"))]);
}

#[test]
fn a_wait_lasts_longer_while_mail_that_came_in_time_is_still_to_be_offered() {
    let mut world = world();
    let (caller, other) = (world.caller("alpha", 5), world.caller("bravo", 5));
    let (first, second) = (world.wait(&caller, "alpha"), world.wait(&other, "bravo"));
    for _ in 0..5 {
        world.mail.accept("alpha", &[]);
    }
    let message = world.mail.accept("alpha", &["3333"]);
    let mut once = |seconds| {
        world
            .gateway
            .tick(Duration::from_secs(seconds), &mut world.sent);
        std::mem::take(&mut world.sent.0)
    };
    assert_eq!(once(10), [(second, Answer::Ended)]);
    for _ in 0..4 {
        assert_eq!(once(11), []);
    }
    assert_eq!(once(12), [(first, code(&message, "3333"))]);

    let wait = world.wait(&caller, "alpha");
    for _ in 0..9 {
        world.mail.accept("alpha", &[]);
    }
    let mut once = |seconds| {
        world
            .gateway
            .tick(Duration::from_secs(seconds), &mut world.sent);
        std::mem::take(&mut world.sent.0)
    };
    assert_eq!(once(12), []);
    assert_eq!(
        once(13),
        [(wait, Answer::Unavailable)],
        "it did not see all"
    );
}

#[test]
fn a_backlog_has_a_limit_and_a_wait_that_missed_a_message_says_so() {
    let mut world = world();
    let (one, other) = (world.caller("alpha", 5), world.caller("bravo", 5));
    let (first, second) = (world.wait(&one, "alpha"), world.wait(&other, "bravo"));
    for _ in 0..200 {
        world.mail.accept("alpha", &[]);
    }
    world.mail.accept("alpha", &["1111"]);
    assert_eq!(world.tick(1), []);
    let third = world.wait(&one, "alpha");
    let expected = [
        (first, Answer::Unavailable),
        (second, Answer::Ended),
        (third, Answer::Ended),
    ];
    assert_eq!(world.tick(10), expected);
}

#[test]
fn a_wait_that_a_fault_of_the_authority_ended_does_not_say_that_nothing_came() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    let lost = world.wait(&caller, "alpha");
    world.authority.lose_waits();
    let sound = world.wait(&caller, "alpha");
    let expected = [(lost, Answer::Unavailable), (sound, Answer::Ended)];
    assert_eq!(world.tick(10), expected);
}

#[test]
fn a_message_that_cannot_be_read_holds_up_no_other_mailbox() {
    let mut world = world();
    let (one, other) = (world.caller("alpha", 5), world.caller("bravo", 5));
    let (first, second) = (world.wait(&one, "alpha"), world.wait(&other, "bravo"));
    let bad = world.mail.accept("alpha", &["1111"]);
    let later = world.mail.accept("alpha", &["2222"]);
    let good = world.mail.accept("bravo", &["3333"]);
    world.mail.set_unreadable_message(Some(&bad));
    assert_eq!(world.tick(1), []);
    assert_eq!(world.tick(2), [(second, code(&good, "3333"))]);
    assert_eq!(world.tick(3), [], "the order within a mailbox stays");
    world.mail.set_unreadable_message(None);
    assert_eq!(world.tick(4), [(first, code(&bad, "1111"))]);
    assert_ne!(bad, later);
}

#[test]
fn a_revoked_wait_is_answered_at_its_own_time() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    let wait = world.wait(&caller, "alpha");
    world.authority.revoke(&caller);
    assert_eq!(world.tick(1), []);
    assert_eq!(world.authority.open_waits(), 0, "it has ended without mail");
    world.mail.accept("alpha", &["3333"]);
    assert_eq!(world.tick(9), []);
    assert_eq!(world.tick(10), [(wait, Answer::Ended)]);
}

#[test]
fn a_wait_survives_an_outage_of_the_mail_server() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    let wait = world.wait(&caller, "alpha");
    world.mail.set_down(true);
    let message = world.mail.accept("alpha", &["3333"]);
    assert_eq!(world.tick(1), []);
    world.mail.set_down(false);
    assert_eq!(world.tick(2), [(wait, code(&message, "3333"))]);
    let wait = world.wait(&caller, "alpha");
    world.mail.set_down(true);
    assert_eq!(world.tick(10), [(wait, Answer::Unavailable)]);
}

#[test]
fn a_wait_whose_judgment_fails_says_nothing_and_goes_on() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    let wait = world.wait(&caller, "alpha");
    world.authority.set_down(true);
    world.mail.accept("alpha", &["3333"]);
    assert_eq!(world.tick(1), []);
    world.authority.set_down(false);
    assert_eq!(world.tick(2), []);
    let next = world.mail.accept("alpha", &["4444"]);
    assert_eq!(world.tick(3), [(wait, code(&next, "4444"))]);
}

#[test]
fn a_removed_message_and_a_closed_wait_are_passed_by() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    let (gone, stays) = (world.wait(&caller, "alpha"), world.wait(&caller, "alpha"));
    world.gateway.close(gone);
    world.gateway.close(gone);
    let removed = world.mail.accept("alpha", &["1111"]);
    world.mail.remove(&removed);
    let message = world.mail.accept("alpha", &["3333"]);
    assert_eq!(world.tick(1), [(stays, code(&message, "3333"))]);
}

#[test]
fn debug_forms_show_no_code_and_no_permission() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    let message = world.mail.accept("alpha", &["493817"]);
    let answer = world.read(&caller, "alpha", message.as_str());
    assert!(!format!("{answer:?}").contains("493817"));
    let caller = Connection {
        permission: "witness".into(),
        ..caller
    };
    assert!(!format!("{caller:?}").contains("witness"));
}

#[test]
fn revocations_are_looked_for_as_often_as_configured() {
    let mut world = world();
    let caller = world.caller("alpha", 5);
    world.wait(&caller, "alpha");
    let mut tick = |millis| {
        let now = Duration::from_millis(millis);
        world.gateway.tick(now, &mut world.sent);
        world.authority.open_waits()
    };
    assert_eq!(tick(100), 1);
    world.authority.revoke(&caller);
    assert_eq!((tick(1099), tick(1100)), (1, 0));
}
