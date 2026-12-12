// Swarmail run console: declarative over the JSON API and the feed. The
// server decides what a thread is; the browser only paints it. Mail-controlled
// and client-controlled text reaches the page through textContent, and the
// one HTML preview is a separate same-origin document, framed by a
// bare-sandbox iframe and governed by its own response headers. Appearance is
// chosen by class from fixed tables, never from mail data, and the only link
// this script builds points at a same-origin console route.
const view = document.getElementById('view');
const inbox = view.dataset.inbox;
const threadKey = view.dataset.thread || null;
const panes = document.getElementById('panes');
// Which console this page is: the live stream across every inbox (`/`), the
// inbox wall (`/ui/wall`), or one inbox and its conversations (the older
// deep links, which keep their own feed and rail).
const mode = view.dataset.view === 'stream' || view.dataset.view === 'wall' ? view.dataset.view : 'inbox';

const TICK_MS = 2000;
const CACHE_MAX = 512;
const SEEN_MAX = 512;
const LIST_CAP = 250;
const SEEN_KEY = 'swarmail.console.seen';
const SEVERITY_RANK = new Map([['clean', 0], ['info', 1], ['warning', 2], ['error', 3]]);
const SEVERITY_CLASS = new Map([['clean', 'clean'], ['info', 'info'], ['warning', 'warning'], ['error', 'error']]);
const CHAOS_EVENTS = ['connect', 'mail_from', 'rcpt', 'data'];

function $(id) {
  return document.getElementById(id);
}

// A node with a class and text. Everything mail-controlled goes through
// `text` so the browser can never parse it as markup.
function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined && text !== null) node.textContent = text;
  return node;
}

function button(className, text, onclick) {
  const node = el('button', className, text);
  node.type = 'button';
  node.addEventListener('click', onclick);
  return node;
}

// An inbox route: the page's own inbox unless another is named. Every
// caller first checks that the name is addressable.
function api(path, name) {
  return '/api/v1/inboxes/' + encodeURIComponent(name === undefined ? inbox : name) + '/' + path;
}

// Whether the browser can send a request whose path names this inbox. An
// inbox may be named "." or "..", and the browser resolves such a path
// segment (percent-encoded or not) before it sends the request, which would
// then reach another route. Such an inbox is listed and its mail can be
// read by id, but the console reads no history for it and offers no Clear.
function addressable(name) {
  return name !== '.' && name !== '..';
}

function unaddressableNote(name) {
  return 'A browser cannot send a request for an inbox named “' + name + '”. Its history and Clear are not shown here.';
}

function chip(severity, text) {
  return el('span', 'sev ' + (SEVERITY_CLASS.get(severity) || ''), text);
}

let toastTimer = 0;
function toast(message) {
  const node = $('toast');
  node.textContent = message;
  node.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    node.hidden = true;
  }, 1800);
}

// A two-state control (a filter, or Live/Paused): its state is the
// pressed attribute, which assistive technology reads as a toggle.
function setPressed(node, on) {
  node.setAttribute('aria-pressed', String(on));
}

function copyControl(text, what) {
  return button('btn', 'Copy', () => {
    const blocked = () => toast('Copy blocked here; select the text instead');
    try {
      navigator.clipboard.writeText(text).then(() => toast('Copied ' + what), blocked);
    } catch (e) {
      blocked();
    }
  });
}

// ---------- formatting ----------

function ago(ms) {
  const s = Math.max(0, Math.round((Date.now() - ms) / 1000));
  if (s < 60) return s + 's ago';
  if (s < 3600) return Math.round(s / 60) + 'm ago';
  if (s < 86400) return Math.round(s / 3600) + 'h ago';
  return Math.round(s / 86400) + 'd ago';
}

function clock(ms) {
  return new Date(ms).toLocaleTimeString([], { hour12: false });
}

function bytes(n) {
  if (n < 1024) return n + ' B';
  if (n < 1048576) return (n / 1024).toFixed(1) + ' KB';
  return (n / 1048576).toFixed(1) + ' MB';
}

function plural(n, one, many) {
  return n + ' ' + (n === 1 ? one : many);
}

function address(a) {
  if (!a) return '?';
  return a.name ? a.name + ' <' + a.address + '>' : a.address;
}

function locationText(l) {
  if (!l || typeof l !== 'object') return '';
  if (l.kind === 'header') {
    return 'header ' + l.name + (l.occurrence === null || l.occurrence === undefined ? '' : ' #' + l.occurrence);
  }
  const path = (p) => (Array.isArray(p) && p.length ? p.join('.') : 'root');
  if (l.kind === 'mime_part') return 'MIME part ' + path(l.path);
  if (l.kind === 'link') return 'link in part ' + path(l.part_path) + ', byte ' + l.byte_offset;
  return '';
}

// A path segment safe to paste inside a single-quoted shell word: the
// percent-encoding encodeURIComponent applies, plus the five characters it
// leaves (a quote among them).
function shellSegment(name) {
  return encodeURIComponent(name).replace(/[!'()*]/g, (c) => '%' + c.charCodeAt(0).toString(16).toUpperCase());
}

function escapeRegex(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function rank(severity) {
  return SEVERITY_RANK.get(severity) || 0;
}

function worstOf(findings) {
  let worst = 'clean';
  for (const f of findings) if (rank(f.severity) > rank(worst)) worst = f.severity;
  return worst;
}

// ---------- reads ----------

// The body is parsed before anyone looks at the status: a refusal that names
// its cause is read by name, never guessed from the code. Rejects only when
// the fetch or the parse fails.
async function readJson(path) {
  const response = await fetch(path);
  const body = await response.json();
  return { status: response.status, body: body };
}

// ---------- status bar ----------

let tickCount = 0;
let ticking = false;

function listener(id, label, state, detail) {
  const node = $(id);
  node.className = 'ep ' + state;
  node.replaceChildren(document.createTextNode(label + ' '), el('b', null, detail || state));
}

function paintHealth(body) {
  const known = body && typeof body === 'object' && typeof body.status === 'string';
  const named = known && Array.isArray(body.degraded) ? body.degraded : [];
  const stateOf = (name) => {
    if (!known) return 'unknown';
    if (body.status === 'stopping') return 'stopping';
    if (body.status === 'degraded') return named.includes(name) ? 'degraded' : 'ok';
    return body.status === 'ok' ? 'ok' : 'unknown';
  };
  listener('listener-smtp', 'SMTP', stateOf('smtp'));
  listener('listener-pop3', 'POP3', stateOf('pop3'));
  // An answer came, so HTTP is up unless the server says it is leaving.
  const http = known && body.status !== 'stopping' ? 'ok' : known ? 'stopping' : 'unknown';
  listener('listener-http', 'HTTP', http, http === 'ok' ? location.host : location.host + ' (' + http + ')');
  // A stopping answer carries no counters: the bar keeps the last values.
  if (known && typeof body.emails_inserted_total === 'number') {
    $('count-accepted').textContent = body.emails_inserted_total.toLocaleString('en-US');
  }
  if (known && typeof body.emails_dropped_total === 'number') {
    $('count-dropped').textContent = body.emails_dropped_total.toLocaleString('en-US');
  }
}

async function readHealth() {
  try {
    paintHealth((await readJson('/healthz')).body);
  } catch (e) {
    paintHealth(null);
  }
}

function paintChaos(body) {
  const node = $('chaos');
  const complete = body && typeof body === 'object' && CHAOS_EVENTS.every((name) => name in body);
  if (!complete) {
    node.className = 'chip chaos-unknown';
    node.textContent = 'Chaos unknown';
    return;
  }
  const active = CHAOS_EVENTS.filter((name) => body[name]);
  if (!active.length) {
    node.className = 'chip';
    node.textContent = 'Chaos off';
    return;
  }
  node.className = 'chip chaos-on';
  node.textContent = 'Chaos on · ' + active.map((name) => name + ' ' + body[name].probability + '%').join(', ');
}

async function readChaos() {
  try {
    paintChaos((await readJson('/api/v1/chaos')).body);
  } catch (e) {
    paintChaos(null);
  }
}

function setLive(state) {
  const states = new Map([
    ['live', ['live live-on', 'Live']],
    ['retry', ['live live-retry', 'Reconnecting']],
    ['off', ['live live-off', 'Offline']],
    ['idle', ['live', 'Idle']],
    ['polled', ['live live-on', 'Live · every 2 s']],
  ]);
  const [className, text] = states.get(state);
  const node = $('live');
  node.className = className;
  node.lastChild.textContent = text;
}

// ---------- inboxes ----------

// The paged inbox rail: a pane of its own on an inbox page, and the inbox
// directory behind a disclosure on the stream. The wall has none.
const railRows = $('inbox-rows');
const railEmpty = $('inbox-empty');
const railNote = $('inbox-note');
const railFilter = $('inbox-filter');
const railLimit = railRows ? railRows.dataset.limit : null;
const railOffset = railRows ? railRows.dataset.offset : null;
const directory = $('directory');

let railList = [];
let polled = false;
let railKey = null;
const inboxCounts = new Map();
const dotNames = new Set();

// The last server stamp seen per inbox. Only server stamps are compared, never
// the browser clock. Kept in sessionStorage so a dot survives the navigation
// that opens another inbox; storage that throws or holds anything unexpected
// is treated as empty and the page works from memory.
function loadSeen() {
  const map = new Map();
  try {
    const raw = sessionStorage.getItem(SEEN_KEY);
    const pairs = raw ? JSON.parse(raw) : [];
    if (!Array.isArray(pairs)) return map;
    for (const pair of pairs) {
      if (!Array.isArray(pair) || pair.length !== 2 || typeof pair[0] !== 'string' || typeof pair[1] !== 'number') {
        return new Map();
      }
      map.set(pair[0], pair[1]);
    }
  } catch (e) {
    return new Map();
  }
  while (map.size > SEEN_MAX) map.delete(map.keys().next().value);
  return map;
}

const lastSeen = loadSeen();
let seenDirty = false;

function remember(name, ms) {
  lastSeen.delete(name);
  lastSeen.set(name, ms);
  while (lastSeen.size > SEEN_MAX) lastSeen.delete(lastSeen.keys().next().value);
  seenDirty = true;
}

function saveSeen() {
  if (!seenDirty) return;
  seenDirty = false;
  try {
    sessionStorage.setItem(SEEN_KEY, JSON.stringify(Array.from(lastSeen)));
  } catch (e) {
    // memory only
  }
}

function wantsDot(name, stamp) {
  if (typeof stamp !== 'number') return false;
  if (name === inbox) {
    remember(name, stamp);
    return false;
  }
  if (!lastSeen.has(name)) {
    if (!polled) {
      remember(name, stamp);
      return false;
    }
    // First observed after the page's first poll: older than anything seen.
    remember(name, 0);
  }
  return stamp > lastSeen.get(name);
}

function railRow(item) {
  const a = el('a', 'inbox');
  a.href = '/ui/inbox/' + encodeURIComponent(item.name);
  if (item.name === inbox) a.setAttribute('aria-current', 'true');
  a.appendChild(el('span', 'name', item.name));
  a.appendChild(el('span', 'count', String(item.count)));
  const when = el('span', 'when');
  if (dotNames.has(item.name)) {
    const dot = el('span', 'newdot');
    dot.setAttribute('title', 'New mail');
    when.appendChild(dot);
  }
  when.appendChild(
    document.createTextNode(typeof item.last_received_ms === 'number' ? 'last mail ' + ago(item.last_received_ms) : 'empty, waiting')
  );
  a.appendChild(when);
  return a;
}

function renderRail() {
  const needle = railFilter.value.trim().toLowerCase();
  const shown = railList.filter((item) => item.name.toLowerCase().includes(needle));
  // Rebuild only when something visible changed: a fresh node every tick
  // would drop keyboard focus and swallow a click that straddles it.
  const key = JSON.stringify([
    inbox,
    railList.length,
    shown.map((item) => [item.name, item.count, dotNames.has(item.name), typeof item.last_received_ms === 'number' ? ago(item.last_received_ms) : null]),
  ]);
  if (key !== railKey) {
    railKey = key;
    railRows.replaceChildren();
    for (const item of shown) railRows.appendChild(railRow(item));
    if (railList.length && !shown.length) railRows.appendChild(el('div', 'empty', 'No inbox matches.'));
  }
  $('inbox-total').textContent = String(railList.length);
  railEmpty.hidden = railList.length > 0;
}

function applyPoll(list) {
  railList = list.filter((item) => item && typeof item.name === 'string' && typeof item.count === 'number');
  dotNames.clear();
  inboxCounts.clear();
  for (const item of railList) {
    inboxCounts.set(item.name, item.count);
    if (wantsDot(item.name, item.last_received_ms)) dotNames.add(item.name);
  }
  polled = true;
  saveSeen();
  railNote.hidden = true;
  renderRail();
  if (mode === 'inbox') paintHeader();
}

// The rail is read while it can be seen: always on an inbox page, and on
// the stream only while its directory is open.
function railWanted() {
  return Boolean(railRows) && (mode === 'inbox' || (directory !== null && directory.open));
}

async function readInboxes() {
  try {
    const result = await readJson('/api/v1/inboxes?limit=' + railLimit + '&offset=' + railOffset);
    if (!Array.isArray(result.body)) throw new Error('inbox list');
    applyPoll(result.body);
  } catch (e) {
    // A failed read keeps the rows it painted and never says "no mail".
    railNote.textContent = 'Inboxes unavailable — retrying';
    railNote.hidden = false;
  }
}

if (railFilter) {
  railFilter.addEventListener('input', () => {
    if (polled) renderRail();
  });
}
if (directory) {
  directory.addEventListener('toggle', () => {
    if (directory.open) readInboxes();
  });
}

// ---------- enrichment: projection and report, one request at a time ----------

const cache = new Map();
const queue = [];
const queued = new Set();
let pumping = false;
let fetching = null;

function settled(state) {
  return Boolean(state) && (state.state === 'ok' || state.state === 'gone');
}

function failed(state) {
  return Boolean(state) && state.state === 'failed';
}

// A refusal that repeating cannot change: the analysis failed for this mail
// (limits exceeded), unlike a busy 503, which a later tick may clear.
function terminal(state) {
  return failed(state) && state.terminal === true;
}

function cacheSet(id, record) {
  cache.delete(id);
  cache.set(id, record);
  while (cache.size > CACHE_MAX) cache.delete(cache.keys().next().value);
}

function enrich(id, first) {
  const record = cache.get(id);
  if (record && settled(record.projection) && settled(record.report)) return;
  if (record && record.retryAt > tickCount) return;
  // A fetch in flight settles or sets its own retry: never queue it twice.
  if (id === fetching) return;
  if (queued.has(id)) {
    if (first) {
      queue.splice(queue.indexOf(id), 1);
      queue.unshift(id);
    }
    return;
  }
  queued.add(id);
  if (first) queue.unshift(id);
  else queue.push(id);
}

async function fetchState(path) {
  try {
    const result = await readJson(path);
    if (result.status === 404) return { state: 'gone', body: null };
    if (result.status === 503 && result.body && result.body.error === 'deliverability analysis failed') {
      return { state: 'failed', terminal: true, body: null };
    }
    if (result.status === 200 && result.body && typeof result.body === 'object') return { state: 'ok', body: result.body };
  } catch (e) {
    // falls through: a failure is not cached
  }
  return { state: 'failed', body: null };
}

async function fetchOne(id) {
  let record = cache.get(id);
  if (!record) {
    record = { projection: null, report: null, retryAt: 0 };
    cacheSet(id, record);
  }
  if (!settled(record.projection) && !terminal(record.projection)) {
    record.projection = await fetchState('/api/v1/messages/' + encodeURIComponent(id) + '/projection');
    // A pruned or cleared mail is gone for both reads: no second request.
    if (record.projection.state === 'gone') record.report = record.projection;
    afterStep(id);
  }
  if (!settled(record.report) && !terminal(record.report)) {
    record.report = await fetchState('/api/v1/messages/' + encodeURIComponent(id) + '/deliverability');
    if (record.report.state === 'gone') record.projection = record.report;
  }
  if (failed(record.projection) || failed(record.report)) {
    const again = (failed(record.projection) && !terminal(record.projection)) || (failed(record.report) && !terminal(record.report));
    record.retryAt = again ? tickCount + 1 : Infinity;
  }
  afterStep(id);
}

async function pump() {
  if (pumping) return;
  pumping = true;
  try {
    while (queue.length) {
      const id = queue.shift();
      queued.delete(id);
      // Rows that left the view are not worth a request.
      if (rowSlots.has(id) || id === selectedId) {
        fetching = id;
        try {
          await fetchOne(id);
        } finally {
          fetching = null;
        }
      }
    }
  } finally {
    pumping = false;
  }
}

function afterStep(id) {
  paintSlot(id);
  if (id === selectedId) refreshReader();
}

function requeueFailures() {
  for (const id of rowSlots.keys()) enrich(id, false);
  if (selectedId !== null) enrich(selectedId, true);
  pump();
}

// ---------- stream ----------

let lastThreads = null;
let mailById = new Map();
let rowSlots = new Map();
let rowButtons = new Map();
let known = new Set();
const fresh = new Set();
const arrived = new Set();
let firstPainted = false;
let streamFailed = false;
let selectedId = null;
let clearState = 'idle';

function heldCount() {
  let held = 0;
  if (lastThreads) for (const thread of lastThreads) held += thread.emails.length;
  return held;
}

function paintHeader() {
  $('stream-title').textContent = inbox;
  const count = $('stream-count');
  if (!inbox || lastThreads === null) {
    count.textContent = '';
  } else {
    const held = heldCount();
    const total = inboxCounts.get(inbox);
    count.textContent =
      !threadKey && typeof total === 'number' && total > held ? 'newest ' + held + ' of ' + total + ' mails' : plural(held, 'mail', 'mails');
  }
  renderClear();
}

let clearKey = null;
// The inbox the armed confirmation names. A confirmation is for that inbox
// only: if the open inbox changes before it is confirmed, it lapses.
let clearTarget = null;

// The inbox a Clear would empty: this page's inbox, or on the stream and
// the wall the inbox of the open mail. None for an inbox the browser cannot
// put in a request path, so no Clear is offered or sent for it.
function clearScope() {
  const scope = mode === 'inbox' ? inbox : history.inbox;
  return scope !== null && addressable(scope) ? scope : null;
}

// How many mails the scope holds, as far as this page knows.
function scopeCount() {
  if (mode !== 'inbox') return history.total === null ? 0 : history.total;
  const total = inboxCounts.get(inbox);
  return typeof total === 'number' ? total : heldCount();
}

function renderClear() {
  const slot = $('clear-slot');
  const scope = clearScope();
  const n = scopeCount();
  if (!scope || (mode === 'inbox' ? heldCount() === 0 : n === 0)) {
    clearState = 'idle';
    clearTarget = null;
    if (clearKey !== 'none') slot.replaceChildren();
    clearKey = 'none';
    return;
  }
  // The poll repaints the header every tick: keep the buttons (and the
  // focus on them) unless what they say changed.
  const key = clearState + ':' + n + ':' + scope;
  if (key === clearKey) return;
  clearKey = key;
  slot.replaceChildren();
  if (clearState === 'busy') {
    slot.appendChild(el('span', 'muted', 'Clearing…'));
  } else if (clearState === 'armed') {
    const confirm = el('span', 'confirm');
    confirm.appendChild(el('span', 'muted', 'Clear ' + n + (mode === 'inbox' ? '' : ' from ' + scope) + '?'));
    confirm.appendChild(button('btn', 'Clear', clearInbox));
    confirm.appendChild(
      button('btn ghost', 'Keep', () => {
        clearState = 'idle';
        clearTarget = null;
        renderClear();
      })
    );
    slot.appendChild(confirm);
  } else {
    if (clearState === 'failed') slot.appendChild(el('span', 'muted', 'Clear failed '));
    slot.appendChild(
      button('btn ghost', 'Clear inbox', () => {
        clearState = 'armed';
        clearTarget = scope;
        renderClear();
      })
    );
  }
}

// The only write the console makes, to the inbox the confirmation named
// and only while that inbox is still the open one. The views are repainted
// from the server's next answer, never optimistically.
async function clearInbox() {
  const target = clearTarget;
  if (target === null || target !== clearScope()) {
    clearState = 'idle';
    clearTarget = null;
    renderClear();
    return;
  }
  clearState = 'busy';
  renderClear();
  try {
    const response = await fetch(api('messages', target), { method: 'DELETE' });
    if (!response.ok) throw new Error('clear');
  } catch (e) {
    clearState = 'failed';
    renderClear();
    return;
  }
  clearState = 'idle';
  clearTarget = null;
  if (mode === 'inbox') {
    await load();
  } else {
    refreshHistory();
    if (mode === 'wall') readWall();
  }
}

function notice(text, problem) {
  return el('div', problem ? 'empty problem' : 'empty', text);
}

function rowChips(id) {
  const record = cache.get(id);
  const nodes = [];
  if (!record || !record.report || !record.projection) {
    nodes.push(el('span', 'sev', 'checking…'));
    return nodes;
  }
  if (record.projection.state === 'gone' || record.report.state === 'gone') {
    nodes.push(chip('info', 'pruned'));
    return nodes;
  }
  if (failed(record.projection) || failed(record.report)) {
    nodes.push(chip('warning', 'unavailable'));
    return nodes;
  }
  const attachments = record.projection.body.attachments;
  if (attachments && attachments.total > 0) {
    nodes.push(el('span', 'tag', plural(attachments.total, 'attachment', 'attachments')));
    if (attachments.items.some((part) => part.ics)) nodes.push(el('span', 'tag', 'calendar'));
  }
  const findings = Array.isArray(record.report.body.findings) ? record.report.body.findings : [];
  nodes.push(findings.length ? chip(worstOf(findings), plural(findings.length, 'finding', 'findings')) : chip('clean', 'no findings'));
  return nodes;
}

function paintSlot(id) {
  const slot = rowSlots.get(id);
  if (slot) slot.replaceChildren(...rowChips(id));
}

function messageRow(email) {
  const row = el('button', 'msg' + (fresh.has(email.id) ? ' fresh' : '') + (arrived.has(email.id) ? ' arrive' : ''));
  row.type = 'button';
  row.setAttribute('aria-current', String(email.id === selectedId));
  row.appendChild(el('span', 'from', (email.from && email.from.name ? email.from.name + ' · ' : '') + (email.from ? email.from.address : '?')));
  row.appendChild(el('span', 'time', clock(email.received_ms)));
  row.appendChild(el('span', 'subj', email.subject || '(no subject)'));
  const tags = el('span', 'tags');
  for (const code of email.codes || []) tags.appendChild(el('span', 'tag code', code));
  const links = Array.isArray(email.links) ? email.links.length : 0;
  if (links) tags.appendChild(el('span', 'tag', plural(links, 'link', 'links')));
  const slot = el('span', 'enrich');
  tags.appendChild(slot);
  row.appendChild(tags);
  row.addEventListener('click', () => select(email.id, true));
  rowSlots.set(email.id, slot);
  rowButtons.set(email.id, row);
  paintSlot(email.id);
  return row;
}

function threadLabel(thread) {
  const label = el('div', 'thread-label');
  const a = el('a', null, 'Thread · ' + thread.count + ' mails');
  a.href = '/ui/inbox/' + encodeURIComponent(inbox) + '/thread/' + encodeURIComponent(thread.key);
  label.appendChild(a);
  return label;
}

// Paint a whole view (thread list, or a single thread's conversation). Every
// frame is a full snapshot, so there is nothing to patch.
function paint(threads) {
  const initial = !firstPainted;
  firstPainted = true;
  streamFailed = false;
  lastThreads = threads;
  mailById = new Map();
  rowSlots = new Map();
  rowButtons = new Map();
  const ids = new Set();
  const mails = [];
  for (const thread of threads) {
    for (const email of thread.emails) {
      mails.push(email);
      mailById.set(email.id, email);
      ids.add(email.id);
      if (!initial && !known.has(email.id)) {
        fresh.add(email.id);
        arrived.add(email.id);
      }
    }
  }
  for (const id of Array.from(fresh)) if (!ids.has(id)) fresh.delete(id);
  known = ids;

  view.replaceChildren();
  if (!threads.length) {
    view.appendChild(notice('Empty and live. Send mail with SMTP AUTH user "' + inbox + '" and it appears here as it is accepted.'));
  }
  for (const thread of threads) {
    if (thread.count > 1) view.appendChild(threadLabel(thread));
    // The API lists a conversation oldest first; the stream shows newest first.
    for (const email of thread.emails.slice().reverse()) view.appendChild(messageRow(email));
  }
  arrived.clear();
  paintHeader();

  if (initial && selectedId === null && threads.length) {
    const newest = threads[0].emails[threads[0].emails.length - 1];
    select(newest.id, false);
  } else if (selectedId !== null && !mailById.has(selectedId) !== readerMissing) {
    paintReader();
  }
  mails.sort((a, b) => b.received_ms - a.received_ms);
  for (const email of mails) enrich(email.id, false);
  pump();
}

function paintStreamNote(text, problem) {
  lastThreads = null;
  rowSlots = new Map();
  rowButtons = new Map();
  view.replaceChildren(notice(text, problem));
  paintHeader();
}

// The newest frame wins: the SSE listener bumps the token, and a `load()`
// response that resolves after one abandons its paint instead of painting
// over newer mail. A client-side token is the whole race.
let paintSeq = 0;

async function load() {
  if (!addressable(inbox)) {
    paintStreamNote(unaddressableNote(inbox), true);
    return;
  }
  const seen = paintSeq;
  let result;
  try {
    result = await readJson(threadKey ? api('threads/' + encodeURIComponent(threadKey)) : api('threads'));
  } catch (e) {
    if (seen !== paintSeq) return;
    streamFailed = true;
    paintStreamNote('Stream unavailable — retrying', true);
    return;
  }
  if (seen !== paintSeq) return;
  if (result.status === 404) {
    // Not a transient failure: the thread is not there.
    streamFailed = false;
    paintStreamNote(result.body && typeof result.body.error === 'string' ? result.body.error : 'not found', true);
    return;
  }
  if (result.status !== 200) {
    streamFailed = true;
    paintStreamNote('Stream unavailable — retrying', true);
    return;
  }
  paint(Array.isArray(result.body) ? result.body : [result.body]);
}

// ---------- reader ----------

let activeTab = 'preview';
let readerMissing = false;
let topZone = null;
let tabStrip = null;
let tabBody = null;
// The preview frame lives in its own slot, hidden rather than removed while
// another tab shows, so a tab change or new enrichment never reloads it.
let previewSlot = null;
let otherSlot = null;
let previewFor = null;
// The one mail whose preview may load remote content. Consent is per
// selection and never stored: choosing another mail, or coming back to this
// one later, starts with remote content off.
let remoteFor = null;

const PREVIEW_NOTE =
  'Rendered in a sandbox with scripts, forms and navigation off; remote images, stylesheets and fonts are blocked. Inline images show only for PNG, JPEG, GIF or WebP parts referenced as cid: in an img src, kept at ingest, at most 256 KiB each and 2 MiB per preview. Missing or ambiguous Content-IDs, SVG and other types, parts marked as attachments, CSS or srcset references, unstored or mismatched bytes, and mail over 8 MiB stay broken. HTML over 2 MiB, or a preview over 4 MiB, is refused.';
const REMOTE_WARNING =
  "Loading contacts the sender's hosts. Your browser fetches the images, stylesheets and fonts itself: those hosts see your IP address and may receive cookies or credentials your browser holds for them, can redirect, and can be local or private addresses. Scripts, forms and navigation stay off.";

function select(id, show) {
  if (id !== selectedId) remoteFor = null;
  selectedId = id;
  fresh.delete(id);
  for (const [rowId, row] of rowButtons) {
    row.setAttribute('aria-current', String(rowId === id));
    if (rowId === id) row.classList.remove('fresh');
  }
  if (show) panes.dataset.pane = 'reader';
  if (mode !== 'inbox') {
    newIds.delete(id);
    const known = summaryOf(id);
    if (known) openHistory(known.inbox);
    readMail(id);
    schedulePaint();
  }
  enrich(id, true);
  pump();
  paintReader();
}

// ---------- the open mail and its inbox's history (stream and wall) ----------

const HISTORY_PAGE = 100;
const MAIL_MAX = 256;
const goneIds = new Set();
const mailFailed = new Set();
let mailReading = null;

// The whole stored mail for the reader, read once by id from the existing
// message route. A 404 is final; anything else is retried on the tick.
async function readMail(id) {
  if (mailById.has(id) || goneIds.has(id) || mailReading === id) return;
  mailReading = id;
  try {
    const result = await readJson('/api/v1/messages/' + encodeURIComponent(id));
    if (result.status === 404) {
      goneIds.add(id);
      mailFailed.delete(id);
    } else if (result.status === 200 && result.body && result.body.id === id) {
      keepMail(result.body);
      mailFailed.delete(id);
    } else {
      mailFailed.add(id);
    }
  } catch (e) {
    mailFailed.add(id);
  } finally {
    if (mailReading === id) mailReading = null;
  }
  if (id === selectedId) paintReader();
}

// A bounded cache of whole mails; the open one is never evicted.
function keepMail(email) {
  mailById.delete(email.id);
  mailById.set(email.id, email);
  const open = mailById.get(selectedId);
  while (mailById.size > MAIL_MAX) mailById.delete(mailById.keys().next().value);
  if (open && !mailById.has(selectedId)) mailById.set(selectedId, open);
}

// One inbox's stored mail, newest first, in bounded pages of its existing
// message list. `token` makes a late answer for an earlier inbox (or an
// earlier refresh) harmless.
const history = { inbox: null, items: [], total: null, failed: false, loading: false, again: false, token: 0 };

function openHistory(name) {
  if (history.inbox === name) return;
  history.inbox = name;
  history.items = [];
  history.total = null;
  history.failed = false;
  // A read still out for the previous inbox is void: the token drops its
  // answer, so it must not hold the loader or the queued refresh either.
  history.loading = false;
  history.again = false;
  history.token++;
  clearState = 'idle';
  clearTarget = null;
  // The previous inbox's Clear goes at once; this inbox's comes with its
  // history.
  renderClear();
  $('reader-inbox').textContent = name;
  refreshHistory();
}

function byReceipt(a, b) {
  if (a.received_ms !== b.received_ms) return b.received_ms - a.received_ms;
  return a.id < b.id ? 1 : a.id > b.id ? -1 : 0;
}

// Re-read the pages already shown (at least one, at most the list's cap) and
// replace the history with the answer; a refresh asked for while one runs
// runs once more after it.
async function refreshHistory() {
  if (history.inbox === null || !addressable(history.inbox)) return;
  if (history.loading) {
    history.again = true;
    return;
  }
  history.loading = true;
  const token = history.token;
  const want = Math.min(LIST_CAP, Math.max(HISTORY_PAGE, history.items.length));
  try {
    const result = await readJson(api('messages?limit=' + want + '&offset=0', history.inbox));
    if (token !== history.token) return;
    if (result.status !== 200 || !result.body || !Array.isArray(result.body.emails)) throw new Error('history');
    history.items = result.body.emails.filter((email) => email && typeof email.id === 'string').sort(byReceipt);
    history.total = typeof result.body.total === 'number' ? result.body.total : history.items.length;
    history.failed = false;
    for (const email of history.items) keepMail(email);
    noticeRemoved();
  } catch (e) {
    if (token === history.token) history.failed = true;
  } finally {
    if (token === history.token) history.loading = false;
  }
  if (token !== history.token) return;
  renderClear();
  // A mail the refresh found removed gets the reader's not-found state; an
  // open mail repaints only its top, keeping the preview frame.
  if (topZone && mailById.has(selectedId)) paintTop();
  else if (selectedId !== null) paintReader();
  if (history.again) {
    history.again = false;
    refreshHistory();
  }
}

// The next page of older mail, merged by id.
async function olderHistory() {
  if (history.inbox === null || !addressable(history.inbox) || history.loading) return;
  history.loading = true;
  const token = history.token;
  try {
    const result = await readJson(api('messages?limit=' + HISTORY_PAGE + '&offset=' + history.items.length, history.inbox));
    if (token !== history.token) return;
    if (result.status !== 200 || !result.body || !Array.isArray(result.body.emails)) throw new Error('history');
    const merged = new Map(history.items.map((email) => [email.id, email]));
    for (const email of result.body.emails) if (email && typeof email.id === 'string') merged.set(email.id, email);
    history.items = Array.from(merged.values()).sort(byReceipt);
    if (typeof result.body.total === 'number') history.total = result.body.total;
    history.failed = false;
  } catch (e) {
    if (token === history.token) history.failed = true;
  } finally {
    if (token === history.token) history.loading = false;
  }
  if (token !== history.token) return;
  if (topZone && mailById.has(selectedId)) paintTop();
  // A refresh asked for while this page was read runs now.
  if (history.again) {
    history.again = false;
    refreshHistory();
  }
}

// A complete history that no longer holds the open mail means the mail was
// removed: the reader says so instead of showing a stale copy.
function noticeRemoved() {
  if (selectedId === null || history.total === null || history.items.length < history.total) return;
  const open = summaryOf(selectedId) || mailById.get(selectedId);
  if (!open || open.inbox !== history.inbox) return;
  if (!history.items.some((email) => email.id === selectedId)) {
    mailById.delete(selectedId);
    goneIds.add(selectedId);
  }
}

function gapText(ms) {
  if (ms < 1000) return '+' + ms + ' ms';
  if (ms < 60000) return '+' + (ms / 1000).toFixed(1) + ' s';
  if (ms < 3600000) return '+' + Math.floor(ms / 60000) + ' min ' + Math.floor((ms % 60000) / 1000) + ' s';
  return '+' + (ms / 3600000).toFixed(1) + ' h';
}

function historyPanel() {
  const box = panel('This inbox, newest first');
  const head = box.firstChild;
  head.appendChild(el('span', 'muted tnum', history.total === null ? '' : plural(history.total, 'mail', 'mails')));
  const body = el('div', 'panel-body');
  if (!addressable(history.inbox)) body.appendChild(note(unaddressableNote(history.inbox)));
  else if (history.failed && !history.items.length) body.appendChild(note('History unavailable — retrying'));
  else if (history.total === null) body.appendChild(note('Loading this inbox…'));
  const list = el('ol', 'history');
  history.items.forEach((email, i) => {
    const item = el('li', 'hist' + (email.id === selectedId ? ' current' : ''));
    const pick = button('hist-pick', null, () => select(email.id, false));
    pick.setAttribute('aria-current', String(email.id === selectedId));
    pick.appendChild(el('span', 'time tnum', clock(email.received_ms)));
    pick.appendChild(el('span', 'subj', email.subject || '(no subject)'));
    const older = history.items[i + 1];
    // The time between this mail and the one stored before it, from the
    // stored receipt stamps; unknown for the oldest one loaded.
    pick.appendChild(el('span', 'gap tnum', older ? gapText(email.received_ms - older.received_ms) : ''));
    item.appendChild(pick);
    list.appendChild(item);
  });
  if (history.items.length) body.appendChild(list);
  if (history.total !== null && history.items.length < history.total) {
    body.appendChild(button('btn', 'Show older mail (' + history.items.length + ' of ' + history.total + ')', olderHistory));
  }
  box.appendChild(body);
  return box;
}

function stateOf(id, part) {
  const record = cache.get(id);
  return record ? record[part] : null;
}

function panel(label) {
  const box = el('div', 'panel');
  const head = el('div', 'panel-head');
  head.appendChild(el('span', 'label', label));
  box.appendChild(head);
  return box;
}

function linkLine(anchor, url, source) {
  const line = el('li', 'link');
  line.appendChild(el('span', 'anchor', anchor));
  const src = el('span', 'src');
  if (source) src.appendChild(el('span', 'tag', source));
  if (/^http:/i.test(url)) src.appendChild(chip('warning', 'http'));
  src.appendChild(copyControl(url, 'link'));
  line.appendChild(src);
  // Shown and copyable, never a link: the address came from the mail.
  line.appendChild(el('span', 'url', url));
  return line;
}

function attachmentLine(part) {
  const line = el('div', 'link');
  line.appendChild(el('span', 'anchor', part.filename || '(unnamed)'));
  const src = el('span', 'src');
  src.appendChild(el('span', 'tag', bytes(part.size)));
  line.appendChild(src);
  let detail = part.content_type || 'unknown type';
  if (part.ics) {
    // The calendar's own spelling, with its TZID beside it; nothing resolved.
    const when = (value, tzid) => (value ? value + (tzid ? ' (' + tzid + ')' : '') : '—');
    detail =
      'Invite: ' + (part.ics.summary || '(no summary)') + ' · starts ' + when(part.ics.dtstart, part.ics.dtstart_tzid) + ' · ends ' + when(part.ics.dtend, part.ics.dtend_tzid);
  }
  line.appendChild(el('span', 'url plain', detail));
  return line;
}

function extractedPanel(email, projection) {
  const box = panel('Extracted at ingest');
  const body = el('div', 'panel-body');
  const ready = projection && projection.state === 'ok' ? projection.body : null;
  const codes = email.codes || [];

  if (codes.length) {
    const row = el('div', 'codes');
    for (const code of codes) {
      const boxed = el('div', 'codebox');
      boxed.appendChild(el('span', null, code));
      boxed.appendChild(copyControl(code, 'code'));
      row.appendChild(boxed);
    }
    body.appendChild(row);
  }

  const list = el('ul', 'links');
  const links = ready ? ready.links : null;
  const bare = Array.isArray(email.links) ? email.links : [];
  const bareShown = Math.min(bare.length, LIST_CAP);
  if (links) {
    for (const item of links.items) list.appendChild(linkLine(item.anchor_text || '(no anchor text)', item.url, item.source));
  } else if (ready) {
    // The projection is settled and its occurrences are unknown: the bare
    // URLs the mail carried, capped like every list on this page.
    for (let i = 0; i < bareShown; i++) list.appendChild(linkLine('(anchor text unknown)', bare[i], null));
  }
  if (list.childNodes.length) body.appendChild(list);
  if (links && links.total > links.items.length) {
    body.appendChild(el('div', 'note', 'Links: showing ' + links.items.length + ' of ' + links.total));
  }
  if (ready && !links && list.childNodes.length) {
    body.appendChild(el('div', 'note', 'Anchor text is unknown for this mail: its link occurrences were not stored.'));
    if (bare.length > bareShown) body.appendChild(el('div', 'note', 'Links: showing ' + bareShown + ' of ' + bare.length));
  }
  if (!ready && bare.length) {
    body.appendChild(el('div', 'note', failed(projection) ? 'Links unavailable — retrying' : 'Links loading…'));
  }

  const attachments = ready ? ready.attachments : null;
  if (attachments) {
    for (const part of attachments.items) body.appendChild(attachmentLine(part));
    if (attachments.total > attachments.items.length) {
      body.appendChild(el('div', 'note', 'Attachments: showing ' + attachments.items.length + ' of ' + attachments.total));
    }
  } else if (ready) {
    body.appendChild(el('div', 'note', 'The attachment list is unknown for this mail.'));
  } else {
    body.appendChild(el('div', 'note', failed(projection) ? 'Attachments unavailable — retrying' : 'Attachments loading…'));
  }

  if (!codes.length && !list.childNodes.length && attachments && attachments.total === 0) {
    body.appendChild(el('div', 'note', 'No codes, links or attachments in this mail.'));
  }
  box.appendChild(body);
  return box;
}

function mechanismChip(findings, name) {
  let worst = null;
  for (const f of findings) {
    if (typeof f.rule_id === 'string' && f.rule_id.startsWith(name + '.') && (!worst || rank(f.severity) > rank(worst.severity))) worst = f;
  }
  if (!worst) return el('span', 'sev', name + ': no finding');
  const short = worst.rule_id.slice(name.length + 1).replace(/\.v\d+$/, '');
  return chip(worst.severity, name + ': ' + short);
}

// ARC has a typed chain state in the report (decision 0133 section 2), so
// its chip reads that member, not the findings: pass is a positive result.
function arcChip(arc) {
  const state = arc && typeof arc.state === 'string' ? arc.state : 'not_evaluated';
  let text = 'arc: ' + (state === 'not_evaluated' ? 'not evaluated' : state);
  if (state === 'fail' && Number.isInteger(arc.failing_instance)) text += ' (i=' + arc.failing_instance + ')';
  if (state === 'pass') return chip('clean', text);
  if (state === 'fail') return chip('error', text);
  if (state === 'none') return el('span', 'sev', text);
  return chip('info', text);
}

// The authentication row comes from the query-time report, not from ingest,
// and the report has no positive result: no finding is not a verdict.
function authRow(report) {
  const box = el('div', 'panel');
  const row = el('div', 'auth-row');
  row.appendChild(el('span', 'label', 'Authentication (query-time report)'));
  const auth = el('span', 'auth');
  if (!report) {
    auth.appendChild(el('span', 'sev', 'loading…'));
  } else if (report.state === 'failed') {
    auth.appendChild(chip('warning', 'Deliverability unavailable — retrying'));
  } else if (report.state === 'ok') {
    const findings = Array.isArray(report.body.findings) ? report.body.findings : [];
    for (const name of ['dkim', 'spf', 'dmarc']) auth.appendChild(mechanismChip(findings, name));
    auth.appendChild(arcChip(report.body.arc));
  }
  row.appendChild(auth);
  box.appendChild(row);
  return box;
}

function metaRow(list, key, value) {
  list.appendChild(el('dt', null, key));
  list.appendChild(el('dd', null, value));
}

function paintTop() {
  const email = mailById.get(selectedId);
  const projection = stateOf(selectedId, 'projection');
  const report = stateOf(selectedId, 'report');
  const nodes = [];

  const actions = el('div', 'note');
  const standalone = el('a', null, 'Open standalone');
  standalone.href = '/ui/message/' + encodeURIComponent(selectedId);
  actions.appendChild(standalone);
  nodes.push(actions);

  nodes.push(el('h1', 'subject', email.subject || '(no subject)'));
  const meta = el('dl', 'meta');
  if (mode !== 'inbox') metaRow(meta, 'Inbox', email.inbox);
  metaRow(meta, 'From', address(email.from));
  metaRow(meta, 'To', (email.to || []).map(address).join(', ') || '—');
  const sender = email.envelope_from;
  metaRow(meta, 'Envelope', sender === null || sender === undefined ? '—' : sender === '' ? '(null sender)' : sender);
  metaRow(meta, 'Received', email.received_at + ' · ' + bytes(email.size));
  let client = '…';
  if (projection && projection.state === 'ok') {
    client = (projection.body.smtp_helo || '—') + ' (' + (projection.body.smtp_client_ip || '—') + ')';
  } else if (failed(projection)) {
    client = 'Details unavailable — retrying';
  }
  metaRow(meta, 'Client', client);
  nodes.push(meta);
  nodes.push(extractedPanel(email, projection));
  if (mode !== 'inbox') nodes.push(historyPanel());
  nodes.push(authRow(report));
  topZone.replaceChildren(...nodes);
}

function note(text) {
  return el('div', 'note', text);
}

function previewSrc(id, remote) {
  return '/ui/message/' + encodeURIComponent(id) + '/preview' + (remote ? '?remote=1' : '');
}

function previewTab(email, id) {
  if (!email.html) return [note('No HTML part.')];
  // The bare sandbox: set before the frame has a source and before it is
  // attached, with no token added. Scripts, forms, popups and the page's own
  // origin stay off; the document's own policy says the same again.
  const frame = document.createElement('iframe');
  frame.className = 'preview';
  frame.setAttribute('sandbox', '');
  frame.setAttribute('title', 'HTML preview, scripts disabled');
  frame.src = previewSrc(id, remoteFor === id);
  const load = button('btn', 'Load remote content', () => {
    // A frame that no longer belongs to the open mail grants nothing.
    if (selectedId !== id || previewFor !== id) return;
    remoteFor = id;
    load.disabled = true;
    frame.src = previewSrc(id, true);
  });
  load.disabled = remoteFor === id;
  const bar = el('div', 'preview-bar');
  bar.appendChild(load);
  bar.appendChild(el('span', 'note', REMOTE_WARNING));
  return [bar, frame, note(PREVIEW_NOTE)];
}

function textTab(email) {
  return [email.text ? el('pre', 'text', email.text) : note('No text part.')];
}

function deliverabilityTab(report) {
  const nodes = [];
  if (!report) {
    nodes.push(note('Loading the report…'));
  } else if (report.state === 'failed') {
    nodes.push(notice('Deliverability unavailable — retrying', true));
  } else if (report.state === 'ok') {
    const findings = Array.isArray(report.body.findings) ? report.body.findings : [];
    nodes.push(note('Rule set ' + report.body.rule_set_id + ' · weight ' + report.body.total + '. Computed from the stored bytes when asked for (query time), never on the SMTP path.'));
    if (!findings.length) nodes.push(chip('clean', 'No findings from this rule set.'));
    const list = el('ul', 'findings');
    for (const f of findings.slice().sort((a, b) => rank(b.severity) - rank(a.severity))) {
      const item = el('li', 'finding');
      item.appendChild(chip(f.severity, f.severity));
      item.appendChild(el('span', 'rule', f.rule_id));
      item.appendChild(el('span', 'loc', locationText(f.location)));
      item.appendChild(el('span', 'hint', f.fix_hint));
      list.appendChild(item);
    }
    nodes.push(list);
  }
  const foot = note('No findings does not mean the mail will be delivered. These are demo and bulk-sender checks only.');
  foot.classList.add('gap');
  nodes.push(foot);
  return nodes;
}

function snippet(title, text) {
  const box = el('div');
  box.appendChild(el('div', 'snip-title', title));
  const snip = el('div', 'snip');
  snip.appendChild(el('pre', null, text));
  snip.appendChild(copyControl(text, 'snippet'));
  box.appendChild(snip);
  return box;
}

function testsTab(email, projection) {
  const box = email.inbox;
  const base = location.origin + '/api/v1/inboxes/' + shellSegment(box);
  const held = mode === 'inbox' ? (inboxCounts.has(box) ? inboxCounts.get(box) : heldCount()) : scopeCount();
  const args = { inbox: box, timeout_ms: 10000 };
  let tool = 'swarmail_wait_for_email';
  let title = 'Agent: wait for mail (MCP)';
  if (email.codes && email.codes.length) {
    tool = 'swarmail_wait_for_code';
    title = 'Agent: wait for the code (MCP)';
  } else if (email.links && email.links.length) {
    tool = 'swarmail_wait_for_link';
    title = 'Agent: wait for the link (MCP)';
    const items = projection && projection.state === 'ok' && projection.body.links ? projection.body.links.items : [];
    const labelled = items.find((item) => typeof item.anchor_text === 'string' && item.anchor_text && item.anchor_text.length <= 200);
    // The selector is a regular expression: quote the label.
    if (labelled) args.anchor_text = escapeRegex(labelled.anchor_text);
  }
  const wrap = el('div', 'panel-body');
  wrap.appendChild(snippet('Wait for the next mail (REST)', "curl -s '" + base + "/await?timeout_ms=10000'"));
  wrap.appendChild(snippet('Assert exactly ' + plural(held, 'mail', 'mails') + ' (REST)', "curl -s '" + base + '/assert?count=' + held + "'"));
  wrap.appendChild(snippet(title, JSON.stringify({ tool: tool, arguments: args }, null, 2)));
  return [wrap];
}

// key, element id, label: the ids are fixed names, never mail data.
const TABS = [
  ['preview', 'tab-preview', 'Preview'],
  ['text', 'tab-text', 'Text'],
  ['deliverability', 'tab-deliverability', 'Deliverability'],
  ['tests', 'tab-tests', 'For your test'],
];

function paintTabBody() {
  const email = mailById.get(selectedId);
  const preview = activeTab === 'preview';
  if (preview && previewFor !== selectedId) {
    previewFor = selectedId;
    previewSlot.replaceChildren(...previewTab(email, selectedId));
  }
  previewSlot.hidden = !preview;
  otherSlot.hidden = preview;
  let nodes = [];
  if (activeTab === 'text') nodes = textTab(email);
  else if (activeTab === 'deliverability') nodes = deliverabilityTab(stateOf(selectedId, 'report'));
  else if (activeTab === 'tests') nodes = testsTab(email, stateOf(selectedId, 'projection'));
  otherSlot.replaceChildren(...nodes);
  for (const tab of tabStrip.childNodes) tab.setAttribute('aria-selected', String(tab.dataset.key === activeTab));
}

function paintTabLabels() {
  const report = stateOf(selectedId, 'report');
  const n = report && report.state === 'ok' && Array.isArray(report.body.findings) ? report.body.findings.length : 0;
  $('tab-deliverability').textContent = 'Deliverability' + (n ? ' (' + n + ')' : '');
}

function paintReader() {
  const body = $('reader-body');
  body.replaceChildren();
  topZone = null;
  readerMissing = selectedId !== null && !mailById.has(selectedId);
  if (selectedId === null) {
    body.appendChild(notice('Pick a mail to read it.'));
    return;
  }
  const projection = stateOf(selectedId, 'projection');
  if (mode !== 'inbox' && readerMissing && !goneIds.has(selectedId) && !(projection && projection.state === 'gone')) {
    // Not read yet, or the read failed and the tick retries it.
    if (!mailFailed.has(selectedId)) readMail(selectedId);
    body.appendChild(notice(mailFailed.has(selectedId) ? 'Message unavailable — retrying' : 'Loading the message…', mailFailed.has(selectedId)));
    return;
  }
  if (readerMissing || (projection && projection.state === 'gone')) {
    body.appendChild(notice('Message not found (pruned or cleared).', true));
    return;
  }
  topZone = el('div', 'reader-top');
  body.appendChild(topZone);
  const box = el('div', 'panel');
  tabStrip = el('div', 'tabs');
  tabStrip.setAttribute('role', 'tablist');
  for (const [key, id, label] of TABS) {
    const tab = button('tab', label, () => {
      activeTab = key;
      paintTabBody();
    });
    tab.id = id;
    tab.dataset.key = key;
    tab.setAttribute('role', 'tab');
    tabStrip.appendChild(tab);
  }
  box.appendChild(tabStrip);
  tabBody = el('div', 'tabpanel');
  tabBody.setAttribute('role', 'tabpanel');
  previewSlot = el('div');
  otherSlot = el('div');
  previewFor = null;
  tabBody.appendChild(previewSlot);
  tabBody.appendChild(otherSlot);
  box.appendChild(tabBody);
  body.appendChild(box);
  paintTop();
  paintTabLabels();
  paintTabBody();
}

// New enrichment for the open mail: repaint what depends on it. The preview
// and text tabs do not, so the preview frame is never reloaded.
function refreshReader() {
  const projection = stateOf(selectedId, 'projection');
  if (!topZone || (projection && projection.state === 'gone')) {
    paintReader();
    return;
  }
  paintTop();
  paintTabLabels();
  if (activeTab === 'deliverability' || activeTab === 'tests') paintTabBody();
}

$('back').addEventListener('click', () => {
  if (mode === 'wall') {
    panes.dataset.pane = 'wall';
    panes.dataset.open = 'false';
    paintWall();
  } else {
    panes.dataset.pane = 'stream';
  }
});
if ($('back-rail')) {
  $('back-rail').addEventListener('click', () => {
    panes.dataset.pane = 'inboxes';
  });
}

// ---------- the live stream across every inbox (`/`) ----------
//
// The store-wide feed sends a scan — `begin`, `rows` chunks, `end` — and then
// one `arrival` per accepted mail. A scan is staged by id and published only
// at its `end`, so an interrupted scan never replaces the last complete
// view. Rows are kept by id everywhere: a mail seen in a scan and again as
// an arrival is one row, and a repeated notification never reorders it.

const STREAM_PAGE = 200;
const IDLE_MS = 600000;
const PALETTE = 8;
let members = new Map();
let staged = null;
let begins = 0;
let baseline = false;
let interrupted = false;
// Two independent holds keep the painted list still: the Live/Paused
// control and an active mail search. The first hold takes the baseline
// (`frozen`); receipts observed while either holds are counted once in
// `pending` and painted only when both have ended.
let manualPause = false;
let searchHold = false;
let frozen = null;
let pausedInterrupted = false;
const pending = new Map();
const newIds = new Set();
const chosenInboxes = new Set();
const predicates = new Set();
let shownRows = STREAM_PAGE;
let paintQueued = false;
let streamRowsKey = null;
let chipsKey = null;
const rowNodes = new Map();

// A stable palette slot per inbox name (FNV-1a over its UTF-16 units): the
// colour is a class from a fixed table; the name is always shown as text.
function paletteOf(name) {
  let hash = 2166136261;
  for (let i = 0; i < name.length; i++) {
    hash ^= name.charCodeAt(i);
    hash = Math.imul(hash, 16777619) >>> 0;
  }
  return 'ib-' + (hash % PALETTE);
}

function inboxTag(name) {
  const tag = el('span', 'ibox');
  tag.appendChild(el('span', 'dot ' + paletteOf(name)));
  tag.appendChild(el('span', 'ibox-name', name));
  return tag;
}

// A display string from a summary: its text, marked when the server cut it.
function shown(display, fallback) {
  if (!display || typeof display.text !== 'string') return fallback;
  return display.truncated ? display.text + '…' : display.text;
}

function validSummary(s) {
  return Boolean(s) && typeof s.id === 'string' && typeof s.inbox === 'string' && typeof s.received_ms === 'number';
}

function summaryOf(id) {
  return (frozen && frozen.get(id)) || members.get(id) || pending.get(id) || wallSummary(id) || null;
}

// The membership the list paints: the frozen one while held.
function painted() {
  return frozen !== null ? frozen : members;
}

function held() {
  return manualPause || searchHold;
}

// Take a hold. Before the first complete scan there is no baseline yet:
// that scan's end takes it, so initial history is never counted as new.
function hold(kind) {
  const first = !held();
  if (kind === 'pause') manualPause = true;
  else searchHold = true;
  if (first && baseline) freeze();
}

function freeze() {
  frozen = new Map(members);
  pending.clear();
  pausedInterrupted = false;
}

// End a hold. When neither holds any more, every receipt observed meanwhile
// joins the list once, marked new — including ones the store has removed
// since. A repair scan still running publishes its own membership at its
// end, so each released receipt joins that scan too: one the store removed
// since is not in the scan, and would vanish again just after it was shown.
function release(kind) {
  if (kind === 'pause') manualPause = false;
  else searchHold = false;
  if (held() || frozen === null) return;
  for (const [id, s] of pending) {
    if (!members.has(id)) members.set(id, s);
    if (staged !== null && !staged.has(id)) staged.set(id, s);
    newIds.add(id);
  }
  pending.clear();
  frozen = null;
  pausedInterrupted = false;
}

function matches(s) {
  if (chosenInboxes.size && !chosenInboxes.has(s.inbox)) return false;
  if (predicates.has('code') && !(s.codes && s.codes.total > 0)) return false;
  if (predicates.has('link') && !(s.links && s.links.total > 0)) return false;
  if (predicates.has('attachment') && !(s.attachment_count > 0)) return false;
  return true;
}

function schedulePaint() {
  if (paintQueued) return;
  paintQueued = true;
  requestAnimationFrame(() => {
    paintQueued = false;
    if (mode === 'wall') paintWall();
    else paintStream();
  });
}

function streamRow(s) {
  let row = rowNodes.get(s.id);
  if (!row) {
    row = el('button', 'srow');
    row.type = 'button';
    row.appendChild(el('span', 'when tnum', clock(s.received_ms)));
    row.appendChild(inboxTag(s.inbox));
    row.appendChild(el('span', 'from', shown(s.sender, '(no sender)')));
    const subject = el('span', 'subj');
    subject.appendChild(el('span', 'newmark', 'new'));
    subject.appendChild(el('span', 'subj-text', shown(s.subject, '(no subject)')));
    row.appendChild(subject);
    const chips = el('span', 'chips');
    const codes = s.codes && Array.isArray(s.codes.items) ? s.codes : { total: 0, items: [] };
    const links = s.links && Array.isArray(s.links.items) ? s.links : { total: 0, items: [] };
    for (const code of codes.items) chips.appendChild(el('span', 'tag code', shown(code, '')));
    if (codes.total > codes.items.length) chips.appendChild(el('span', 'tag', '+' + (codes.total - codes.items.length) + ' codes'));
    if (links.items.length) chips.appendChild(el('span', 'tag link', shown(links.items[0], '')));
    if (links.total > 1) chips.appendChild(el('span', 'tag', '+' + (links.total - 1) + ' links'));
    if (s.attachment_count > 0) chips.appendChild(el('span', 'tag file', shown(s.first_attachment, plural(s.attachment_count, 'attachment', 'attachments'))));
    row.appendChild(chips);
    row.appendChild(el('span', 'size tnum', bytes(s.size)));
    row.addEventListener('click', () => select(s.id, true));
    rowNodes.set(s.id, row);
  }
  row.classList.toggle('is-new', newIds.has(s.id));
  row.setAttribute('aria-current', String(s.id === selectedId));
  return row;
}

function paintChips(source) {
  const slot = $('inbox-chips');
  const counts = new Map();
  for (const s of source.values()) counts.set(s.inbox, (counts.get(s.inbox) || 0) + 1);
  for (const name of chosenInboxes) if (!counts.has(name)) counts.set(name, 0);
  // Code-unit order, as the server sorts names: never the browser's locale.
  const names = Array.from(counts.keys()).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
  const key = JSON.stringify(names.map((name) => [name, counts.get(name), chosenInboxes.has(name)]));
  if (key === chipsKey) return;
  chipsKey = key;
  slot.replaceChildren();
  for (const name of names) {
    const chip = button('fchip', null, () => {
      if (chosenInboxes.has(name)) chosenInboxes.delete(name);
      else chosenInboxes.add(name);
      shownRows = STREAM_PAGE;
      if (search.active) searchEdited();
      paintStream();
    });
    setPressed(chip, chosenInboxes.has(name));
    chip.appendChild(el('span', 'dot ' + paletteOf(name)));
    chip.appendChild(el('span', 'ibox-name', name));
    chip.appendChild(el('span', 'muted tnum', String(counts.get(name))));
    slot.appendChild(chip);
  }
}

function paintPause() {
  const node = $('pause');
  node.disabled = !baseline;
  setPressed(node, manualPause);
  let text = 'Live';
  if (manualPause) text = 'Paused · ' + (pausedInterrupted ? 'at least ' : '') + pending.size + ' new';
  node.lastChild.textContent = text;
  node.setAttribute('title', manualPause ? 'Resume to show the mail that arrived while paused' : 'Pause to hold the list still while reading');
}

// What the feed's state means for what is shown: a repair still running,
// and a history the feed may have missed part of. The stream shows it above
// its list; the wall, whose feed runs only during a search, in the search
// note.
function feedNoteText() {
  let text = '';
  if (staged !== null && baseline) text = 'Catching up with the store…';
  if (interrupted) {
    text = (text ? text + ' ' : '') + 'The feed was interrupted: every mail still stored is listed, but mail deleted, evicted or lost to a restart while disconnected may be missing.';
  }
  return text;
}

function paintFeedNote() {
  const node = $('feed-note');
  const text = feedNoteText();
  node.textContent = text;
  node.hidden = !text;
}

function paintStream() {
  paintPause();
  paintFeedNote();
  const source = painted();
  paintChips(source);
  // The content filters are set aside while a search shows its results,
  // and come back as they were when it is cleared.
  for (const node of document.querySelectorAll('[data-filter]')) node.disabled = search.active;
  const found = search.active ? searchRows() : null;
  const all = found ? found.rows : Array.from(source.values()).filter(matches).sort(byReceipt);
  const count = $('stream-count');
  count.textContent = baseline && !found ? plural(source.size, 'mail', 'mails') + (all.length < source.size ? ' · ' + all.length + ' shown' : '') : '';
  const page = found ? all : all.slice(0, shownRows);
  paintSearchNote(found);
  // Rebuild only when the rows or their marks changed: a fresh node per
  // paint would drop focus and swallow a click that straddles it.
  const key = JSON.stringify([page.map((s) => [s.id, newIds.has(s.id)]), selectedId, baseline, streamFailed, source.size, found ? search.state : null]);
  if (key !== streamRowsKey) {
    streamRowsKey = key;
    const nodes = page.map(streamRow);
    if (found) {
      if (!page.length && search.state === 'done') nodes.push(notice('No mail matches this search.'));
    } else if (!baseline) {
      nodes.push(streamFailed ? notice('Stream unavailable — retrying', true) : notice('Connecting to the live feed…'));
    } else if (!source.size) {
      nodes.push(notice('Empty and live. Send mail to any inbox and it appears here as it is accepted.'));
    } else if (!all.length) {
      nodes.push(notice('No mail matches these filters. Clear a filter to see more.'));
    }
    view.replaceChildren(...nodes);
    for (const id of Array.from(rowNodes.keys())) if (!source.has(id) && !pending.has(id)) rowNodes.delete(id);
  }
  const more = $('more-slot');
  more.replaceChildren();
  if (!found && all.length > page.length) {
    more.appendChild(
      button('btn', 'Show ' + Math.min(STREAM_PAGE, all.length - page.length) + ' more of ' + (all.length - page.length), () => {
        shownRows += STREAM_PAGE;
        paintStream();
      })
    );
  }
}

// A receipt seen while held that the frozen list does not hold: counted,
// kept, and shown on release even if the store has removed it since.
function observe(s) {
  if (frozen !== null && !frozen.has(s.id) && !pending.has(s.id)) pending.set(s.id, s);
}

function onBegin(data) {
  begins++;
  if (begins > 1 || (data && data.reason === 'lag')) {
    interrupted = true;
    if (frozen !== null) pausedInterrupted = true;
  }
  staged = new Map();
  streamFailed = false;
  schedulePaint();
}

function onRows(list) {
  if (staged === null || !Array.isArray(list)) return;
  for (const s of list) {
    if (!validSummary(s)) continue;
    staged.set(s.id, s);
    if (baseline) observe(s);
  }
  if (frozen !== null) schedulePaint();
}

function onEnd() {
  if (staged === null) return;
  const before = members;
  members = staged;
  staged = null;
  // Mail first seen in a repair scan arrived while the feed was behind; a
  // mark on mail the store no longer holds is dropped.
  if (baseline && frozen === null) for (const id of members.keys()) if (!before.has(id)) newIds.add(id);
  for (const id of Array.from(newIds)) if (!members.has(id)) newIds.delete(id);
  const first = !baseline;
  baseline = true;
  // A hold taken while the first scan ran starts from that scan.
  if (first && held()) freeze();
  if (history.inbox !== null) refreshHistory();
  // The first complete scan opens the newest mail on the stream, as an
  // inbox page does; on a phone the list stays in front until a row is
  // chosen. While a search shows its results, the newest mail may not be
  // one of them, so nothing is opened for the reader.
  if (first && mode === 'stream' && selectedId === null && !search.active && members.size) {
    select(Array.from(members.values()).sort(byReceipt)[0].id, false);
  }
  schedulePaint();
}

function onArrival(s) {
  if (!validSummary(s)) return;
  if (staged !== null) staged.set(s.id, s);
  if (members.has(s.id)) return;
  members.set(s.id, s);
  if (!baseline) return;
  if (frozen !== null) {
    observe(s);
    schedulePaint();
  } else {
    newIds.add(s.id);
    schedulePaint();
  }
  if (s.inbox === history.inbox) refreshHistory();
}

function togglePause() {
  if (!baseline) return;
  if (manualPause) release('pause');
  else hold('pause');
  paintStream();
}

function bindStreamControls() {
  $('pause').addEventListener('click', togglePause);
  for (const node of document.querySelectorAll('[data-filter]')) {
    node.addEventListener('click', () => {
      const name = node.dataset.filter;
      if (predicates.has(name)) predicates.delete(name);
      else predicates.add(name);
      setPressed(node, predicates.has(name));
      shownRows = STREAM_PAGE;
      paintStream();
    });
  }
  $('clear-filters').addEventListener('click', () => {
    const scoped = chosenInboxes.size > 0;
    chosenInboxes.clear();
    predicates.clear();
    for (const node of document.querySelectorAll('[data-filter]')) setPressed(node, false);
    shownRows = STREAM_PAGE;
    if (search.active && scoped) searchEdited();
    paintStream();
  });
}

// ---------- the inbox wall (`/ui/wall`) ----------
//
// One tile per inbox, from the paged inbox list: each item carries the
// inbox's newest mail as a summary, so the wall never asks per tile. A walk
// reads every page and is published only when complete; a failed walk
// keeps the last good wall.

const WALL_PAGE = 250;
let wallItems = [];
let wallLoaded = false;
let wallFailed = false;
let wallBusy = false;
let wallKey = null;
let wallSort = 'latest';
let hideIdle = false;
let wallOpen = null;
let wallOpenSeen = null;

function wallSummary(id) {
  for (const item of wallItems) if (item.newest && item.newest.id === id) return item.newest;
  return null;
}

async function readWall() {
  if (wallBusy) return;
  wallBusy = true;
  const seen = new Map();
  try {
    let offset = 0;
    for (;;) {
      const result = await readJson('/api/v1/inboxes?limit=' + WALL_PAGE + '&offset=' + offset);
      if (result.status !== 200 || !Array.isArray(result.body)) throw new Error('wall');
      for (const item of result.body) {
        if (item && typeof item.name === 'string' && typeof item.count === 'number' && !seen.has(item.name)) {
          const newest = validSummary(item.newest) ? item.newest : null;
          seen.set(item.name, { name: item.name, count: item.count, newest: newest, latest: newest, order: seen.size });
        }
      }
      if (result.body.length < WALL_PAGE) break;
      offset += WALL_PAGE;
    }
    wallItems = Array.from(seen.values());
    wallLoaded = true;
    wallFailed = false;
  } catch (e) {
    wallFailed = true;
  } finally {
    wallBusy = false;
  }
  followOpenInbox();
  paintWall();
}

// The open side panel follows its inbox: new mail, a clear or a removal
// refreshes its history.
function followOpenInbox() {
  if (wallOpen === null) return;
  const item = wallItems.find((entry) => entry.name === wallOpen);
  const seen = item ? item.count + ':' + (item.newest ? item.newest.id : '') : 'gone';
  if (seen !== wallOpenSeen) {
    wallOpenSeen = seen;
    refreshHistory();
  }
}

// How old a stamp is at one clock reading; a stamp in the future is zero.
function ageOf(ms, now) {
  return Math.max(0, now - ms);
}

// "new" under a minute, minutes up to and including ten, "idle" beyond.
function ageLabel(age) {
  if (age < 60000) return 'new';
  if (age <= IDLE_MS) return Math.floor(age / 60000) + ' min ago';
  return 'idle';
}

// Hide idle drops only inboxes whose newest mail is more than ten minutes
// old; an inbox with no mail has no age and stays. Ties break by the
// server's name order.
function wallOrder(now) {
  const items = (search.active ? searchTiles() : wallItems).filter((item) => !(hideIdle && item.latest && ageOf(item.latest.received_ms, now) > IDLE_MS));
  const byName = (a, b) => a.order - b.order;
  // An unknown count (a search tile not yet in the wall list) sorts last.
  const countOf = (item) => (item.count === null ? -1 : item.count);
  if (wallSort === 'name') return items.sort(byName);
  if (wallSort === 'count') return items.sort((a, b) => countOf(b) - countOf(a) || byName(a, b));
  return items.sort((a, b) => {
    if (a.latest && b.latest) return b.latest.received_ms - a.latest.received_ms || byName(a, b);
    if (a.latest) return -1;
    if (b.latest) return 1;
    return byName(a, b);
  });
}

// The address an empty tile shows: a routed address when this server has a
// route domain and the name is a routable label (decision 0112), else the
// inbox's own name.
function emptyAddress(name) {
  const domain = view.dataset.routeDomain;
  return domain && /^[a-z0-9-]{1,63}$/.test(name) ? 'agent@' + name + '.' + domain : name;
}

function tile(item, now) {
  const node = el('button', 'tile');
  node.type = 'button';
  node.setAttribute('aria-current', String(item.name === wallOpen));
  const head = el('span', 'tile-head');
  head.appendChild(inboxTag(item.name));
  const s = item.newest;
  if (item.latest) {
    const label = ageLabel(ageOf(item.latest.received_ms, now));
    const age = el('span', 'age', label);
    age.dataset.age = label === 'new' || label === 'idle' ? label : 'recent';
    head.appendChild(age);
  }
  node.appendChild(head);
  if (s) {
    node.appendChild(el('span', 'tile-subj', shown(s.subject, '(no subject)')));
    node.appendChild(el('span', 'tile-from', shown(s.sender, '(no sender)')));
    if (s.codes && s.codes.total > 0) node.appendChild(el('span', 'answer code', shown(s.codes.items[0], '')));
    else if (s.links && s.links.total > 0) node.appendChild(el('span', 'answer link', shown(s.links.items[0], '')));
    else if (s.attachment_count > 0) node.appendChild(el('span', 'answer file', shown(s.first_attachment, plural(s.attachment_count, 'attachment', 'attachments'))));
    else if (s.joined === false) node.appendChild(el('span', 'answer none', baseline ? 'This mail is no longer stored' : 'Loading its code or link…'));
    else node.appendChild(el('span', 'answer none', 'No code, link or attachment'));
  } else {
    node.appendChild(el('span', 'answer none', 'No mail yet'));
    node.appendChild(el('span', 'tile-from', emptyAddress(item.name)));
  }
  // Only a search tile can lack a count: its inbox is not in the wall list
  // yet, and the next refresh fills it in.
  node.appendChild(el('span', 'tile-count muted tnum', item.count === null ? 'Count and activity not known yet' : plural(item.count, 'mail', 'mails')));
  node.addEventListener('click', () => openTile(item));
  return node;
}

function openTile(item) {
  wallOpen = item.name;
  wallOpenSeen = item.count + ':' + (item.newest ? item.newest.id : '');
  panes.dataset.open = 'true';
  panes.dataset.pane = 'reader';
  openHistory(item.name);
  if (item.newest) {
    select(item.newest.id, true);
  } else {
    selectedId = null;
    paintReader();
  }
  paintWall();
}

function paintWall(nowArg) {
  if (mode !== 'wall') return;
  const now = typeof nowArg === 'number' ? nowArg : Date.now();
  const items = wallOrder(now);
  paintSearchNote(null);
  $('wall-empty').hidden = !wallLoaded || wallItems.length > 0 || search.active;
  const problem = $('wall-note');
  problem.hidden = !wallFailed;
  problem.textContent = wallFailed ? 'Wall unavailable — retrying; showing the last good answer.' : '';
  $('wall-total').textContent = wallLoaded ? plural(wallItems.length, 'inbox', 'inboxes') : '';
  const key = JSON.stringify([
    wallOpen,
    items.map((item) => [
      item.name,
      item.count,
      item.newest ? item.newest.id : null,
      item.newest ? item.newest.joined !== false : null,
      item.latest ? ageLabel(ageOf(item.latest.received_ms, now)) : null,
    ]),
    wallLoaded,
    search.active ? [search.state, baseline] : null,
  ]);
  if (key === wallKey) return;
  wallKey = key;
  const nodes = items.map((item) => tile(item, now));
  if (search.active) {
    if (!items.length && search.state === 'done') nodes.push(notice('No inbox has mail matching this search.'));
  } else if (wallLoaded && wallItems.length && !items.length) {
    nodes.push(notice('Every inbox has been idle for more than ten minutes. Show idle inboxes to see them.'));
  }
  if (!wallLoaded && !wallFailed) nodes.push(notice('Loading the wall…'));
  view.replaceChildren(...nodes);
}

function bindWallControls() {
  const sort = $('wall-sort');
  sort.addEventListener('change', () => {
    wallSort = sort.value;
    paintWall();
  });
  const idle = $('hide-idle');
  idle.addEventListener('click', () => {
    hideIdle = !hideIdle;
    setPressed(idle, hideIdle);
    paintWall();
  });
}

// ---------- mail search (stream and wall) ----------
//
// One box in the status bar finds stored mail through the existing search
// route (named once, in searchUrl). One owner holds the debounce timer, the generation
// and the request: an edit, a field change or a scope change invalidates
// the generation at once; at most one request is outstanding; an answer
// for an older generation is dropped, never painted; and one action sends
// at most eight requests. Query, labels and returned fields reach the page
// as text only.

const SEARCH_DELAY_MS = 250;
const SEARCH_PAGE = 50;
const SEARCH_BUDGET = 8;
const searchInput = $('search-q');
const searchKind = $('search-kind');
const search = {
  gen: 0,
  ready: -1,
  started: -1,
  timer: 0,
  inflight: false,
  active: false,
  query: '',
  kind: 'containing',
  // The stream's scopes (inbox names, or null for every inbox) and the
  // next one to read; the wall's next offset into one global search.
  scopes: [],
  next: 0,
  start: 0,
  exhausted: false,
  // Stream: every hit read, by id. Wall: the first (newest) hit per inbox.
  hits: new Map(),
  byInbox: new Map(),
  total: 0,
  changed: false,
  state: 'idle',
  problem: '',
};

function searchUrl(query, kind, inbox, start) {
  const params = new URLSearchParams();
  params.set('kind', kind);
  params.set('query', query);
  params.set('start', String(start));
  params.set('limit', String(SEARCH_PAGE));
  if (inbox !== null) params.set('inbox', inbox);
  return '/api/v1/search?' + params.toString();
}

function validHit(hit) {
  return Boolean(hit) && typeof hit.ID === 'string' && typeof hit.Username === 'string';
}

// An edit of the box or the field, or a change of the stream's inbox
// chips: the old generation is void at once; a blank box returns to the
// live view at once; anything else is searched after a quiet 250 ms.
function searchEdited() {
  clearTimeout(search.timer);
  search.gen++;
  const query = searchInput.value.trim();
  if (!query) {
    endSearch();
    return;
  }
  if (!search.active) {
    search.active = true;
    hold('search');
    if (mode === 'wall') openFeed(STORE_FEED);
  }
  search.state = 'loading';
  // The previous query's matches are void at once: none stays painted, or
  // clickable, under the new query while its request waits.
  search.hits = new Map();
  search.byInbox = new Map();
  search.total = 0;
  search.changed = false;
  const gen = search.gen;
  search.timer = setTimeout(() => {
    search.ready = gen;
    kickSearch();
  }, SEARCH_DELAY_MS);
  repaintView();
}

function endSearch() {
  clearTimeout(search.timer);
  if (!search.active) return;
  search.active = false;
  search.state = 'idle';
  search.hits = new Map();
  search.byInbox = new Map();
  release('search');
  if (mode === 'wall') closeFeed();
  repaintView();
}

function repaintView() {
  if (mode === 'wall') paintWall();
  else paintStream();
}

// Start the ready generation once nothing is outstanding. A request that
// settles for an older generation calls this again.
function kickSearch() {
  if (search.inflight || search.ready !== search.gen || search.started === search.gen) return;
  search.started = search.gen;
  search.query = searchInput.value.trim();
  search.kind = searchKind.value;
  const chosen = Array.from(chosenInboxes).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
  search.scopes = mode === 'stream' && chosen.length ? chosen : [null];
  search.next = 0;
  search.start = 0;
  search.exhausted = false;
  search.hits = new Map();
  search.byInbox = new Map();
  search.total = 0;
  search.changed = false;
  driveSearch(search.gen);
}

function searchHasMore() {
  return mode === 'wall' ? !search.exhausted : search.next < search.scopes.length;
}

// Read pages for one action: on the stream until its scopes are done, a
// request fails, or eight requests have gone out; on the wall one page of
// the global search. A Continue control then asks for more.
async function driveSearch(gen) {
  if (search.inflight || gen !== search.gen) return;
  search.state = 'loading';
  search.problem = '';
  repaintView();
  let budget = mode === 'wall' ? 1 : SEARCH_BUDGET;
  while (budget > 0 && searchHasMore()) {
    budget--;
    const scope = mode === 'wall' ? null : search.scopes[search.next];
    const start = mode === 'wall' ? search.start : 0;
    search.inflight = true;
    let result = null;
    try {
      result = await readJson(searchUrl(search.query, search.kind, scope, start));
    } catch (e) {
      result = null;
    }
    search.inflight = false;
    if (gen !== search.gen) {
      kickSearch();
      return;
    }
    const body = result ? result.body : null;
    if (!result || result.status !== 200 || !body || !Array.isArray(body.messages) || typeof body.messages_count !== 'number') {
      const refused = Boolean(result) && result.status === 400;
      search.state = refused ? 'refused' : 'failed';
      search.problem = refused && body && typeof body.error === 'string' ? body.error : '';
      repaintView();
      return;
    }
    takeSearchPage(body);
  }
  search.state = searchHasMore() ? 'more' : 'done';
  repaintView();
}

function takeSearchPage(body) {
  const hits = body.messages.filter(validHit);
  if (mode !== 'wall') {
    for (const hit of hits) search.hits.set(hit.ID, hit);
    // The scopes are disjoint inboxes, so their counts add up.
    search.total += body.messages_count;
    search.next++;
    return;
  }
  if (search.start > 0 && body.messages_count !== search.total) search.changed = true;
  search.total = body.messages_count;
  for (const hit of hits) {
    if (!search.hits.has(hit.ID)) {
      search.hits.set(hit.ID, hit);
      if (!search.byInbox.has(hit.Username)) search.byInbox.set(hit.Username, hit);
    }
  }
  search.start += body.messages.length;
  if (!body.messages.length || search.start >= body.messages_count) search.exhausted = true;
}

// The stream's results: every hit joined to its stored receipt summary,
// newest first, at most 50. A hit the live list does not hold (removed
// since, or not yet seen) is counted, not guessed.
function searchRows() {
  const rows = [];
  let missing = 0;
  for (const hit of search.hits.values()) {
    const s = summaryOf(hit.ID);
    if (s) rows.push(s);
    else missing++;
  }
  rows.sort(byReceipt);
  return { rows: rows.slice(0, SEARCH_PAGE), missing: missing };
}

// The wall's tiles while searching: one per inbox with a match, showing
// that match and its own stored answer, with the inbox's actual count and
// latest activity for sorting and idle hiding. An inbox the wall list has
// not shown yet has neither: its count and activity are unknown (null), not
// zero mails or the matching mail's age.
function searchTiles() {
  const items = [];
  for (const [name, hit] of search.byInbox) {
    const base = wallItems.find((item) => item.name === name);
    const summary = summaryOf(hit.ID);
    const newest = summary
      ? summary
      : {
          id: hit.ID,
          inbox: name,
          received_ms: null,
          sender: hit.From && typeof hit.From.Address === 'string' ? { text: hit.From.Address, truncated: false } : null,
          subject: typeof hit.Subject === 'string' ? { text: hit.Subject, truncated: false } : null,
          joined: false,
        };
    items.push({
      name: name,
      count: base ? base.count : null,
      newest: newest,
      latest: base ? base.latest : null,
      order: base ? base.order : wallItems.length + items.length,
    });
  }
  return items;
}

function searchButton(text, onclick) {
  return button('btn', text, () => {
    if (!search.inflight) onclick();
  });
}

// The label over the results: the query, how many mails matched and how
// many are shown, progress and its Continue control, a refusal or a failure
// with Retry, and the new mail counted meanwhile.
function paintSearchNote(found) {
  const node = $('search-note');
  if (!search.active) {
    node.hidden = true;
    node.replaceChildren();
    return;
  }
  const quoted = '“' + searchInput.value.trim() + '”';
  const parts = [];
  if (search.state === 'loading') {
    parts.push(el('span', null, 'Searching for ' + quoted + '…'));
  } else if (search.state === 'refused') {
    parts.push(el('span', 'problem', 'The search for ' + quoted + ' was refused' + (search.problem ? ': ' + search.problem : '.')));
  } else if (search.state === 'failed') {
    parts.push(el('span', 'problem', 'The search for ' + quoted + ' failed. '));
    parts.push(searchButton('Retry', () => driveSearch(search.gen)));
  } else if (mode === 'wall') {
    const tiles = search.byInbox.size;
    let text = plural(search.total, 'mail matches', 'mails match') + ' ' + quoted + ' · ' + plural(tiles, 'inbox', 'inboxes') + ' shown';
    if (search.state === 'more') text += ' · ' + search.start + ' of ' + search.total + ' matches read';
    parts.push(el('span', null, text));
    if (search.state === 'more') parts.push(searchButton('Continue', () => driveSearch(search.gen)));
    if (search.changed) {
      parts.push(el('span', 'problem', ' The matches changed while they were read. '));
      parts.push(searchButton('Refresh', searchEdited));
    }
  } else if (search.state === 'more') {
    parts.push(el('span', null, 'Searched ' + search.next + ' of ' + plural(search.scopes.length, 'inbox', 'inboxes') + ' for ' + quoted + ' · ' + search.hits.size + ' found so far '));
    parts.push(searchButton('Continue', () => driveSearch(search.gen)));
  } else {
    let text = plural(search.total, 'mail matches', 'mails match') + ' ' + quoted;
    if (found && found.rows.length < search.total) text += ' · showing ' + found.rows.length + ' of ' + search.total;
    parts.push(el('span', null, text));
  }
  if (found && found.missing && search.state !== 'loading') {
    parts.push(el('span', 'problem', baseline ? ' ' + plural(found.missing, 'match is', 'matches are') + ' no longer stored. ' : ' Waiting for the live list… '));
    if (baseline) parts.push(searchButton('Refresh', searchEdited));
  }
  if (mode === 'stream' && predicates.size) parts.push(el('span', 'muted', ' The code, link and attachment filters are set aside while searching.'));
  if (pending.size && !manualPause) {
    parts.push(el('span', 'muted', ' ' + (pausedInterrupted ? 'At least ' : '') + plural(pending.size, 'new mail', 'new mails') + ' arrived meanwhile; clear the search to see ' + (pending.size === 1 ? 'it' : 'them') + '.'));
  }
  // The wall has no feed note of its own: its search carries the warning.
  const gap = mode === 'wall' ? feedNoteText() : '';
  if (gap) parts.push(el('span', 'warn', ' ' + gap));
  node.replaceChildren(...parts);
  node.hidden = false;
}

function bindSearch() {
  searchInput.addEventListener('input', searchEdited);
  searchKind.addEventListener('change', searchEdited);
}

// ---------- boot ----------

async function tick() {
  if (document.hidden || ticking) return;
  ticking = true;
  tickCount++;
  try {
    await Promise.all([readHealth(), readChaos(), railWanted() ? readInboxes() : null, mode === 'wall' ? readWall() : null]);
    if (mode === 'inbox' && inbox && streamFailed) load();
    if (mode !== 'inbox') {
      if (selectedId !== null && mailFailed.has(selectedId)) readMail(selectedId);
      if (history.failed) refreshHistory();
    }
    // The wall's ages move with the clock even when no mail arrives.
    if (mode === 'wall') paintWall();
    requeueFailures();
  } finally {
    ticking = false;
  }
}

// The store-wide receipt feed (decision 0148), named once.
const STORE_FEED = '/api/v1/feed';

// The one live connection a page opens at boot: the store-wide feed on the
// stream, the inbox's own feed on an inbox page; the wall reads the paged
// list on the tick instead, and opens the store-wide feed only while a mail
// search runs.
function feedPath() {
  if (mode === 'stream') return STORE_FEED;
  if (mode === 'inbox' && inbox && addressable(inbox)) return api('feed');
  return null;
}

function frameData(event) {
  try {
    return JSON.parse(event.data);
  } catch (e) {
    return null;
  }
}

paintReader();
if (mode === 'inbox' && inbox) load();
if (mode === 'stream') {
  bindStreamControls();
  paintStream();
}
if (mode === 'wall') {
  bindWallControls();
  setLive('polled');
  paintWall();
}
// The page's one live connection: opened at boot on the stream and an inbox
// page, and on the wall only while a mail search needs the stored answers
// of older matches. Callbacks of a closed connection are ignored.
let feed = null;

function openFeed(path) {
  const source = new EventSource(path);
  feed = source;
  const mine = (handler) => (event) => {
    if (feed === source) handler(event);
  };
  source.onopen = mine(() => setLive('live'));
  source.onerror = mine(() => {
    setLive(source.readyState === EventSource.CLOSED ? 'off' : 'retry');
    if (mode === 'stream' && !baseline) {
      streamFailed = true;
      schedulePaint();
    }
  });
  source.addEventListener(
    'threads',
    mine((event) => {
      paintSeq++;
      const threads = JSON.parse(event.data);
      paint(threadKey ? threads.filter((thread) => thread.key === threadKey) : threads);
    })
  );
  source.addEventListener('begin', mine((event) => onBegin(frameData(event))));
  source.addEventListener('rows', mine((event) => onRows(frameData(event))));
  source.addEventListener('end', mine(() => onEnd()));
  source.addEventListener('arrival', mine((event) => onArrival(frameData(event))));
}

// The wall's search feed ends with its search: the receipts it gathered
// go with it, and the wall polls as before.
function closeFeed() {
  if (feed === null) return;
  feed.close();
  feed = null;
  members = new Map();
  staged = null;
  begins = 0;
  baseline = false;
  interrupted = false;
  frozen = null;
  pending.clear();
  setLive('polled');
}

if (searchInput) bindSearch();
const path = feedPath();
if (path !== null) {
  // Live: the feed pushes on every accepted mail, so the page never polls
  // the stream and never needs a manual refresh.
  openFeed(path);
} else if (mode === 'inbox') {
  setLive('idle');
}
tick();
setInterval(tick, TICK_MS);
