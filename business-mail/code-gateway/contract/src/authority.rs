use std::cell::Cell;

use code_gateway_core::{Authority, Connection, Judged, MailboxName, MessageId};

/// A place in which an authority can be tested.
pub trait AuthorityWorld {
    type Authority: Authority;

    fn authority(&self) -> Self::Authority;
    /// A connection that may read `mailbox` this many times.
    fn permitted(&self, mailbox: &MailboxName, uses: u32) -> Connection;
    /// A connection with a permission that does not verify.
    fn unverified(&self) -> Connection;
    /// Revokes the permission of a connection.
    fn revoke(&self, connection: &Connection);
    /// How many decisions are recorded, read past the authority.
    fn records(&self) -> usize;
    /// Makes the authority's storage fail, or work again.
    fn set_down(&self, down: bool);
}

fn mailbox(name: &str) -> MailboxName {
    MailboxName::parse(name).expect("a mailbox name")
}

fn message(last: u8) -> MessageId {
    MessageId::parse(&format!("00000000-0000-7000-8000-0000000000{last:02x}")).expect("an ID")
}

/// Runs every rule of [`Authority`]. Each call of `world` gives an empty world.
pub fn authority_contract<W: AuthorityWorld>(world: impl Fn() -> W) {
    permitted_read_is_recorded_before_its_one_hand_over(&world());
    nothing_opened_is_a_recorded_refusal(&world());
    refused_reads_hand_nothing_over_and_are_recorded(&world());
    used_up_limit_refuses(&world());
    wait_is_judged_for_each_message(&world());
    revoked_wait_hands_nothing_over(&world());
    ended_wait_hands_nothing_over(&world());
    registering_is_refused_without_a_permission(&world());
    outage_hands_nothing_over(&world());
}

fn permitted_read_is_recorded_before_its_one_hand_over<W: AuthorityWorld>(world: &W) {
    let alpha = mailbox("alpha");
    let caller = world.permitted(&alpha, 5);
    let (opened, before) = (Cell::new(0), world.records());
    let open = || {
        opened.set(opened.get() + 1);
        Some("value")
    };
    let hand_over = |value| (value, world.records());
    let read = world
        .authority()
        .read(&caller, &alpha, &message(1), open, hand_over);
    assert_eq!(
        read,
        Ok(Judged::HandedOver(("value", before + 1))),
        "the hand-over has to run after the decision is recorded"
    );
    assert_eq!((opened.get(), world.records()), (1, before + 1));
}

fn nothing_opened_is_a_recorded_refusal<W: AuthorityWorld>(world: &W) {
    let alpha = mailbox("alpha");
    let caller = world.permitted(&alpha, 1);
    let mut authority = world.authority();
    let before = world.records();
    let read = authority.read(&caller, &alpha, &message(1), || None::<()>, |()| never());
    assert_eq!(read, Ok(Judged::Refused));
    assert_eq!(world.records(), before + 1);
    // It has used up nothing.
    let read = authority.read(&caller, &alpha, &message(1), || Some(()), |()| ());
    assert_eq!(read, Ok(Judged::HandedOver(())));
}

fn refused_reads_hand_nothing_over_and_are_recorded<W: AuthorityWorld>(world: &W) {
    let (alpha, bravo) = (mailbox("alpha"), mailbox("bravo"));
    let revoked = world.permitted(&alpha, 5);
    let elsewhere = world.permitted(&bravo, 5);
    world.revoke(&revoked);
    let mut authority = world.authority();
    for (case, caller) in [
        ("unverified", world.unverified()),
        ("revoked", revoked),
        ("another mailbox", elsewhere),
    ] {
        let before = world.records();
        let read = authority.read(&caller, &alpha, &message(1), || Some(()), |()| never());
        assert_eq!(read, Ok(Judged::Refused), "{case}");
        assert_eq!(world.records(), before + 1, "{case}");
    }
}

fn used_up_limit_refuses<W: AuthorityWorld>(world: &W) {
    let alpha = mailbox("alpha");
    let caller = world.permitted(&alpha, 1);
    let mut authority = world.authority();
    let mut read = || authority.read(&caller, &alpha, &message(1), || Some(()), |()| ());
    assert_eq!(read(), Ok(Judged::HandedOver(())));
    assert_eq!(read(), Ok(Judged::Refused));
}

fn registered<A: Authority>(authority: &mut A, by: &Connection, of: &MailboxName) -> A::Wait {
    match authority.register(by, of) {
        Ok(Judged::HandedOver(wait)) => wait,
        Ok(Judged::Refused) | Err(_) => panic!("the wait did not open"),
    }
}

fn wait_is_judged_for_each_message<W: AuthorityWorld>(world: &W) {
    let alpha = mailbox("alpha");
    let caller = world.permitted(&alpha, 2);
    let mut authority = world.authority();
    let wait = registered(&mut authority, &caller, &alpha);
    for number in 1..=2 {
        let before = world.records();
        let hand_over = |()| world.records();
        let sent = authority.deliver(wait, &message(number), || Some(()), hand_over);
        assert_eq!(sent, Ok(Judged::HandedOver(before + 1)), "{number}");
    }
    let sent = authority.deliver(wait, &message(3), || Some(()), |()| never());
    assert_eq!(sent, Ok(Judged::Refused), "each message counts as one use");
}

fn revoked_wait_hands_nothing_over<W: AuthorityWorld>(world: &W) {
    let alpha = mailbox("alpha");
    let caller = world.permitted(&alpha, 5);
    let mut authority = world.authority();
    let wait = registered(&mut authority, &caller, &alpha);
    world.revoke(&caller);
    // Without a check in between: the delivery itself has to see it.
    let sent = authority.deliver(wait, &message(1), || Some(()), |()| never());
    assert_eq!(sent, Ok(Judged::Refused));
    assert_eq!(authority.check(), Ok(()));
    let sent = authority.deliver(wait, &message(2), || Some(()), |()| never());
    assert_eq!(sent, Ok(Judged::Refused));
}

fn ended_wait_hands_nothing_over<W: AuthorityWorld>(world: &W) {
    let alpha = mailbox("alpha");
    let caller = world.permitted(&alpha, 5);
    let mut authority = world.authority();
    let wait = registered(&mut authority, &caller, &alpha);
    let other = registered(&mut authority, &caller, &alpha);
    assert_eq!(authority.end(wait), Ok(()));
    assert_eq!(authority.end(wait), Ok(()));
    let sent = authority.deliver(wait, &message(1), || Some(()), |()| never());
    assert_eq!(sent, Ok(Judged::Refused));
    let sent = authority.deliver(other, &message(1), || Some(()), |()| ());
    assert_eq!(sent, Ok(Judged::HandedOver(())), "only the named wait ends");
}

fn registering_is_refused_without_a_permission<W: AuthorityWorld>(world: &W) {
    let (alpha, bravo) = (mailbox("alpha"), mailbox("bravo"));
    let revoked = world.permitted(&alpha, 5);
    let elsewhere = world.permitted(&bravo, 5);
    world.revoke(&revoked);
    let mut authority = world.authority();
    for caller in [world.unverified(), revoked, elsewhere] {
        let before = world.records();
        let registered = authority.register(&caller, &alpha);
        assert!(matches!(registered, Ok(Judged::Refused)));
        assert_eq!(world.records(), before + 1);
    }
}

fn outage_hands_nothing_over<W: AuthorityWorld>(world: &W) {
    let alpha = mailbox("alpha");
    let caller = world.permitted(&alpha, 5);
    let mut authority = world.authority();
    let wait = registered(&mut authority, &caller, &alpha);
    world.set_down(true);
    let read = authority.read(&caller, &alpha, &message(1), || Some(()), |()| never());
    assert!(read.is_err());
    let sent = authority.deliver(wait, &message(1), || Some(()), |()| never());
    assert!(sent.is_err());
    assert!(authority.register(&caller, &alpha).is_err());
    assert!(authority.check().is_err());
    world.set_down(false);
    let read = authority.read(&caller, &alpha, &message(1), || Some(()), |()| ());
    assert_eq!(read, Ok(Judged::HandedOver(())));
}

fn never() {
    panic!("a refused call handed something over");
}
