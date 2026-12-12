// Shared harness for the console script's behaviour tests (tests/ui.rs runs
// each scenario file under Node). It starts the candidate's own swarmail
// binary, sends mail over real SMTP, fetches a served page, builds a small
// stand-in DOM from that page's own markup, and runs the page's own script
// against it. Requests go to the real server over HTTP; the one live feed is
// read as real server-sent events. Nothing is mocked but the browser's DOM,
// and that stand-in records any markup-sink write so a scenario can refuse
// one. Node's standard library only: no package, no install.
'use strict';
const vm = require('vm');
const net = require('net');
const http = require('http');
const { spawn } = require('child_process');

const failures = [];
const errors = [];
process.on('uncaughtException', (e) => { errors.push(e); console.log('UNCAUGHT', e); });
process.on('unhandledRejection', (e) => { errors.push(e); console.log('UNHANDLED', e); });

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
function check(cond, what) {
  if (cond) console.log('ok   ' + what);
  else { console.log('FAIL ' + what); failures.push(what); }
}
// Polls a condition until a deadline: a deadline, not a sleep, is what the
// scenario waits on; the poll interval only bounds how late it notices. The
// condition may be async, so a scenario can wait on the server's own answer.
async function until(f, what, ms = 10000) {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    try { if (await f()) return true; } catch (e) { /* not ready yet */ }
    await sleep(25);
  }
  check(false, 'timed out waiting: ' + what);
  return false;
}

// ---- the DOM stand-in ----
let sinkWrites = 0;
class ClassList {
  constructor(node) { this.node = node; }
  get set() { return new Set(this.node.className.split(/\s+/).filter(Boolean)); }
  write(s) { this.node.className = Array.from(s).join(' '); }
  add(c) { const s = this.set; s.add(c); this.write(s); }
  remove(c) { const s = this.set; s.delete(c); this.write(s); }
  toggle(c, on) { const s = this.set; const want = on === undefined ? !s.has(c) : Boolean(on); if (want) s.add(c); else s.delete(c); this.write(s); return want; }
  contains(c) { return this.set.has(c); }
}
class Node {
  constructor(tag) {
    this.tagName = tag; this.childNodes = []; this.className = ''; this.attributes = {}; this.dataset = {};
    this.listeners = {}; this.hidden = false; this.disabled = false; this.parent = null; this._text = null;
    this.value = ''; this.id = undefined; this.classList = new ClassList(this);
  }
  get firstChild() { return this.childNodes[0] || null; }
  get lastChild() { return this.childNodes[this.childNodes.length - 1] || null; }
  appendChild(n) { if (n.parent) n.parent.childNodes = n.parent.childNodes.filter((c) => c !== n); n.parent = this; this.childNodes.push(n); return n; }
  replaceChildren(...ns) { for (const c of this.childNodes) c.parent = null; this.childNodes = []; for (const n of ns) this.appendChild(n); }
  remove() { if (this.parent) { this.parent.childNodes = this.parent.childNodes.filter((c) => c !== this); this.parent = null; } }
  set textContent(t) { this.replaceChildren(); if (t !== '' && t !== null && t !== undefined) { const n = new Node('#text'); n._text = String(t); this.appendChild(n); } }
  get textContent() { return this._text !== null ? this._text : this.childNodes.map((c) => c.textContent).join(''); }
  set innerHTML(v) { sinkWrites++; }
  // A link or frame address the script sets must be one of this server's
  // own paths: a mail-built href (or any absolute URL) counts as a sink.
  get href() { return this._href; }
  set href(v) { this._href = String(v); if (!/^\/(?!\/)/.test(this._href)) sinkWrites++; }
  get src() { return this._src; }
  set src(v) { this._src = String(v); if (!/^\/(?!\/)/.test(this._src)) sinkWrites++; }
  get style() { sinkWrites++; return {}; }
  set outerHTML(v) { sinkWrites++; }
  insertAdjacentHTML() { sinkWrites++; }
  setAttribute(k, v) { this.attributes[k] = String(v); if (k === 'id') this.id = String(v); if (k === 'style' || k === 'href' || k === 'src') sinkWrites++; }
  getAttribute(k) { return this.attributes[k]; }
  addEventListener(t, f) { (this.listeners[t] = this.listeners[t] || []).push(f); }
  click() { if (!this.disabled) for (const f of this.listeners.click || []) f({ target: this, preventDefault() {} }); }
  fire(t) { for (const f of this.listeners[t] || []) f({ target: this, preventDefault() {} }); }
  *walk() { yield this; for (const c of this.childNodes) yield* c.walk(); }
  find(pred) { for (const n of this.walk()) if (pred(n)) return n; return null; }
  findAll(pred) { return Array.from(this.walk()).filter(pred); }
}
const sinks = () => sinkWrites;

const VOID = new Set(['area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'source', 'track', 'wbr']);
const RAW = new Set(['script', 'style', 'textarea', 'title']);
const decode = (s) => s.replace(/&(#x[0-9a-f]+|#\d+|amp|lt|gt|quot|apos|nbsp);/gi, (m, e) => {
  const k = e.toLowerCase();
  if (k[0] === '#') return String.fromCodePoint(k[1] === 'x' ? parseInt(k.slice(2), 16) : parseInt(k.slice(1), 10));
  return { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ' }[k];
});
const camel = (s) => s.replace(/-([a-z])/g, (m, c) => c.toUpperCase());
// Builds the stand-in tree from the served page's markup. The server writes
// that markup itself, double-quoted and well nested, so a tag tokenizer is
// enough; it throws on anything it cannot nest rather than guessing.
function parsePage(html) {
  const root = new Node('#document');
  const stack = [root];
  const re = /<!--[\s\S]*?-->|<!doctype[^>]*>|<(\/?)([a-zA-Z][a-zA-Z0-9]*)((?:[^>"]|"[^"]*")*)>/gi;
  let at = 0; let m;
  const text = (s) => { if (s) { const n = new Node('#text'); n._text = decode(s); stack[stack.length - 1].appendChild(n); } };
  while ((m = re.exec(html))) {
    text(html.slice(at, m.index)); at = re.lastIndex;
    if (!m[2]) continue;
    const tag = m[2].toLowerCase();
    if (m[1]) {
      const top = stack.pop();
      if (!top || top.tagName !== tag) throw new Error('unbalanced </' + tag + '> at ' + m.index);
      continue;
    }
    const node = new Node(tag);
    const attrRe = /([a-zA-Z_:][-a-zA-Z0-9_:.]*)(?:="([^"]*)")?/g; let a;
    while ((a = attrRe.exec(m[3]))) {
      const name = a[1].toLowerCase(); const value = a[2] === undefined ? '' : decode(a[2]);
      node.attributes[name] = value;
      if (name === 'id') node.id = value;
      else if (name === 'class') node.className = value;
      else if (name === 'hidden') node.hidden = true;
      else if (name === 'disabled') node.disabled = true;
      else if (name === 'value') node.value = value;
      else if (name.startsWith('data-')) node.dataset[camel(name.slice(5))] = value;
    }
    stack[stack.length - 1].appendChild(node);
    if (RAW.has(tag)) {
      const close = html.toLowerCase().indexOf('</' + tag + '>', at);
      if (close < 0) throw new Error('unclosed <' + tag + '>');
      if (tag !== 'script' && tag !== 'style') text(html.slice(at, close));
      at = close + tag.length + 3; re.lastIndex = at;
    } else if (!VOID.has(tag) && !/\/\s*$/.test(m[3])) stack.push(node);
  }
  text(html.slice(at));
  if (stack.length !== 1) throw new Error('unclosed <' + stack[stack.length - 1].tagName + '>');
  // A select reads as its first option's value, as a browser's does.
  for (const sel of root.findAll((n) => n.tagName === 'select')) {
    const opt = sel.find((n) => n.tagName === 'option');
    if (opt) sel.value = opt.attributes.value;
  }
  return root;
}
function makeDocument(root) {
  return {
    hidden: false,
    getElementById: (id) => root.find((n) => n.id === id),
    createElement: (tag) => new Node(tag),
    createTextNode: (t) => { const n = new Node('#text'); n._text = String(t); return n; },
    querySelectorAll: (sel) => {
      const m = /^\[data-([a-z-]+)\]$/.exec(sel);
      if (!m) throw new Error('the stand-in knows only [data-*] selectors, not ' + sel);
      return root.findAll((n) => n.dataset[camel(m[1])] !== undefined);
    },
  };
}

// ---- a server-sent events client over Node's http, as a browser's ----
// It reconnects after a dropped stream (reporting the error first) and
// stops for good on close(), as the EventSource interface specifies.
function eventSourceClass(origin, log) {
  return class TestEventSource {
    static get CONNECTING() { return 0; }
    static get OPEN() { return 1; }
    static get CLOSED() { return 2; }
    constructor(path) {
      log.push('SSE ' + path);
      this.path = path; this.readyState = 0; this.listeners = {}; this.onopen = null; this.onerror = null; this.onmessage = null;
      this.connect();
    }
    connect() {
      const req = http.get(origin + this.path, { headers: { Accept: 'text/event-stream' } }, (res) => {
        if (this.readyState === 2) { res.destroy(); return; }
        if (res.statusCode !== 200) { res.resume(); this.readyState = 2; this.emitError(); return; }
        this.readyState = 1;
        if (this.onopen) this.onopen({});
        res.setEncoding('utf8');
        let buf = '';
        res.on('data', (chunk) => {
          buf += chunk.replace(/\r\n?/g, '\n');
          let i;
          while ((i = buf.indexOf('\n\n')) >= 0) { this.dispatch(buf.slice(0, i)); buf = buf.slice(i + 2); }
        });
        res.on('end', () => this.dropped());
        res.on('error', () => this.dropped());
      });
      req.on('error', () => this.dropped());
      this.req = req;
    }
    dispatch(block) {
      let type = 'message'; const data = [];
      for (const line of block.split('\n')) {
        if (line.startsWith(':')) continue;
        const c = line.indexOf(':');
        const field = c < 0 ? line : line.slice(0, c);
        const value = c < 0 ? '' : line.slice(c + 1).replace(/^ /, '');
        if (field === 'event') type = value;
        else if (field === 'data') data.push(value);
      }
      if (!data.length || this.readyState === 2) return;
      const event = { type, data: data.join('\n') };
      if (type === 'message' && this.onmessage) this.onmessage(event);
      for (const f of this.listeners[type] || []) f(event);
    }
    dropped() {
      if (this.readyState === 2 || this.retrying) return;
      this.readyState = 0; this.retrying = true; this.emitError();
      setTimeout(() => { this.retrying = false; if (this.readyState !== 2) this.connect(); }, 500);
    }
    emitError() { if (this.onerror) this.onerror({}); }
    addEventListener(t, f) { (this.listeners[t] = this.listeners[t] || []).push(f); }
    close() { log.push('SSE-CLOSE'); this.readyState = 2; if (this.req) this.req.destroy(); }
  };
}

// ---- real SMTP, one message per session, AUTH naming the inbox ----
function smtp(port, inbox, raw) {
  return new Promise((resolve, reject) => {
    const s = net.connect(port, '127.0.0.1'); let buf = ''; let step = 0; let id = null;
    const auth = Buffer.from('\0' + inbox + '\0x').toString('base64');
    const lines = ['EHLO ui-js', 'AUTH PLAIN ' + auth, 'MAIL FROM:<s@x.io>', 'RCPT TO:<r@x.io>', 'DATA', raw + '\r\n.', 'QUIT'];
    s.on('data', (d) => {
      buf += d; let i;
      while ((i = buf.indexOf('\r\n')) >= 0) {
        const line = buf.slice(0, i); buf = buf.slice(i + 2);
        if (/^\d{3}-/.test(line)) continue;
        if (/^[45]/.test(line)) { reject(new Error('SMTP refused at step ' + step + ': ' + line)); s.destroy(); return; }
        if (step === 6 && line.startsWith('250')) id = line.split(' ').pop();
        if (step < lines.length) s.write(lines[step++] + '\r\n');
      }
    });
    s.on('close', () => (id ? resolve(id) : reject(new Error('SMTP session ended without a 250 for the data'))));
    s.on('error', reject);
  });
}

// ---- the candidate server ----
async function startServer(extra = []) {
  const bin = process.argv[2];
  if (!bin) throw new Error('usage: node <scenario>.js <path to the swarmail binary>');
  const srv = spawn(bin, ['serve', '--smtp-listen', '127.0.0.1:0', '--http-listen', '127.0.0.1:0', '--pop3-listen', '127.0.0.1:0', ...extra], { stdio: ['ignore', 'pipe', 'pipe'] });
  let out = '';
  srv.stdout.on('data', (d) => (out += d)); srv.stderr.on('data', (d) => (out += d));
  process.on('exit', () => srv.kill('SIGKILL'));
  if (!(await until(() => / http=127\.0\.0\.1:\d+/.test(out), 'server start'))) throw new Error('server did not start:\n' + out);
  const smtpPort = +/ smtp=127\.0\.0\.1:(\d+)/.exec(out)[1];
  const httpPort = +/ http=127\.0\.0\.1:(\d+)/.exec(out)[1];
  const origin = 'http://127.0.0.1:' + httpPort;
  return { srv, origin, send: (inbox, raw) => smtp(smtpPort, inbox, raw) };
}

// A gate holds the requests it matches while it is on; release sends them,
// so a scenario can order a response after a later user action.
function gate(match) { return { on: false, match, held: [] }; }
function release(g) { g.on = false; for (const f of g.held.splice(0)) f(); }

// Fetches a served page, builds its DOM and runs its own inline script.
async function openPage(origin, path, gates = []) {
  const res = await fetch(origin + path);
  if (res.status !== 200) throw new Error(path + ' answered ' + res.status);
  const html = await res.text();
  const root = parsePage(html);
  const scripts = root.findAll((n) => n.tagName === 'script');
  if (scripts.length !== 1) throw new Error(path + ' served ' + scripts.length + ' scripts, not one');
  const script = html.slice(html.indexOf('<script>') + 8, html.lastIndexOf('</script>'));
  const log = [];
  const wrapFetch = (p, opts) => {
    if (typeof p !== 'string' || !p.startsWith('/')) throw new Error('the script fetched a non-relative URL: ' + p);
    log.push(((opts && opts.method) || 'GET') + ' ' + p);
    const go = () => fetch(origin + p, opts);
    for (const g of gates) if (g.on && g.match(p)) return new Promise((res2, rej) => g.held.push(() => go().then(res2, rej)));
    return go();
  };
  const ctx = vm.createContext({
    document: makeDocument(root), location: { host: origin.slice(7), origin },
    sessionStorage: { getItem: () => null, setItem: () => {} },
    navigator: { clipboard: { writeText: () => Promise.resolve() } },
    fetch: wrapFetch, URLSearchParams, EventSource: eventSourceClass(origin, log),
    requestAnimationFrame: (f) => setTimeout(f, 0), setTimeout, clearTimeout, setInterval, clearInterval, console,
  });
  vm.runInContext(script, ctx, { filename: path + ' (served script)' });
  return { root, ctx, log, html, q: (expr) => vm.runInContext(expr, ctx), byId: (id) => root.find((n) => n.id === id) };
}

const rowsOf = (page) => page.byId('view').childNodes.filter((n) => n.className.startsWith('srow'));
const rowWith = (page, text) => rowsOf(page).find((r) => r.textContent.includes(text));
const tilesOf = (page) => page.byId('view').childNodes.filter((n) => n.className === 'tile');
const tileNamed = (page, name) => tilesOf(page).find((t) => t.find((n) => n.className === 'ibox-name' && n.textContent === name));
function type(page, text) { const box = page.byId('search-q'); box.value = text; box.fire('input'); }
const searches = (log) => log.filter((l) => l.startsWith('GET /api/v1/search'));

// Runs a scenario under a hard deadline and exits non-zero on any failed
// check, uncaught error or markup-sink write.
function run(name, body, { args = [], deadlineMs = 120000 } = {}) {
  const timer = setTimeout(() => { console.log('FAIL ' + name + ' exceeded its ' + deadlineMs + ' ms deadline'); process.exit(2); }, deadlineMs);
  (async () => {
    const server = await startServer(args);
    try { await body(server); } finally { server.srv.kill('SIGKILL'); }
  })().catch((e) => { errors.push(e); console.log('ERROR', e && e.stack ? e.stack : e); }).finally(() => {
    clearTimeout(timer);
    check(sinkWrites === 0, 'no markup, style, href or src sink was written');
    check(errors.length === 0, 'no uncaught error');
    console.log(failures.length ? name + ': ' + failures.length + ' failed' : name + ': all passed');
    process.exit(failures.length ? 1 : 0);
  });
}

module.exports = { run, check, until, sleep, gate, release, openPage, rowsOf, rowWith, tilesOf, tileNamed, type, searches, sinks };
