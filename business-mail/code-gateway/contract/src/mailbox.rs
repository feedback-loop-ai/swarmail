use code_gateway_core::{Arrival, Down, Mailbox, MessageId};

/// A place in which a mailbox can be tested.
pub trait MailboxWorld {
    type Mailbox: Mailbox;

    fn mailbox(&self) -> Self::Mailbox;
    /// Has the mail server accept a message with these codes, and gives its ID.
    fn accept(&self, mailbox: &str, codes: &[&str]) -> MessageId;
    /// Makes the mail server unreachable, or reachable again with what it had stored. It still
    /// accepts messages while the adapter cannot reach it.
    fn set_down(&self, down: bool);
    /// Waits, within a bound, until the adapter can have seen everything that was accepted, or that
    /// the server is down.
    fn settle(&self, mailbox: &mut Self::Mailbox);
}

/// Runs every rule of [`Mailbox`]. Each call of `world` gives an empty world.
pub fn mailbox_contract<W: MailboxWorld>(world: impl Fn() -> W) {
    stored_messages_are_given_as_stored(&world());
    each_arrival_is_given_once_in_order(&world());
    outage_is_told_and_repaired(&world());
}

fn stored_messages_are_given_as_stored<W: MailboxWorld>(world: &W) {
    let store = world.mailbox();
    let one = world.accept("alpha", &["493817"]);
    let none = world.accept("bravo", &[]);
    let stored = store.message(&one).expect("up").expect("stored");
    assert_eq!(
        (&*stored.mailbox, stored.codes),
        ("alpha", vec!["493817".to_string()])
    );
    let stored = store.message(&none).expect("up").expect("stored");
    assert_eq!((&*stored.mailbox, stored.codes.len()), ("bravo", 0));
    let unknown = MessageId::parse("00000000-0000-7000-8000-ffffffffffff").expect("an ID");
    assert_eq!(store.message(&unknown), Ok(None));
}

fn each_arrival_is_given_once_in_order<W: MailboxWorld>(world: &W) {
    world.accept("alpha", &["111111"]);
    let mut store = world.mailbox();
    world.accept("alpha", &["555555"]);
    world.settle(&mut store);
    assert_eq!(store.arrivals(), Ok(Vec::new()), "nothing older is given");
    let sent = [
        ("alpha", "222222"),
        ("bravo", "333333"),
        ("alpha", "444444"),
    ];
    let sent = sent.map(|(mailbox, code)| Arrival {
        mailbox: mailbox.into(),
        message: world.accept(mailbox, &[code]),
    });
    world.settle(&mut store);
    assert_eq!(store.arrivals(), Ok(sent.to_vec()));
    assert_eq!(store.arrivals(), Ok(Vec::new()), "each is given once");
}

fn outage_is_told_and_repaired<W: MailboxWorld>(world: &W) {
    let mut store = world.mailbox();
    assert_eq!(store.arrivals(), Ok(Vec::new()));
    let seen = world.accept("alpha", &["111111"]);
    world.settle(&mut store);
    assert_eq!(store.arrivals().map(|arrivals| arrivals.len()), Ok(1));
    world.set_down(true);
    world.settle(&mut store);
    assert_eq!(store.message(&seen), Err(Down));
    assert_eq!(store.arrivals(), Err(Down));
    let missed = Arrival {
        mailbox: "alpha".into(),
        message: world.accept("alpha", &["222222"]),
    };
    world.set_down(false);
    world.settle(&mut store);
    assert_eq!(
        store.arrivals(),
        Ok(vec![missed]),
        "what was missed, and nothing twice"
    );
}
