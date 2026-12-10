// Ordered races in the console script, executed against a real server, with
// chosen requests held so a late answer lands after a later user action:
// a search typed before the first scan ends; old matches voided during the
// debounce; a late inbox-history answer after another inbox opened; resume
// during a repair scan that lacks an observed mail; the gap warning's place;
// dot-segment inbox names kept out of every request path; and the wall's
// search tiles for an inbox the wall list has not read yet.
'use strict';
const { run, check, until, sleep, gate, release, openPage, rowsOf, rowWith, tilesOf, tileNamed, type } = require('./harness.js');

run('races', async ({ origin, send }) => {
  await send('alpha', 'From: a@x.io\r\nSubject: Sign in\r\n\r\nYour code is 482913');
  await send('beta', 'From: b@x.io\r\nSubject: Confirm\r\n\r\nConfirm at https://app.example/v?t=1');
  await send('gamma', 'From: c@x.io\r\nSubject: Invoice\r\n\r\nplain');

  const history = gate((p) => p.startsWith('/api/v1/inboxes/alpha/messages?'));
  const page = await openPage(origin, '/', [history]);
  const { q, byId, log } = page;
  // A search typed before the first scan ends.
  type(page, 'Confirm');
  await until(() => q('baseline') && q('search.state') === 'done', 'the first scan and the search both finish');
  await sleep(30);
  check(q('selectedId') === null, 'the first scan opens nothing while a search shows results');
  check(rowsOf(page).length === 1 && rowWith(page, 'Confirm'), 'the result is the one row');
  // During the debounce the old matches are gone at once.
  type(page, 'Invoice');
  check(rowsOf(page).length === 0, 'no stale row under the new query during the debounce');
  check(q('search.hits.size') === 0, 'the old matches are void');
  await until(() => q('search.state') === 'done' && rowWith(page, 'Invoice'), 'the new query answers');
  type(page, '');
  await until(() => rowsOf(page).length === 3, 'the live list returns');

  // Another inbox opens while a history read is still out.
  history.on = true;
  rowWith(page, 'Sign in').click();
  await until(() => history.held.length === 1, 'the alpha history read is held');
  rowWith(page, 'Confirm').click();
  await until(() => q('history.inbox') === 'beta' && q('history.total') === 1, 'the beta history loads while the alpha read is out');
  release(history);
  await sleep(150);
  check(q('history.inbox') === 'beta' && q('history.total') === 1 && q('history.loading') === false, 'the late alpha answer changes nothing');
  check(!byId('reader-body').textContent.includes('Loading this inbox…'), 'the inspector is not stuck loading');

  // Resume while a repair scan runs, with an observed mail since removed.
  const pause = byId('pause');
  pause.click();
  const doomed = await send('kappa', 'From: k@x.io\r\nSubject: Doomed\r\n\r\nsoon gone');
  await until(() => pause.lastChild.textContent === 'Paused · 1 new', 'the paused receipt is counted');
  check((await fetch(origin + '/api/v1/messages/' + doomed, { method: 'DELETE' })).status === 200, 'the observed mail is removed from the store');
  q('onBegin')({ reason: 'lag' });
  q('onRows')(q('Array.from(members.values())').filter((s) => s.id !== doomed));
  check(q('staged') !== null, 'the repair is still running');
  pause.click();
  await sleep(30);
  check(Boolean(rowWith(page, 'Doomed')), 'resume paints the removed receipt');
  q('onEnd')();
  await sleep(30);
  check(rowWith(page, 'Doomed') && rowWith(page, 'Doomed').classList.contains('is-new'), 'the repair that ends after resume keeps it, marked new');
  type(page, 'Confirm');
  await until(() => q('search.state') === 'done', 'a stream search after the interruption');
  await sleep(30);
  check(byId('feed-note').textContent.includes('may be missing'), 'the stream warns in its feed note');
  check(!byId('search-note').textContent.includes('may be missing'), 'once, not again in the search note');
  type(page, '');

  // Dot-segment inbox names, on a fresh stream page.
  const dots = await openPage(origin, '/');
  await send('..', 'From: d@x.io\r\nSubject: Dotted\r\n\r\ndot dot');
  await send('.', 'From: d@x.io\r\nSubject: Single dot\r\n\r\ndot');
  await until(() => rowWith(dots, 'Dotted') && rowWith(dots, 'Single dot'), 'the dot-named inboxes\' rows arrive');
  for (const [name, subject] of [['..', 'Dotted'], ['.', 'Single dot']]) {
    rowWith(dots, subject).click();
    await until(() => dots.byId('reader-body').textContent.includes(subject), 'the mail opens by id (' + name + ')');
    const body = dots.byId('reader-body').textContent;
    check(body.includes('A browser cannot send a request for an inbox named “' + name + '”. Its history and Clear are not shown here.'), 'the inspector says why (' + name + ')');
    check(!dots.byId('clear-slot').textContent.includes('Clear'), 'no Clear is offered (' + name + ')');
  }
  await sleep(2200); // one two-second tick, which retries failed reads
  check(!dots.log.some((l) => /\/inboxes\/\.{1,2}(\/|$|\?)/.test(l)), 'no request names a dot segment');

  // The wall: a search tile for an inbox the wall list has not read yet.
  await send('beta', 'From: b@x.io\r\nSubject: Zebra beta\r\n\r\nzebra');
  const list = gate((p) => p.startsWith('/api/v1/inboxes?'));
  const wall = await openPage(origin, '/ui/wall', [list]);
  await until(() => wall.q('wallLoaded') && tileNamed(wall, 'beta'), 'the wall loads');
  list.on = true;
  await send('fresh', 'From: f@x.io\r\nSubject: Zebra fresh\r\n\r\nYour code is 909090');
  type(wall, 'zebra');
  await until(() => wall.q('search.state') === 'done' && tileNamed(wall, 'fresh') && tileNamed(wall, 'beta'), 'both matching inboxes show');
  const fresh = tileNamed(wall, 'fresh');
  check(fresh.textContent.includes('Count and activity not known yet'), 'an inbox not yet listed has an unknown count');
  check(!fresh.textContent.includes('0 mails') && !fresh.find((n) => n.className === 'age'), 'never "0 mails" or an age');
  check(tileNamed(wall, 'beta').textContent.includes('2 mails'), 'a listed inbox keeps its count');
  const sort = wall.byId('wall-sort');
  sort.value = 'count'; sort.fire('change');
  check(tilesOf(wall).map((t) => t.find((n) => n.className === 'ibox-name').textContent).join() === 'beta,fresh', 'an unknown count sorts last');
  sort.value = 'latest'; sort.fire('change');
  check(!wall.byId('search-note').textContent.includes('may be missing'), 'no gap warning before an interruption');
  wall.q('onBegin')({ reason: 'lag' });
  wall.q('onRows')(wall.q('Array.from(members.values())'));
  wall.q('onEnd')();
  await sleep(30);
  check(wall.byId('search-note').textContent.includes('mail deleted, evicted or lost to a restart while disconnected may be missing'), 'an interrupted search feed warns on the wall');
  release(list);
  await until(() => tileNamed(wall, 'fresh') && tileNamed(wall, 'fresh').textContent.includes('1 mail'), 'the next wall read fills the count in');
  type(wall, '');
  check(wall.q('feed') === null, 'clearing the wall search closes its feed');
  check(!log.some((l) => /^(POST|PUT|PATCH)/.test(l)), 'no write but the deletes this scenario sent itself');
});
