# Handfest's mail cases that the gateway does not run

Written by `select.py`. 28 of the 196 cases run, with the steps that ask for a code, up to the first that opens a stream of messages. The others are left out for these reasons.

- It needs a stream of messages. The gateway has reads and waits alone.
  `read.headers`, `read.body`, `list.other-folder`, `wait.parts`, `push.places-freed`, `wait.end-found-late`, `wait.no-code`, `wait.unknown-folder`, `push.unknown-folder`, `push.ledger-fault`, `push.two`, `push.headers`, `push.body`, `push.preview`, `push.parts`, `push.other-folder`, `push.expired`, `push.expired-observation`, `push.expired-in-use`, `push.lapsed-in-use`, `push.clock-back-in-use`, `push.withheld-beside`, `push.calls`, `revoke.before-event`, `revoke.observation`, `revoke.use`, `revoke.later`, `age.at-limit`, `age.over`, `age.over-wall`, `idle.revoked`, `idle.revoked-child`, `idle.revoked-beside`, `idle.revoked-later`, `idle.expired`, `notice.lapse`, `notice.beside`, `notice.after-withheld`, `notice.after-ledger-fault`, `notice.late`, `notice.ledger-fault`, `notice.late-lapse`, `notice.calls.quiet`, `notice.revoked.quiet`, `notice.expired.quiet`, `notice.calls.busy`, `notice.revoked.busy`, `notice.expired.busy`, `notice.clock-back`, `notice.clock-back-late`, `notice.monotonic-back`.

- No step asks for one code of a mailbox: it lists, searches, follows a stream, reads other parts or names no mailbox.
  `read.preview`, `deny.revoked-observation`, `deny.later`, `list.code-only`, `list.headers`, `list.body-only`, `list.headers-only`, `list.other-field`, `list.needs-both`, `list.pages`, `list.cursor-foreign`, `list.cursor-revoked`, `list.cursor-calls`, `list.cursor-expired`, `list.bounds`, `list.unknown-folder`, `search.code`, `search.hidden-text`, `search.other-parts`, `revoke.observation-list`.

- Its grants name actions or facts that the gateway's definition does not have.
  `read.headers-only`, `read.body-only`, `deny.widened-child`, `wait.refused`, `wait.other-part`, `notice.arrivals`.

- It is about codes with letters. Swarmail finds digits alone: `every_reason_gives_the_one_refusal_and_a_record` stands in.
  `code.bounds`, `code.form`, `code.kinds`.

- It is about conditions on facts of the message. The gateway's definition has no facts.
  `list.empty-folder`, `notice.after-fact`.

- It is about conditions on facts of the message, such as its sender. The gateway's definition has no facts, so no grant can state one.
  `paired.reads.a`, `paired.reads.b`, `paired.lists.a`, `paired.lists.b`, `paired.waits.a`, `paired.waits.b`, `fact.missing.read`, `fact.missing.list`, `fact.missing.wait`, `fact.missing.push`, `fact.missing.wait-parts`, `fact.missing.push-parts`, `fact.unknown.read`, `fact.unknown.list`, `fact.unknown.wait`, `fact.unknown.push`, `fact.unknown.wait-parts`, `fact.unknown.push-parts`, `fact.unverified.read`, `fact.unverified.list`, `fact.unverified.wait`, `fact.unverified.push`, `fact.unverified.wait-parts`, `fact.unverified.push-parts`, `fact.stale.read`, `fact.stale.list`, `fact.stale.wait`, `fact.stale.push`, `fact.stale.wait-parts`, `fact.stale.push-parts`, `fact.producer.read`, `fact.producer.list`, `fact.producer.wait`, `fact.producer.push`, `fact.producer.wait-parts`, `fact.producer.push-parts`, `fact.other-message.read`, `fact.other-message.list`, `fact.other-message.wait`, `fact.other-message.push`, `fact.other-message.wait-parts`, `fact.other-message.push-parts`, `fact.condition.read`, `fact.condition.list`, `fact.condition.wait`, `fact.condition.parts`, `fact.condition.wait-parts`, `fact.condition.preview-event`, `fact.sender-domain`, `fact.dmarc`, `fact.senders.list`, `fact.fresh`.

- It is about the forms and aliases of mail addresses, or about tenants. The gateway takes a name of Swarmail and serves one tenant. `a_grant_reaches_no_mailbox_with_a_similar_name` and `a_request_without_an_accepted_form_is_judged_by_nobody` stand in.
  `id.domain-case`, `id.local-case`, `id.subaddress`, `id.trailing-dot`, `id.blank`, `id.percent`, `id.literal`, `id.quoted`, `id.unicode`, `id.look-alikes`, `id.idn-ascii`, `id.alias`, `id.second-mailbox`, `id.unknown`, `id.unknown-names`, `id.form-first`, `id.lengths`, `id.near`, `id.form`, `id.other-tenant`, `id.names`, `id.grant-address`, `id.grant-other-id`, `id.directory`.

- It is about the message format of Handfest's example server. The gateway has its own: `a_request_without_an_accepted_form_is_judged_by_nobody` stands in.
  `wire.unknown-member`, `wire.repeated-member`, `wire.array-shape`, `wire.unknown-operation`, `wire.states-caller`, `wire.states-tenant`, `wire.states-fact`.

- Its clocks do not agree. The gateway's limits on that are Handfest's own.
  `wait.clock-back`, `wait.monotonic-back`.

- It moves the clock inside a commit of Handfest, where the gateway has no part.
  `wait.withheld`.
