use std::cell::{Cell, RefCell};
use std::rc::Rc;

use code_gateway_core::{
    Arrival, Authority, Connection, Down, Judged, Mailbox, MailboxName, MessageId, StoredMessage,
};

use crate::{AuthorityWorld, MailboxWorld};

struct Grant {
    mailbox: String,
    uses: u32,
    revoked: bool,
}

#[derive(Default)]
struct Book {
    grants: Vec<Grant>,
    /// The permission and the mailbox of each wait, or none once it ended.
    waits: Vec<Option<(String, String)>>,
    records: usize,
    down: bool,
    /// So many of the first waits ended by a fault.
    lost: usize,
}

/// Keeps grants in memory and verifies nothing. A permission is the number of a grant.
#[derive(Clone, Default)]
pub struct TestAuthority(Rc<RefCell<Book>>);

/// The world of a [`TestAuthority`].
#[derive(Clone, Default)]
pub struct TestAuthorityWorld(TestAuthority);

impl TestAuthority {
    fn judge<V, T>(
        &self,
        (permission, mailbox): (&str, &str),
        open: impl FnOnce() -> Option<V>,
        hand_over: impl FnOnce(V) -> T,
    ) -> Result<Judged<T>, Down> {
        if self.0.borrow().down {
            return Err(Down);
        }
        let opened = open();
        let mut book = self.0.borrow_mut();
        book.records += 1;
        let grant = usable(&mut book.grants, permission, mailbox);
        let Some((grant, value)) = grant.zip(opened) else {
            return Ok(Judged::Refused);
        };
        grant.uses -= 1;
        drop(book);
        Ok(Judged::HandedOver(hand_over(value)))
    }
}

fn usable<'a>(grants: &'a mut [Grant], permission: &str, mailbox: &str) -> Option<&'a mut Grant> {
    let grant = grants.get_mut(permission.parse::<usize>().ok()?)?;
    (grant.mailbox == mailbox && grant.uses > 0 && !grant.revoked).then_some(grant)
}

impl Authority for TestAuthority {
    type Wait = usize;

    fn read<V, T>(
        &mut self,
        connection: &Connection,
        mailbox: &MailboxName,
        _: &MessageId,
        open: impl FnOnce() -> Option<V>,
        hand_over: impl FnOnce(V) -> T,
    ) -> Result<Judged<T>, Down> {
        self.judge((&connection.permission, mailbox.as_str()), open, hand_over)
    }

    fn register(
        &mut self,
        connection: &Connection,
        mailbox: &MailboxName,
    ) -> Result<Judged<usize>, Down> {
        let mut book = self.0.borrow_mut();
        if book.down {
            return Err(Down);
        }
        let asked = (connection.permission.clone(), mailbox.as_str().to_string());
        if usable(&mut book.grants, &asked.0, &asked.1).is_none() {
            book.records += 1;
            return Ok(Judged::Refused);
        }
        book.waits.push(Some(asked));
        Ok(Judged::HandedOver(book.waits.len() - 1))
    }

    fn deliver<V, T>(
        &mut self,
        wait: usize,
        _: &MessageId,
        open: impl FnOnce() -> Option<V>,
        hand_over: impl FnOnce(V) -> T,
    ) -> Result<Judged<T>, Down> {
        let asked = self.0.borrow().waits[wait].clone();
        let Some((permission, mailbox)) = asked else {
            return Ok(Judged::Refused);
        };
        self.judge((&permission, &mailbox), open, hand_over)
    }

    fn check(&mut self) -> Result<(), Down> {
        let mut book = self.0.borrow_mut();
        if book.down {
            return Err(Down);
        }
        let Book { grants, waits, .. } = &mut *book;
        for wait in waits {
            wait.take_if(|(permission, mailbox)| usable(grants, permission, mailbox).is_none());
        }
        Ok(())
    }

    fn end(&mut self, wait: usize) -> Result<(), Down> {
        let mut book = self.0.borrow_mut();
        book.waits[wait] = None;
        if wait < book.lost { Err(Down) } else { Ok(()) }
    }
}

impl TestAuthorityWorld {
    /// Ends every open wait by a fault of the authority.
    pub fn lose_waits(&self) {
        let mut book = self.0.0.borrow_mut();
        book.lost = book.waits.len();
        book.waits.fill(None);
    }

    /// How many waits are registered and have not ended.
    #[must_use]
    pub fn open_waits(&self) -> usize {
        self.0.0.borrow().waits.iter().flatten().count()
    }
}

impl AuthorityWorld for TestAuthorityWorld {
    type Authority = TestAuthority;

    fn authority(&self) -> TestAuthority {
        self.0.clone()
    }

    fn permitted(&self, mailbox: &MailboxName, uses: u32) -> Connection {
        let mut book = self.0.0.borrow_mut();
        book.grants.push(Grant {
            mailbox: mailbox.as_str().into(),
            uses,
            revoked: false,
        });
        Connection {
            caller: "agent".into(),
            permission: (book.grants.len() - 1).to_string(),
        }
    }

    fn unverified(&self) -> Connection {
        Connection {
            caller: "agent".into(),
            permission: "none".into(),
        }
    }

    fn revoke(&self, connection: &Connection) {
        let number: usize = connection.permission.parse().expect("a grant");
        self.0.0.borrow_mut().grants[number].revoked = true;
    }

    fn records(&self) -> usize {
        self.0.0.borrow().records
    }

    fn set_down(&self, down: bool) {
        self.0.0.borrow_mut().down = down;
    }
}

#[derive(Default)]
struct Shelf {
    messages: Vec<(MessageId, StoredMessage)>,
    down: Cell<bool>,
    unreadable: Cell<bool>,
    unreadable_message: Option<MessageId>,
}

/// Keeps messages in memory.
pub struct TestMailbox {
    shelf: Rc<RefCell<Shelf>>,
    /// How many messages were given or are older than the observation.
    given: Option<usize>,
}

/// The world of a [`TestMailbox`].
#[derive(Clone, Default)]
pub struct TestMailboxWorld(Rc<RefCell<Shelf>>);

impl TestMailboxWorld {
    /// Makes the messages unreadable while the arrivals are still told, or readable again.
    pub fn set_unreadable(&self, unreadable: bool) {
        self.0.borrow().unreadable.set(unreadable);
    }

    /// Makes one message unreadable, or none.
    pub fn set_unreadable_message(&self, id: Option<&MessageId>) {
        self.0.borrow_mut().unreadable_message = id.cloned();
    }

    /// Removes a message, as a mail server may at any time.
    pub fn remove(&self, id: &MessageId) {
        let mut shelf = self.0.borrow_mut();
        let entry = shelf.messages.iter_mut().find(|(known, _)| known == id);
        // The place stays, so that the arrivals keep their order.
        entry.expect("a message").1.mailbox = String::new();
    }
}

impl Mailbox for TestMailbox {
    fn message(&self, id: &MessageId) -> Result<Option<StoredMessage>, Down> {
        let shelf = self.shelf.borrow();
        let unreadable = shelf.unreadable.get() || shelf.unreadable_message.as_ref() == Some(id);
        if shelf.down.get() || unreadable {
            return Err(Down);
        }
        let mut messages = shelf.messages.iter();
        let found = messages.find(|(known, stored)| known == id && !stored.mailbox.is_empty());
        Ok(found.map(|(_, stored)| stored.clone()))
    }

    fn arrivals(&mut self) -> Result<Vec<Arrival>, Down> {
        let shelf = self.shelf.borrow();
        if shelf.down.get() {
            return Err(Down);
        }
        let from = self.given.replace(shelf.messages.len());
        let new = &shelf.messages[from.unwrap_or(shelf.messages.len())..];
        let arrival = |(id, stored): &(MessageId, StoredMessage)| Arrival {
            mailbox: stored.mailbox.clone(),
            message: id.clone(),
        };
        Ok(new.iter().map(arrival).collect())
    }
}

impl MailboxWorld for TestMailboxWorld {
    type Mailbox = TestMailbox;

    fn mailbox(&self) -> TestMailbox {
        TestMailbox {
            shelf: self.0.clone(),
            given: None,
        }
    }

    fn accept(&self, mailbox: &str, codes: &[&str]) -> MessageId {
        let mut shelf = self.0.borrow_mut();
        let id = format!("00000000-0000-7000-9000-{:012x}", shelf.messages.len());
        let id = MessageId::parse(&id).expect("an ID");
        let stored = StoredMessage {
            mailbox: mailbox.into(),
            codes: codes.iter().map(ToString::to_string).collect(),
        };
        shelf.messages.push((id.clone(), stored));
        id
    }

    fn set_down(&self, down: bool) {
        self.0.borrow().down.set(down);
    }

    fn settle(&self, _: &mut TestMailbox) {}
}
