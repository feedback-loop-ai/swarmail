// The wall view, executed: the served `/ui/wall` page and its own script
// against a real server. One tile per inbox with the newest mail's answer
// (code, else first link, else first attachment) and the count; the sort
// orders; the age labels and their ten-minute idle line; hide idle; the
// empty-inbox tile; a tile opening the side panel; no per-tile request and
// no feed while not searching.
'use strict';
const { run, check, until, sleep, openPage, tilesOf, tileNamed } = require('./harness.js');

const INVOICE = 'From: c@x.io\r\nSubject: Invoice\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nsee attached\r\n--b\r\nContent-Type: application/pdf\r\nContent-Disposition: attachment; filename="inv.pdf"\r\n\r\npdf\r\n--b--';
const names = (page) => tilesOf(page).map((t) => t.find((n) => n.className === 'ibox-name').textContent).join();

run('wall', async ({ origin, send }) => {
  await send('alpha', 'From: a@x.io\r\nSubject: Old code\r\n\r\nYour code is 100100');
  await send('alpha', 'From: a@x.io\r\nSubject: Sign in\r\n\r\nYour code is 482913');
  await send('beta', 'From: b@x.io\r\nSubject: Confirm\r\n\r\nConfirm at https://app.example/v?t=1');
  await send('gamma', INVOICE);

  const page = await openPage(origin, '/ui/wall');
  const { q, byId, log } = page;
  check(byId('view').dataset.view === 'wall', '`/ui/wall` serves the wall view');
  await until(() => tilesOf(page).length === 3, 'one tile per inbox');
  check(!log.some((l) => l.startsWith('SSE')), 'the wall opens no feed while not searching');
  const reads = Array.from(new Set(log));
  check(reads.every((l) => l.startsWith('GET /api/v1/inboxes?limit=') || l === 'GET /healthz' || l === 'GET /api/v1/chaos'), 'the wall paints from the inbox list alone, no request per tile: ' + JSON.stringify(reads));
  check(names(page) === 'gamma,beta,alpha', 'sorted by latest activity by default');

  const alpha = tileNamed(page, 'alpha');
  check(alpha.find((n) => n.className === 'answer code' && n.textContent === '482913'), 'the tile shows the newest mail\'s code in large type');
  check(alpha.textContent.includes('Sign in') && alpha.textContent.includes('a@x.io'), 'the tile shows the newest subject and sender');
  check(alpha.textContent.includes('2 mails'), 'the tile shows the inbox\'s mail count');
  check(alpha.find((n) => n.className === 'age' && n.textContent === 'new'), 'a mail under a minute old reads "new"');
  const link = tileNamed(page, 'beta').find((n) => n.className === 'answer link');
  check(link && link.textContent === 'https://app.example/v?t=1' && link.tagName !== 'a', 'without a code, the first link, as text');
  check(tileNamed(page, 'gamma').find((n) => n.className === 'answer file').textContent === 'inv.pdf', 'without a code or link, the first attachment');

  const sort = byId('wall-sort');
  sort.value = 'name'; sort.fire('change');
  check(names(page) === 'alpha,beta,gamma', 'sort by name');
  sort.value = 'count'; sort.fire('change');
  check(names(page).startsWith('alpha,'), 'sort by most mail');
  sort.value = 'latest'; sort.fire('change');

  // Age labels and the idle line, from the script's own clock function.
  const labels = [0, 59999, 60000, 600000, 600001].map((a) => q('ageLabel')(a)).join();
  check(labels === 'new,new,1 min ago,10 min ago,idle', 'age labels: new under a minute, minutes up to ten, idle past ten: ' + labels);
  check(q('ageOf')(5000, 1000) === 0, 'a receipt stamped in the future reads as now');
  const now = Date.now();
  const ages = { alpha: 600001, beta: 600000, gamma: 59999 };
  for (const item of q('wallItems')) item.newest.received_ms = now - ages[item.name];
  const hide = byId('hide-idle');
  hide.click();
  check(hide.attributes['aria-pressed'] === 'true', 'hide idle is pressed');
  check(q('wallOrder')(now).map((i) => i.name).join() === 'gamma,beta', 'hide idle drops only the inbox idle past ten minutes');
  hide.click();
  check(q('wallOrder')(now).length === 3, 'releasing hide idle shows it again');

  // An empty inbox: the list normally omits one (decision 0032), so the
  // tile is the defensive state, built from the item the list would carry.
  q('wallItems').push({ name: 'empty-one', count: 0, newest: null, order: 3 });
  q('paintWall')(now);
  const domain = byId('view').dataset.routeDomain;
  const empty = tileNamed(page, 'empty-one');
  check(empty && empty.textContent.includes('No mail yet'), 'an inbox with no mail reads "No mail yet"');
  check(domain && empty.textContent.includes('agent@empty-one.' + domain), 'and shows its routed address: ' + (empty && empty.textContent));

  // A tile opens the inbox in the side panel with the inspector.
  await sleep(10);
  tileNamed(page, 'alpha').click();
  check(q('panes.dataset.pane') === 'reader' && q('panes.dataset.open') === 'true', 'a tile opens the side panel');
  await until(() => byId('reader-body').textContent.includes('482913'), 'the panel shows the newest mail with its code');
  await until(() => q('history.inbox') === 'alpha' && q('history.items.length') === 2, 'the panel lists that inbox\'s mail');
  check(byId('reader-inbox').textContent.includes('alpha'), 'the panel names the inbox');
  byId('back').click();
  check(q('panes.dataset.pane') === 'wall' && q('panes.dataset.open') === 'false', 'closing returns to the wall');

  // A new mail reaches the wall on its next read of the list.
  await send('delta', 'From: d@x.io\r\nSubject: Fresh\r\n\r\nYour code is 777888');
  await until(() => tileNamed(page, 'delta'), 'a new inbox appears on the next read of the list');
  check(!log.some((l) => !l.startsWith('GET')), 'still no feed and no write');
}, { args: ['--route-domain', 'swarmail.test'] });
