//! The doubles of the core's tests keep the contracts that the real adapters keep.

use code_gateway_contract::{
    TestAuthorityWorld, TestMailboxWorld, authority_contract, mailbox_contract,
};

#[test]
fn the_test_authority_keeps_the_contract() {
    authority_contract(TestAuthorityWorld::default);
}

#[test]
fn the_test_mailbox_keeps_the_contract() {
    mailbox_contract(TestMailboxWorld::default);
}
