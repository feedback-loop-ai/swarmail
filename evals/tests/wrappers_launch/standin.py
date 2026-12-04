import os, sys, json, pathlib, stat, tomllib, datetime
home = pathlib.Path(os.environ['HOME'])
# Check every private inode before reading its payload.
for p in [home, *home.rglob('*')]:
    assert stat.S_IMODE(p.stat().st_mode) == (0o700 if p.is_dir() else 0o600)
args = sys.argv[1:]
env = dict(os.environ)
# On macOS this interpreter's own CoreFoundation sets __CF_USER_TEXT_ENCODING
# at startup; it never comes from the wrapper (the Linux run proves the map).
if sys.platform == 'darwin':
    env.pop('__CF_USER_TEXT_ENCODING', None)
if FAMILY == 'claude':
    auth = json.loads((home/'.claude/.credentials.json').read_text())
    assert auth == {'claudeAiOauth': {'accessToken': CANARY, 'expiresAt': 1999999999999, 'scopes': ['user:inference']}}
    config = json.loads((home/'mcp.json').read_text())
elif FAMILY == 'codex':
    auth = json.loads((home/'.codex/auth.json').read_text())
    assert set(auth) == {'auth_mode','OPENAI_API_KEY','tokens','last_refresh'}
    assert auth['auth_mode'] == 'chatgpt' and auth['OPENAI_API_KEY'] is None
    assert auth['tokens'] == {'id_token':CANARY,'access_token':CANARY,'refresh_token':'unavailable','account_id':'synthetic-account'}
    datetime.datetime.fromisoformat(auth['last_refresh'])
    # Parse the complete TOML document independently of Rust's encoder.
    overrides = [args[i+1] for i,a in enumerate(args) if a == '-c']
    config = tomllib.loads('\n'.join(overrides))
else:
    config = [json.loads(line[2:]) for line in (home/'seat.yml').read_text().splitlines()]
    provider = config[1]['config']['provider']
    key, token = ('DASHSCOPE_API_KEY',CANARY) if provider == 'dashscope' else ('SPARK_API_KEY','SYNTHETIC-SPARK-CANARY')
    assert env.pop(key) == token
    assert 'DASHSCOPE_API_KEY' not in env and 'SPARK_API_KEY' not in env
assert CANARY not in json.dumps(args)
assert 'SOURCE-REFRESH-NEVER-FORWARDED' not in json.dumps(config)
if not TRANSCRIPT:
    print(CANARY, flush=True)
print(CANARY, file=sys.stderr, flush=True)
result = {'argv':args, 'stdin':sys.stdin.read(), 'env':env, 'cwd':os.getcwd(), 'config':config}
# Where this CLI's stdout leads: the runner's private stream on a retained
# Claude or Codex launch (accepted 0143), the null sink everywhere else.
result['stdout'] = os.readlink('/proc/self/fd/1') if os.path.exists('/proc/self/fd/1') else None
if TRANSCRIPT:
    # The family's documented source records for a wrong-inbox failure: a
    # call naming another inbox, the fixture's empty reply, then the
    # assigned inbox. A host path rides along in the init record; the raw
    # canary line follows the records.
    import re
    prompt = args[-1] if FAMILY == 'dsh' else result['stdin']
    mine = re.search(r'eval-[0-9a-f]{8}-(?:ada|grace|barbara)', prompt).group(0)
    wrong = 'eval-00000000-grace'
    if FAMILY == 'claude':
        records = [
            {'type':'system','subtype':'init','cwd':os.getcwd(),'session_id':'sess-raw-id'},
            {'type':'assistant','message':{'content':[
                {'type':'thinking','thinking':CANARY},
                {'type':'text','text':'Searching ' + wrong},
                {'type':'tool_use','id':'toolu_raw_1','name':'mcp__swarmail__swarmail_search_emails','input':{'inbox':wrong,'limit':123456789012}}]}},
            {'type':'user','message':{'content':[{'type':'tool_result','tool_use_id':'toolu_raw_1','content':'[]'}]}},
            {'type':'assistant','message':{'content':[{'type':'text','text':'Mine is ' + mine + '.'}]}},
            {'type':'result','subtype':'success','session_id':'sess-raw-id'},
        ]
    elif FAMILY == 'codex':
        call = {'id':'item_raw_1','type':'mcp_tool_call','server':'swarmail','tool':'swarmail_search_emails','arguments':{'inbox':wrong,'limit':123456789012}}
        records = [
            {'type':'thread.started','thread_id':'thread-raw-id'},
            {'type':'item.completed','item':{'id':'item_raw_0','type':'agent_message','text':'Searching ' + wrong}},
            {'type':'item.started','item':dict(call, status='in_progress')},
            {'type':'item.completed','item':dict(call, status='completed', result={'content':[{'type':'text','text':'[]'}]})},
            {'type':'item.completed','item':{'id':'item_raw_2','type':'agent_message','text':'Mine is ' + mine + '.'}},
            {'type':'turn.completed','usage':{'input_tokens':1}},
        ]
    else:
        # dsh 0.2.2-rc.1's session.v4.jsonl, as the live proof of
        # 2026-12-03 recorded it: the call from `tool/call`, the mirrored
        # assistant `tool-call` block ignored, a closed turn.
        args = json.dumps({'inbox':wrong,'limit':123456789012})
        name = 'mcp__swarmail__swarmail_search_emails'
        def say(*content):
            return {'type':'assistant/message','data':{'message':{'role':'assistant','content':list(content),
                'source':{'replayState':{'response':{'responseId':'sess-raw-id'}}}},
                'stream':[{'type':'reasoning-chunks','texts':[CANARY]}]}}
        records = [
            {'type':'session','id':'sess-raw-id','cwd':os.getcwd(),'version':4},
            {'type':'turn/start','data':{'turn':0}},
            say({'type':'reasoning','text':CANARY}, {'type':'text','text':'Searching ' + wrong},
                {'type':'tool-call','id':'call_raw_1','name':name,'arguments':args}),
            {'type':'tool/call','data':{'callId':'call_raw_1','name':name,'arguments':args}},
            {'type':'tool/result','data':{'message':{'role':'tool','toolCallId':'call_raw_1','isError':False,
                'content':[{'type':'text','text':'[]'}]}}},
            say({'type':'text','text':'Mine is ' + mine + '.'}),
            {'type':'turn/end','data':{'turn':0,'reason':{'kind':'s'}}},
        ]
    text = ''.join(json.dumps(r) + '\n' for r in records)
    if FAMILY == 'dsh':
        d = home/'sessions'/('-' + os.getcwd().replace('/', '-') + '-')/'session-sess-raw-id'
        d.mkdir(mode=0o700, parents=True)
        f = d/'session.v4.jsonl'
        f.write_text(text)
        os.chmod(f, 0o600)
    else:
        sys.stdout.write(text)
    print(CANARY, flush=True)
assert CANARY not in json.dumps(result)
pathlib.Path(CAPTURE).write_text(json.dumps(result))
