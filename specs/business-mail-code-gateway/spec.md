# Business-mail code-only gateway

Issues [#447](https://github.com/feedback-loop-ai/swarmail/issues/447) and
[#448](https://github.com/feedback-loop-ai/swarmail/issues/448) · Baseline `80a5585c` · Draft

Decision: 0160 — [Code-only gateway](../../docs/decisions/0160-business-mail-code-gateway.md)
(accepted 2026-12-25).

## What and why

An agent often needs one login code and nothing else from a mailbox. The gateway stands in front of
an unmodified Swarmail. It checks a signed Handfest permission on every read and every delivery, and
hands over the code alone. All mail and keys in this slice are synthetic, and all listeners are on
loopback.

## Requirements

- **G-01 Whole answer.** A permitted read answers with the message ID and one code. Nothing else of
  the message, of Swarmail's reply or of the permission is in the answer.
- **G-02 The code.** The code is one that Swarmail stored at ingest: 4 to 10 ASCII digits. The
  gateway extracts nothing itself. It gives a code only if the message has exactly one distinct code.
- **G-03 One refusal.** A wrong signer, actor or mailbox, a widened permission, an ended or revoked
  permission, a used-up limit, an unknown message, a message of another mailbox, and a message with
  no code or several codes all give the same answer, byte for byte. The records tell them apart.
- **G-04 Outage.** If Swarmail or the ledger cannot answer, the gateway says `unavailable` and
  gives no code. A request it cannot parse is a `bad_request`, before any permission is judged. If
  the ledger fails while a message is offered to a wait, the wait says nothing then and goes on
  without that message. An answer at that moment would tell that a message has come. A wait keeps its
  place until it is answered, even if its permission ended before, for the same reason.
- **G-05 Identity.** The caller and its signing root come from the gateway's configuration and the
  authenticated connection. No name in a request, a mail header or a mail body sets them.
- **G-06 Narrowing.** A permission can be passed on with less authority. A child that adds a
  mailbox, an action, time or uses is refused.
- **G-07 Wait.** A wait is registered before the first look at the mailbox, so a message that
  arrives in between is not lost. Permission is judged again for each message.
- **G-08 Revocation of a wait.** After a revocation is stored, no later message is handed over. The
  registered wait ends within the configured maximum revocation age, also if no mail arrives. The
  caller hears of it at the time that it asked to wait for, and not before: an earlier answer would
  tell a caller whose limit is used up that a message with a code has come.
- **G-09 Records.** Each decision, permitted or refused, leaves one Handfest record. No record or
  log line holds a code, a subject, an address from a message or a body.
- **G-10 Both interfaces.** REST and MCP give the same decisions through one shared path. The
  gateway offers a read and a wait. It has no list, search, link, body, export or send.
- **G-11 The only way in.** The agent of the test can reach the gateway and not Swarmail. A test
  shows that Swarmail's ports refuse it, and that the same request from outside its confinement
  succeeds, so the refusal is not a broken test.
- **G-12 Unmodified Swarmail.** No file under `src/` changes, and neither does Swarmail's
  `Cargo.toml` or `Cargo.lock`. The gateway uses published interfaces only.
- **G-13 Abstractions.** The core of the gateway depends on interfaces that it defines itself, and on
  neither Handfest nor Swarmail. No type of either appears in the core or in its interfaces. One
  adapter implements each interface, and only the program that puts them together names both. A test
  reads the dependency graph and fails if the core reaches a Handfest crate or an HTTP client.
- **G-14 No open authority.** The gateway does not start without an authority. An authority that
  permits without checking exists in test code alone, and no release build can select one.
- **G-15 Turns.** Callers have their turns, and so have mailboxes, so many requests or much mail of
  one do not keep the others waiting for long. Between two requests the gateway looks at mail for up
  to 50 milliseconds, so slow requests delay a code and do not hide it. A wait whose time is over
  lasts up to 5 seconds longer while mail that came for it is still to be looked at. If some is left
  then, the answer is `unavailable` and not `ended`. At most 4,096 messages of one mailbox stand in
  line. A wait that misses one because of that limit ends as `unavailable` too. That holds for every
  wait of the mailbox, whether the mail has a code or not.

## Structure

| Part | Holds | Depends on |
| --- | --- | --- |
| Core | Requests, the one refusal, the choice of a code, the course of a read and a wait, and the two interfaces | Neither product |
| Authority adapter | The `Authority` interface over Handfest's resource and wait gates | Core, Handfest crates |
| Mailbox adapter | The `Mailbox` interface over Swarmail's published interfaces | Core, an HTTP client |
| Program | Configuration, REST and MCP, and the choice of the adapters | All of the above |
| Test kit | Real grants and a real Swarmail for the tests. Only development dependencies name it | Authority adapter, Handfest crates |

- **`Authority`** judges one read, or one event of a registered wait. The core does not get a yes that
  it could use later. It gives the authority the hand-over as a call that runs at most once, only on
  a permit, and only after the decision is recorded. Without that rule a revocation could fall
  between the decision and the use.
- **`Mailbox`** gives the codes that are stored for one message, and the arrivals in one mailbox.

Each interface has one set of contract tests. The real adapter and the double that the core's tests
use both have to pass it.

## What this does not show

- That a code is genuine, current or unused. The signed-fact contract of #447 answers who attested a
  code. The gateway does not repeat that check, and says only what Swarmail stored.
- That an agent with another way to Swarmail is limited. Swarmail does not authenticate callers.
- Anything about real mailboxes, or the rest of the mail profile `mail.access.v1`.
- That a wait gives only what was sent after it opened. Mail takes time, and Swarmail shows a message
  a moment after it took it. A code that was on its way when the wait opened counts as the next one.
- That a wait which ends has missed nothing. A message that came while the ledger failed is passed
  by, and the wait can still end normally. The same holds for one that Swarmail has not shown yet.
- That a code in every message is found. A message whose reply from Swarmail is longer than 8 MiB, or
  takes longer than a tenth of the maximum revocation age (at most 5 seconds) while Swarmail is well,
  counts as one without a code. Otherwise one mail could stop the gateway for everybody.
- That a mail server which hangs is noticed at once. A read says `unavailable`. A wait can still end
  normally until Swarmail has been silent for 20 seconds.
- That the gateway can always be reached. The number of connections is bounded, and one that sends no
  whole request is closed after at most 10 seconds. A local program without a token can still take
  those places again and again. New callers then wait, while open waits and the ledger go on.
- That every request is served. One that stands in line for 8 seconds more than the longest wait is
  answered `unavailable`, for example behind seven others while Swarmail hangs.
- That timing hides everything. A slow reply can hint at how much mail there is.

## Acceptance

- [x] Every requirement but G-12 has a test, and each fault that was put in on purpose made one fail.
  G-12 is about the change that brings the gateway, and its diff shows it.
- [x] The Handfest mail cases that concern codes alone run against the gateway, with the cases left
  out listed and a reason for each.
- [x] Witness strings in the sender, subject, text, HTML, links, headers and attachments of each
  message appear in no answer, record or log.
- [x] A confined agent gets its code through the gateway, and Swarmail's ports refuse it.
- [ ] Swarmail's own gates and the gateway's `fmt`, `clippy`, tests and license check pass.

## Open points

1. **Dependency.** The operator confirmed `handfest-core`, `handfest-ledger`, `handfest-pep` and
   `handfest-anchors` for the authority adapter on 2026-12-25, pinned to Handfest `b70e4a03`. The pin
   moved to `32123d8f` on 2026-12-26, for the fix of RUSTSEC-2026-0620. No other part uses them. The
   last one checks the signature of a stored revocation: without it every call fails once a revocation
   is stored.
2. **Confinement for G-11.** A network namespace needs rights that CI may not give. If it does not,
   the test must be reported as not run there, never as passed.
3. **Code format.** Handfest's mail cases allow letters and 12 characters. Swarmail stores digits
   alone, so cases with other codes are left out. `left-out.md` beside the cases lists all of them.
4. **How arrivals are observed.** Swarmail's waits return on an existing match, so a wait must not
   hand over the same message twice, nor miss the second of two that arrive together.
