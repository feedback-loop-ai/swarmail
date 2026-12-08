# A forge-driver/v1 stand-in for brokkr v0.17.0's `brokkr driver <family>`
# (test equipment; the header sets FAMILY, MODE_FILE and RECORD). It speaks
# the guide's envelopes, plays the seat's agent by writing the result file,
# and records what the wrapper gave it, with secret values reduced to their
# presence.
import os, sys, json, stat, pathlib, itertools
args = sys.argv[1:]
if args == ['--version']:
    print('brokkr 0.17.0')
    sys.exit(0)
# A header with FAMILY=None serves every family (one driver path for a whole
# baseline), taking it from the subcommand.
if FAMILY is None and len(args) > 1 and args[1] in ('claude', 'codex', 'dsh'):
    FAMILY = args[1]
# `brokkr driver <family> -- <flags>`: anything else is brokkr's usage error.
if args[:3] != ['driver', FAMILY, '--']:
    sys.stderr.write('error: unrecognized subcommand\n')
    sys.exit(2)
mode = json.loads(pathlib.Path(MODE_FILE).read_text())
env = dict(os.environ)
if sys.platform == 'darwin':
    env.pop('__CF_USER_TEXT_ENCODING', None)
for k in ('DASHSCOPE_API_KEY', 'SPARK_API_KEY'):
    if k in env:
        env[k] = '<present>'
home = pathlib.Path(env['HOME'])
fd3 = os.readlink('/proc/self/fd/3') if os.path.exists('/proc/self/fd/3') else None
fd4 = os.readlink('/proc/self/fd/4') if os.path.exists('/proc/self/fd/4') else None
rec = {'fd3': fd3, 'fd4': fd4, 'argv': args, 'env': env, 'cwd': os.getcwd(),
       'home': sorted([str(p.relative_to(home)), oct(stat.S_IMODE(p.lstat().st_mode))] for p in home.rglob('*'))}
# The work directory as the driver finds it (#404): whether a repository is
# there, and if so what the fixed system Git, with no config of its own, says
# about it. The prompt the trial put there is read back literally.
rec['git_entry'] = os.path.lexists('.git')
def git_probe():
    import subprocess
    git = next(p for p in ('/usr/bin/git', '/bin/git') if os.access(p, os.X_OK))
    genv = {'PATH': '/usr/bin:/bin', 'LANG': 'C', 'LC_ALL': 'C', 'HOME': env['HOME'],
            'GIT_CONFIG_NOSYSTEM': '1', 'GIT_CONFIG_GLOBAL': '/dev/null'}
    def run(*a):
        r = subprocess.run([git, '-C', os.getcwd()] + list(a), env=genv,
                           stdin=subprocess.DEVNULL, capture_output=True)
        return [r.returncode, r.stdout.decode()]
    prompt = pathlib.Path('prompt with spaces.md')
    return {'cwd': os.path.realpath(os.getcwd()),
            'toplevel': run('rev-parse', '--show-toplevel'),
            'git_dir': run('rev-parse', '--absolute-git-dir'),
            'bare': run('rev-parse', '--is-bare-repository'),
            'inside': run('rev-parse', '--is-inside-work-tree'),
            'head': run('rev-parse', '--verify', '-q', 'HEAD'),
            'refs': run('for-each-ref'),
            'index': run('ls-files', '--cached'),
            'prompt': prompt.read_bytes().decode() if prompt.exists() else None}
if rec['git_entry']:
    rec['git'] = git_probe()
def save():
    pathlib.Path(RECORD).write_text(json.dumps(rec))
ids = itertools.count()
def send(m):
    m.update({'proto': 'forge-driver/v1', 'msg_id': 'drv-%d' % next(ids)})
    sys.stdout.write(json.dumps(m) + '\n')
    sys.stdout.flush()
def recv():
    line = sys.stdin.readline()
    return json.loads(line) if line else None
if mode['mode'] == 'silent':
    save()
    sys.exit(0)
rec['hello'] = recv()
send({'type': 'capabilities', 'driver': {'claude': 'claude-code', 'codex': 'codex', 'dsh': 'deepseek-harness'}[FAMILY], 'version': '0.17.0', 'supports': ['resume'], 'probe': True})
start = recv()
rec['start'] = start
inp = start['input']
rec['charter'] = pathlib.Path(inp['role_path']).read_text()
pair = {'effect_id': start['effect_id'], 'attempt_id': start['attempt_id']}
if mode['mode'] == 'refuse':
    send(dict(pair, type='result', status='failed', result=None, error='provider refused before work'))
else:
    send(dict(pair, type='accepted', session_ref=None))
    if mode['mode'] == 'garbage':
        # A protocol error past acceptance: the driver then waits for its
        # stdin to close, as the release does.
        sys.stdout.write('{not json\n')
        sys.stdout.flush()
        while recv() is not None:
            pass
        rec['stdin_closed'] = True
        save()
        sys.exit(0)
    # Driver 0.17.0's transcript descriptor (the file proofs of 2026-12-04/05),
    # when the mode asks for it: the family's locator kind, a locator of the
    # observed shape and the family's home beneath the HOME this driver was
    # given, on the transcript checkpoint and repeated on the finish.
    desc = None
    if mode.get('descriptor'):
        import uuid
        desc = {'kind': {'claude': 'claude-session', 'codex': 'codex-thread', 'dsh': 'dsh-session'}[FAMILY],
                'locator': 'sessions/brokkr/seat-a1B2' if FAMILY == 'dsh' else str(uuid.uuid4()),
                'home': os.path.join(env['HOME'], *{'claude': ['.claude', 'projects'], 'codex': ['.codex'], 'dsh': ['.dsh']}[FAMILY])}
    # The session file the descriptor names, when the mode supplies its
    # shape-only bytes: written where the release's CLI writes it (the
    # 2026-12-06 placement receipt), under this driver's HOME at the family's
    # layout; dsh's session directory also holds its `session.lock`.
    session = mode.get('session_by_family', {}).get(FAMILY)
    if desc and session is not None:
        slug = os.getcwd().replace('/', '-')
        if FAMILY == 'claude':
            leaf = pathlib.Path(desc['home'], slug, desc['locator'] + '.jsonl')
        elif FAMILY == 'codex':
            leaf = pathlib.Path(desc['home'], 'sessions', '2026', '12', '06',
                                'rollout-2026-12-06T22-24-02-' + desc['locator'] + '.jsonl')
        else:
            leaf = pathlib.Path(desc['home'], desc['locator'], slug, 'session-0123abcd', 'session.v4.jsonl')
        leaf.parent.mkdir(parents=True, exist_ok=True)
        leaf.write_text(session)
        if FAMILY == 'dsh':
            (leaf.parent / 'session.lock').write_text('lock-bytes-never-read\n')
    first = {'step': 'transcript', 'model': 'not reported', 'effort': 'not reported'}
    if desc:
        first['transcript'] = desc
    send(dict(pair, type='checkpoint', data=first))
    send(dict(pair, type='checkpoint', data={'step': 'harness-started', 'harness': FAMILY, 'launch': 'cold'}))
    # Checkpoints carrying the family's native session records (the
    # candidate transcript shape of accepted 0143): `{MINE}` is the
    # assigned inbox the start's goal names.
    events = mode.get('events_by_family', {}).get(FAMILY, [])
    if events:
        import re
        mine = re.search(r'eval-[0-9a-f]{8}-(?:ada|grace|barbara)', inp['feature']).group(0)
        for data in json.loads(json.dumps(events).replace('{MINE}', mine)):
            send(dict(pair, type='checkpoint', data=data))
    # A per-turn row with a larger bill than the session: it must not count.
    send(dict(pair, type='checkpoint', data={'step': mode.get('turn_step', 'seat-turn'), 'input_tokens': 999999, 'output_tokens': 999999}))
    for final in mode.get('finals_by_family', {}).get(FAMILY, mode.get('finals', [])):
        if mode.get('per_agent'):
            # A multi-agent trial: each session's bill names its agent (the
            # runner's `agent-N` work directory), so the sum is checkable.
            import re
            n = int(re.search(r'agent-(\d+)', os.getcwd()).group(1))
            final = dict(final, input_tokens=final['input_tokens'] + 1000 * n)
        if desc:
            final = dict(final, transcript=desc)
        send(dict(pair, type='checkpoint', data=final))
    # The seat's agent writes its result where the contract says.
    pathlib.Path(inp['result_path']).write_text(json.dumps({'result': mode.get('result', 'done'), 'inputs': {'input_tokens': 7}, 'notes': 'n'}))
    rec['result_written'] = True
    if mode['mode'] == 'accepted_only':
        save()
        sys.exit(0)
    status = 'failed' if mode['mode'] == 'failed' else 'succeeded'
    payload = json.loads(pathlib.Path(inp['result_path']).read_text())
    payload.update({'input_tokens': 123456789, 'output_tokens': 1})
    send(dict(pair, type='result', status=status, result=payload))
rec['shutdown'] = recv()
rec['eof_after_shutdown'] = recv() is None
save()
if mode['mode'] == 'deaf':
    # Ignores shutdown and keeps its stdout open: only a kill ends it.
    import time
    time.sleep(600)
