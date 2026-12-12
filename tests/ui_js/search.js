// Mail search, executed in both views: the served pages' own script against
// a real server. Debounce to one request; the request shape on the existing
// GET /api/v1/search route; a hostile query encoded and shown as text;
// results replacing the stream with a labelled count; arrivals counted, not
// lost; clearing back to the live stream; one request at a time, so an
// obsolete answer never paints; the per-action request budget with Continue;
// on the wall, tiles narrowed to inboxes with matches, each showing its
// newest match, with a feed only while searching.
'use strict';
const { run, check, until, sleep, gate, release, openPage, rowsOf, tilesOf, tileNamed, type, searches } = require('./harness.js');

const INVOICE = 'From: c@x.io\r\nSubject: Invoice\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nsee attached\r\n--b\r\nContent-Type: application/pdf\r\nContent-Disposition: attachment; filename="inv.pdf"\r\n\r\npdf\r\n--b--';

run('search', async ({ origin, send }) => {
  await send('alpha', 'From: a@x.io\r\nSubject: Sign in\r\n\r\nYour code is 482913');
  await send('beta', 'From: b@x.io\r\nSubject: Confirm\r\n\r\nConfirm at https://app.example/v?t=1');
  await send('gamma', INVOICE);

  // ---- the stream ----
  const held = gate((p) => p.startsWith('/api/v1/search'));
  const page = await openPage(origin, '/', [held]);
  const { q, byId, log } = page;
  const note = byId('search-note');
  await until(() => q('baseline') && rowsOf(page).length === 3, 'the first scan');
  check(byId('search-q') && byId('search-kind'), 'the search box sits in the status bar');
  const code = page.root.find((n) => n.dataset.filter === 'code');
  code.click();
  check(rowsOf(page).length === 1, 'a content filter is on before searching');
  type(page, 'C'); type(page, 'Conf'); type(page, 'Confirm');
  await until(() => searches(log).length === 1 && q('search.state') === 'done', 'rapid edits debounce to one request');
  await sleep(300);
  check(searches(log).length === 1, 'exactly one request for those edits');
  check(searches(log)[0] === 'GET /api/v1/search?kind=containing&query=Confirm&start=0&limit=50', 'the request goes to the existing search route: ' + searches(log)[0]);
  await until(() => rowsOf(page).length === 1 && rowsOf(page)[0].textContent.includes('Confirm'), 'results replace the stream');
  check(code.disabled === true, 'content filters are set aside while searching');
  check(note.textContent.includes('1 mail matches “Confirm”'), 'the list is labelled with the query and the count: ' + note.textContent);
  check(note.textContent.includes('set aside while searching'), 'the set-aside filter is said');

  await send('beta', 'From: b@x.io\r\nSubject: During search\r\n\r\nnothing');
  await until(() => note.textContent.includes('1 new mail arrived meanwhile'), 'an arrival during a search is counted');
  check(rowsOf(page).length === 1, 'the results hold still');

  // A hostile query: encoded in the request, shown as text in the refusal.
  const before = searches(log).length;
  type(page, '<img src=x onerror=alert(1)> to:x');
  await until(() => q('search.state') === 'refused', 'the server refuses field syntax');
  check(searches(log)[before] === 'GET /api/v1/search?kind=containing&query=%3Cimg+src%3Dx+onerror%3Dalert%281%29%3E+to%3Ax&start=0&limit=50', 'the query is encoded: ' + searches(log)[before]);
  await until(() => note.textContent.includes('“<img src=x onerror=alert(1)> to:x” was refused: unsupported search prefix'), 'the refusal shows the query as text');
  check(!note.find((n) => n.tagName === 'img'), 'and builds no element from it');

  // A hostile result: subject text carried as data.
  await send('delta', 'From: "<b>x</b>" <h@x.io>\r\nSubject: <script>alert(1)</script> Needle\r\n\r\nhostile');
  type(page, 'Needle');
  await until(() => q('search.state') === 'done' && rowsOf(page).length === 1, 'a hostile result');
  check(rowsOf(page)[0].textContent.includes('<script>alert(1)</script> Needle') && !rowsOf(page)[0].find((n) => n.tagName === 'script' || n.tagName === 'b'), 'a hostile subject and sender are text, never elements');

  // The kind selector.
  const kind = byId('search-kind');
  kind.value = 'subject';
  type(page, 'invoice');
  await until(() => q('search.state') === 'done' && rowsOf(page).length === 1 && rowsOf(page)[0].textContent.includes('Invoice'), 'a subject search');
  check(searches(log).at(-1) === 'GET /api/v1/search?kind=subject&query=invoice&start=0&limit=50', 'kind=subject: ' + searches(log).at(-1));
  kind.value = 'containing';

  // Clearing returns to the live stream, with the arrival and the filter back.
  const n0 = searches(log).length;
  type(page, '');
  await sleep(20);
  check(searches(log).length === n0, 'clearing sends nothing');
  check(note.hidden === true && code.disabled === false, 'clearing hides the label and restores the filters');
  code.click();
  await until(() => rowsOf(page).length === 5, 'the live stream returns with every mail');
  check(rowsOf(page).some((r) => r.textContent.includes('During search') && r.classList.contains('is-new')), 'the mail that arrived meanwhile shows, marked new');

  // One request at a time: a newer query waits, an obsolete answer never paints.
  held.on = true;
  type(page, 'Invoice');
  await until(() => held.held.length === 1, 'a request is outstanding');
  type(page, 'Sign');
  await sleep(400);
  check(held.held.length === 1 && !searches(log).some((l) => l.includes('query=Sign')), 'the next request waits for the outstanding one');
  release(held);
  await until(() => searches(log).some((l) => l.includes('query=Sign')) && q('search.state') === 'done', 'the latest query runs once the old one settles');
  await until(() => rowsOf(page).length === 1 && rowsOf(page)[0].textContent.includes('Sign in'), 'only the latest answer paints');
  held.on = true;
  type(page, 'Invoice');
  await until(() => held.held.length === 1, 'held again');
  type(page, '');
  release(held);
  await sleep(100);
  check(note.hidden === true && rowsOf(page).length === 5, 'an answer that lands after clearing cannot repaint');

  // Scoped search: one request per chosen inbox, eight per action, then Continue.
  for (let i = 0; i < 9; i++) await send('scope' + i, 'From: s@x.io\r\nSubject: Pin ' + i + '\r\n\r\npin');
  await until(() => q('members.size') === 14, 'nine more inboxes seen');
  const chips = byId('inbox-chips');
  await until(() => chips.childNodes.some((c) => c.textContent.startsWith('scope8')), 'their chips');
  for (let i = 0; i < 9; i++) chips.childNodes.find((c) => c.textContent.startsWith('scope' + i)).click();
  const n1 = searches(log).length;
  type(page, 'pin');
  await until(() => q('search.state') === 'more', 'the request budget is reached');
  check(searches(log).length - n1 === 8, 'eight requests for one action: ' + (searches(log).length - n1));
  check(searches(log).slice(n1).every((l, i) => l.endsWith('&inbox=scope' + i)), 'one chosen inbox per request, through the route\'s inbox scope');
  await until(() => note.textContent.includes('Searched 8 of 9 inboxes'), 'progress is said: ' + note.textContent);
  note.find((n) => n.tagName === 'button' && n.textContent === 'Continue').click();
  await until(() => q('search.state') === 'done', 'Continue finishes');
  check(searches(log).length - n1 === 9, 'the ninth request on Continue');
  await until(() => note.textContent.includes('9 mails match “pin”') && rowsOf(page).length === 9, 'the combined count and rows: ' + note.textContent);
  rowsOf(page)[0].click();
  await until(() => byId('reader-body').textContent.includes('Pin 8'), 'a result opens the inspector, newest first');
  type(page, '');

  // ---- the wall ----
  await send('quiet', 'From: q@x.io\r\nSubject: Old zebra\r\n\r\nzebra code 775533');
  for (let i = 0; i < 55; i++) await send('busy', 'From: z@x.io\r\nSubject: Zebra ' + i + '\r\n\r\nzebra');
  await send('quiet', 'From: q@x.io\r\nSubject: Newer miss\r\n\r\nnothing here');
  // Past the cap the stream shows the newest fifty and says so.
  byId('clear-filters').click();
  type(page, 'zebra');
  await until(() => page.q('search.state') !== 'idle' && page.q('search.state') !== 'waiting' && rowsOf(page).length === 50, 'the stream caps its results at fifty rows');
  await until(() => note.textContent.includes('showing 50 of 56'), 'past the cap the stream says "showing N of M": ' + note.textContent);
  check(rowsOf(page)[0].textContent.includes('Zebra 54'), 'newest first');
  type(page, '');
  const wall = await openPage(origin, '/ui/wall');
  await until(() => tilesOf(wall).length === 15, 'the wall\'s tiles');
  check(!wall.log.some((l) => l.startsWith('SSE')), 'no feed before a search');
  type(wall, 'zebra');
  await until(() => wall.q('search.state') === 'more', 'the first page of matches, with more');
  check(wall.log.filter((l) => l.startsWith('SSE')).length === 1, 'one feed while searching');
  await until(() => tilesOf(wall).length === 1 && tileNamed(wall, 'busy'), 'tiles narrow to inboxes with matches');
  check(wall.byId('search-note').textContent.includes('50 of 56 matches read'), 'past one page the wall says how many matches it has read: ' + wall.byId('search-note').textContent);
  wall.byId('search-note').find((n) => n.tagName === 'button' && n.textContent === 'Continue').click();
  await until(() => wall.q('search.state') === 'done', 'the second page');
  await until(() => tilesOf(wall).length === 2 && tileNamed(wall, 'quiet') && tileNamed(wall, 'quiet').textContent.includes('775533'), 'an older match shows its own code');
  const quiet = tileNamed(wall, 'quiet');
  check(quiet.textContent.includes('Old zebra') && quiet.textContent.includes('2 mails'), 'the tile shows its newest match and the inbox count: ' + quiet.textContent);
  check(wall.byId('search-note').textContent.includes('56 mails match “zebra” · 2 inboxes shown'), 'the wall label: ' + wall.byId('search-note').textContent);
  quiet.click();
  await until(() => wall.byId('reader-body').textContent.includes('Old zebra'), 'a tile opens its matching mail');
  check(searches(wall.log).length === 2 && searches(wall.log).every((l) => !l.includes('inbox=')), 'two pages of one store-wide search, no per-tile request');
  type(wall, 'zebr');
  await until(() => wall.q('search.state') === 'more', 'an edit');
  check(wall.log.filter((l) => l.startsWith('SSE')).length === 1, 'the feed stays across edits');
  type(wall, '');
  check(wall.log.includes('SSE-CLOSE') && wall.q('feed') === null, 'clearing closes the feed');
  await until(() => tilesOf(wall).length === 15, 'the ordinary tiles return');
});
