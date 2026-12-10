// The stream view, executed: the served `/` page and its own script against
// a real server. Rows, newest first; the new mark; pause and resume with the
// paused count; the content and inbox filters; the inspector's code, history
// gaps and the confirmed clear, the page's only write.
'use strict';
const { run, check, until, sleep, openPage, rowsOf, rowWith } = require('./harness.js');

const INVOICE = 'From: c@x.io\r\nSubject: Invoice\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nsee attached\r\n--b\r\nContent-Type: application/pdf\r\nContent-Disposition: attachment; filename="inv.pdf"\r\n\r\npdf\r\n--b--';

run('stream', async ({ origin, send }) => {
  await send('alpha', 'From: a@x.io\r\nSubject: Sign in\r\n\r\nYour code is 482913');
  await send('beta', 'From: b@x.io\r\nSubject: Confirm\r\n\r\nConfirm at https://app.example/v?t=1');
  await send('gamma', INVOICE);

  const page = await openPage(origin, '/');
  const { q, byId, log } = page;
  check(page.byId('view').dataset.view === 'stream', '`/` serves the stream view');
  await until(() => q('baseline') && rowsOf(page).length === 3, 'the first scan paints three rows');
  check(log.filter((l) => l.startsWith('SSE')).length === 1 && log.includes('SSE /api/v1/feed'), 'one EventSource, on the store-wide feed');
  check(rowsOf(page)[0].textContent.includes('Invoice'), 'newest first');
  check(rowsOf(page).every((r) => !r.classList.contains('is-new')), 'mail already stored at load carries no new mark');
  const beta = rowWith(page, 'Confirm');
  check(beta.textContent.includes('beta') && beta.textContent.includes('b@x.io') && beta.textContent.includes('https://app.example/v?t=1'), 'a row shows the inbox, sender, subject and link chip');
  check(rowWith(page, 'Sign in').textContent.includes('482913'), 'a row shows the code chip');
  const paletteSlots = (name) => rowsOf(page).filter((r) => r.find((n) => n.className === 'ibox-name' && n.textContent === name)).map((r) => r.find((n) => /^dot ib-\d+$/.test(n.className)).className);
  check(['alpha', 'beta', 'gamma'].every((name) => paletteSlots(name).length === 1), 'each row carries a palette class for its inbox beside the name in text');
  const paletteOf = q('paletteOf');
  await until(() => byId('reader-body').textContent.includes('Invoice'), 'the newest mail opens in the inspector');

  // Pause holds the list still; arrivals are counted and painted on resume.
  const pause = byId('pause');
  await until(() => !pause.disabled, 'pause is offered after the first scan');
  pause.click();
  check(pause.attributes['aria-pressed'] === 'true', 'pressing pause marks it pressed');
  await send('alpha', 'From: a@x.io\r\nSubject: Second code\r\n\r\nYour code is 111222');
  await send('delta', 'From: d@x.io\r\nSubject: New inbox\r\n\r\nhello');
  await until(() => pause.lastChild.textContent === 'Paused · 2 new', 'the paused count covers both inboxes');
  check(rowsOf(page).length === 3, 'the painted list holds still while paused');
  pause.click();
  await until(() => rowsOf(page).length === 5, 'resume paints every mail that arrived while paused');
  check(rowsOf(page).filter((r) => r.classList.contains('is-new')).length === 2, 'the two arrivals carry the new mark');
  check(pause.attributes['aria-pressed'] === 'false' && pause.lastChild.textContent === 'Live', 'resume returns to Live');
  check(paletteSlots('alpha').length === 2 && paletteSlots('alpha').every((c) => c === 'dot ' + paletteOf('alpha')), 'one inbox keeps one colour across its rows');

  // Live arrival without a pause.
  await send('epsilon', 'From: e@x.io\r\nSubject: Live one\r\n\r\nplain');
  await until(() => rowWith(page, 'Live one') && rowsOf(page)[0] === rowWith(page, 'Live one'), 'a live arrival lands on top');
  check(rowWith(page, 'Live one').classList.contains('is-new'), 'and is marked new');

  // Content filters, inbox chips (a union) and Show all.
  const filter = (f) => page.root.find((n) => n.dataset.filter === f);
  filter('code').click();
  check(rowsOf(page).length === 2 && rowsOf(page).every((r) => r.textContent.match(/482913|111222/)), 'has a code keeps only mail with a code');
  filter('code').click();
  filter('link').click();
  check(rowsOf(page).length === 1 && rowsOf(page)[0].textContent.includes('Confirm'), 'has a link keeps only mail with a link');
  filter('link').click();
  filter('attachment').click();
  check(rowsOf(page).length === 1 && rowsOf(page)[0].textContent.includes('Invoice'), 'has an attachment keeps only mail with an attachment');
  filter('attachment').click();
  check(rowsOf(page).length === 6, 'turning a filter off restores the rows');
  const chips = byId('inbox-chips');
  await until(() => chips.childNodes.length === 5, 'one chip per inbox');
  chips.childNodes.find((c) => c.textContent.startsWith('beta')).click();
  check(rowsOf(page).length === 1 && rowsOf(page)[0].textContent.includes('Confirm'), 'an inbox chip shows that inbox only');
  chips.childNodes.find((c) => c.textContent.startsWith('alpha')).click();
  check(rowsOf(page).length === 3, 'two chips show both inboxes');
  byId('clear-filters').click();
  check(rowsOf(page).length === 6, 'Show all restores every row');

  // The inspector: the code in large type, the inbox history with gaps.
  rowWith(page, 'Second code').click();
  check(q('panes.dataset.pane') === 'reader', 'a row opens the inspector pane (one pane at a time on a phone)');
  await until(() => q('history.inbox') === 'alpha' && q('history.items.length') === 2, 'the inbox history loads both alpha mails');
  await until(() => byId('reader-body').find((n) => n.className === 'gap tnum' && n.textContent.startsWith('+')), 'the history shows the time between stored receipts');
  const body = byId('reader-body');
  check(body.find((n) => n.className === 'codebox' && n.textContent.includes('111222')), 'the code in large type with copy');
  for (const tab of ['Preview', 'Text', 'Deliverability', 'For your test']) {
    check(body.find((n) => n.tagName === 'button' && n.textContent.startsWith(tab)), 'the reader tab ' + tab + ' is offered');
  }
  byId('back').click();
  check(q('panes.dataset.pane') === 'stream', 'back returns to the stream pane');
  rowWith(page, 'Confirm').click();
  await until(() => byId('reader-body').find((n) => n.textContent === 'https://app.example/v?t=1'), 'the link shows as text');
  const linkNode = byId('reader-body').find((n) => n.textContent === 'https://app.example/v?t=1' && n.tagName !== '#text');
  check(linkNode && linkNode.tagName !== 'a' && linkNode.href === undefined, 'a link from a mail is not clickable');

  // The confirmed clear of the open inbox is the one write.
  rowWith(page, 'Second code').click();
  await until(() => q('history.inbox') === 'alpha' && q('history.total') === 2, 'alpha is open again');
  const slot = byId('clear-slot');
  await until(() => slot.textContent.includes('Clear inbox'), 'clear is offered');
  slot.find((n) => n.tagName === 'button' && n.textContent === 'Clear inbox').click();
  check(slot.textContent.includes('Clear 2 from alpha?'), 'the confirmation names the inbox and count');
  check(!log.some((l) => l.startsWith('DELETE')), 'nothing is deleted before the confirmation');
  slot.find((n) => n.tagName === 'button' && n.textContent === 'Clear').click();
  await until(() => log.includes('DELETE /api/v1/inboxes/alpha/messages'), 'one DELETE for the open inbox');
  // The log records the DELETE when the page sends it, not when the server
  // has answered, so wait on the server's own inbox list.
  const cleared = async () => !(await (await fetch(origin + '/api/v1/inboxes')).json()).some((i) => i.name === 'alpha');
  check(await until(cleared, 'alpha to be cleared on the server'), 'alpha is cleared on the server');
  await until(() => byId('reader-body').textContent.includes('Message not found (pruned or cleared).'), 'the cleared open mail reads as removed');
  check(log.filter((l) => !l.startsWith('GET') && !l.startsWith('SSE')).length === 1, 'the only write is that DELETE');
  check(!log.some((l) => l.includes('reachability')), 'the link-reachability probe is never called');

  // A receipt seen only in a scan that was cut short survives to resume.
  const before = rowsOf(page).length;
  pause.click();
  const ghost = { id: 'zz-ghost', inbox: 'omega', received_ms: Date.now(), size: 10, sender: null, subject: { text: 'Seen once', truncated: false }, codes: { total: 0, items: [] }, links: { total: 0, items: [] }, attachment_count: 0, first_attachment: null };
  q('onBegin')({ reason: 'lag' });
  q('onRows')([ghost, ghost]);
  q('onBegin')({ reason: 'lag' });
  q('onEnd')();
  await until(() => pause.lastChild.textContent === 'Paused · at least 1 new', 'after an interrupted scan the paused count is a lower bound');
  check(rowsOf(page).length === before, 'the list still holds while paused');
  await until(() => byId('feed-note').textContent.includes('may be missing'), 'the interruption is said in the feed note');
  pause.click();
  await sleep(50);
  check(rowsOf(page).filter((r) => r.textContent.includes('Seen once')).length === 1, 'resume shows the receipt the final scan lacked, once');
});
