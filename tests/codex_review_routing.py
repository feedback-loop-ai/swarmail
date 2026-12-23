#!/usr/bin/env python3
"""Offline proofs through the recorded CLI, never a live provider.

Run: python3 tests/codex_review_routing.py --engine .brokkr/state/bin/brokkr --out <new-directory>
Controlled forge-driver/v1 participants exercise the production dispatcher,
aggregator, candidate fence and evaluator. Real recipe resolution is separate
from controlled dispatch: no claim about installed provider compatibility.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
SAFE = dict(fixes_applied=False, spec_defect=False,
            has_security_residual=False, max_residual_severity="none")
DRIVER = r'''
import json,sys,pathlib,uuid,subprocess
model=sys.argv[-1]
config=json.loads(pathlib.Path('outcomes.json').read_text())
def send(**kw):
 print(json.dumps(dict(proto='forge-driver/v1',msg_id=str(uuid.uuid4()),**kw)),flush=True)
for line in sys.stdin:
 m=json.loads(line)
 if m['type']=='hello':send(type='capabilities',driver='controlled',version='1',supports=[])
 if m['type']!='start':continue
 p=pathlib.Path('.forge/calls.jsonl');p.parent.mkdir(exist_ok=True)
 prior=[json.loads(l) for l in p.read_text().splitlines()] if p.exists() else []
 prior=sum(1 for c in prior if c['model']==model and c['seat']==m['seat'])
 with p.open('a') as f:f.write(json.dumps({'model':model,'seat':m['seat'],'result_path':m['input'].get('result_path')})+'\n')
 ids={k:m[k] for k in ['effect_id','attempt_id']}
 mode=config.get(model,config.get(m['seat'],'clean'))
 # A '-once' mode holds for this member's first review only; later reviews are clean.
 if mode.endswith('-once'):mode='clean' if prior else mode[:-len('-once')]
 if mode=='fail':
  send(type='result',**ids,status='failed',error='controlled pre-session refusal');break
 send(type='accepted',**ids)
 if mode=='missing':break
 if mode=='cross-attempt':ids['attempt_id']='another-attempt'
 if mode=='cross-effect':ids['effect_id']='another-effect'
 if mode=='edit':
  pathlib.Path('candidate.txt').write_text('reviewer changed candidate\n')
  subprocess.run(['git','add','candidate.txt'],check=True,capture_output=True)
  subprocess.run(['git','-c','commit.gpgsign=false','commit','-qm','Change reviewed candidate'],check=True,capture_output=True)
 inputs={'fixes_applied':False,'spec_defect':False,'has_security_residual':False,'max_residual_severity':'none'}
 verdict='clean'
 if mode in ['hold','low','medium','high','security','scope','scope-security','scope-absent','null','string','absent']:
  verdict='security-hold' if mode=='hold' else 'residual'
  inputs['max_residual_severity']=mode if mode in ['high','low'] else 'medium'
 if mode in ['security','scope-security']:inputs['has_security_residual']=True
 if mode.startswith('scope') or mode.startswith('clean-scope'):inputs['spec_defect']=True
 if mode=='scope-absent':del inputs['has_security_residual']
 if mode=='clean-scope-fixes':inputs['fixes_applied']=True
 if mode=='null':inputs['has_security_residual']=None
 if mode=='string':inputs['has_security_residual']='false'
 if mode=='absent':del inputs['has_security_residual']
 if mode=='bad-clean':inputs['spec_defect']='false'
 send(type='result',**ids,status='succeeded',result={'result':verdict,'inputs':inputs,'notes':'Controlled local result; no provider.'});break
'''
EXEC = '''import json,sys
from pathlib import Path
prompt=Path(sys.argv[1]).read_text()
paths=[s.strip() for s in prompt.splitlines() if s.strip().startswith('/') and s.strip().endswith('.json')]
Path(paths[-1]).write_text(json.dumps({'result':sys.argv[2],'inputs':{},'notes':'Local exec control.'}))
'''


def dump(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2) + "\n")


def call(args, cwd, log):
    result = subprocess.run(list(map(str, args)), cwd=cwd, capture_output=True,
                            text=True, timeout=120)
    log.with_suffix('.stdout').write_text(result.stdout)
    log.with_suffix('.stderr').write_text(result.stderr)
    return result


def resolved_matrix(engine, out):
    expected = {
        'self': {'review:correctness': ('dsh', ['qwen-max', 'glm-flash']),
                 'review:security': ('claude', ['opus', 'glm-flash']),
                 'review:guarantees': ('codex', ['astra', 'glm-flash']),
                 'review:tests': ('claude', ['fable', 'glm-flash']),
                 'intake': ('dsh', ['glm-flash']), 'implement': ('dsh', ['glm-flash'])},
        'codex': {'review:correctness': ('claude', ['fable']),
                  'review:security': ('dsh', ['flash']), 'review:tests': ('dsh', ['glm-flash'])},
    }
    # Proposed 0098: correctness and guarantees take security's official Flash route.
    five = {'correctness': ('dsh', ['flash']), 'security': ('dsh', ['flash']),
            'tests': ('dsh', ['glm-flash']), 'guarantees': ('dsh', ['flash']),
            'independent': ('claude', ['fable'])}
    expected['codex-careful'] = {'review:' + k: v for k, v in five.items()}
    expected['codex-fast'] = {'review:chore': ('dsh', ['flash']),
        'review:feature:correctness': ('dsh', ['qwen-max', 'sonnet']),
        'review:feature:security': ('dsh', ['flash']),
        **{'review:' + lane + ':' + k: v for lane in ['design', 'engine'] for k, v in five.items()}}
    expected['mixed-opus-terra'] = {'review:' + k: v for k, v in five.items()}
    # Proposed 0099: zero-Codex careful lane; Fable correctness, Opus independent.
    expected['claude-careful'] = {'review:' + k: v for k, v in five.items()}
    expected['claude-careful']['review:correctness'] = ('claude', ['fable'])
    expected['claude-careful']['review:independent'] = ('claude', ['opus'])
    expected['claude-careful']['intake'] = ('claude', ['haiku55'])
    # Accepted 0141: claude-careful with a DashScope Qwen chief; same intake,
    # implementation and review panel.
    expected['claude-dashscope'] = dict(expected['claude-careful'])
    expected['codex']['intake'] = ('codex', ['sol'])
    expected['codex-careful']['intake'] = ('codex', ['sol'])
    expected['mixed-opus-terra']['intake'] = ('codex', ['terra61'])
    expected['codex-fast']['triage'] = ('claude', ['opus'])
    wanted_triage = dict(agent='codex-triage', provider='claude', chain=['opus'],
        models=['opus'], concrete=['claude-opus-5-6'], efforts={'opus': 'medium'},
        resolution=[('opus', 'claude', 'ok')])
    manifests = {}
    for recipe in expected:
        result = call([engine, 'library', 'recipes', 'show', recipe], ROOT, out / (recipe + '-resolved'))
        assert result.returncode == 0, result.stderr
        data = json.loads(result.stdout)
        manifest = data['manifest']
        manifests[recipe] = manifest
        agents = manifest['agents']
        actual = {k: (v['provider'], v['chain']) for k, v in agents.items()
                  if k.startswith('review') or k in ['intake', 'triage']
                  or (recipe == 'self' and k == 'implement')}
        assert actual == expected[recipe], (recipe, actual)
        for key, agent in agents.items():
            if recipe != 'self' and key.startswith('implement'):
                work = {'codex-fast': ('codex', ['luna']),
                        'mixed-opus-terra': ('claude', ['opus']),
                        'claude-careful': ('claude', ['sonnet']),
                        'claude-dashscope': ('claude', ['sonnet'])}.get(recipe, ('codex', ['sol']))
                assert (agent['provider'], agent['chain']) == work, (recipe, key, agent)
        if recipe != 'self':
            keys = (['review:design:tests', 'review:engine:tests']
                    if recipe == 'codex-fast' else ['review:tests'])
            result = call([engine, 'library', 'agents', 'show', 'codex-review-tests'], ROOT,
                          out / (recipe + '-tests-office'))
            assert result.returncode == 0, result.stderr
            office = json.loads(result.stdout)
            adapter_path = ROOT / '.brokkr/adapters/dsh.json'
            adapter = json.loads(adapter_path.read_text())
            wanted = dict(agent='codex-review-tests', provider='dsh',
                chain=['glm-flash'], model='glm-flash', chosen_index=0,
                models=['glm-flash'], efforts={}, effort=None,
                candidates=[dict(model='glm-flash', provider='dsh', effort=None)],
                concrete='spark-glm/GLM-5.3-Flash-EXL3', route='local',
                resolution=[('glm-flash', 'dsh', 'ok')],
                chosen={'index': 0, 'model': 'glm-flash', 'provider': 'dsh'},
                adapter_digest=next(a['adapter_digest'] for a in agents.values()
                                    if a['agent'] == 'codex-review-security'),
                charter_digest=office['charter_digest'])
            tests = {}
            for key, selected in agents.items():
                if not key.endswith(':tests'):
                    continue
                capability = manifest['capabilities']['sites'][key]
                assert capability['office'] == 'codex-review-tests'
                assert len(capability['candidates']) == 1
                pins = capability['candidates'][0]['model_pins']['read']
                assert pins == [{'id': adapter['models']['glm-flash'], 'route': 'spark-glm'}]
                candidates = (manifest['select']['review'][key.split(':')[1]]['panel']['tests']['candidates']
                              if recipe == 'codex-fast' else [selected])
                tests[key] = dict(agent=selected['agent'], provider=selected['provider'],
                    chain=selected['chain'], model=selected['model'],
                    chosen_index=selected['chosen_index'], effort=selected.get('effort'),
                    models=office['models'], efforts=office['efforts'], concrete=pins[0]['id'],
                    route=adapter['routes'][pins[0]['route']],
                    candidates=[dict(model=c['model'], provider=c['provider'], effort=c.get('effort'))
                                for c in candidates],
                    resolution=[(c['model'], c['provider'], c['status'])
                                for c in office['resolution']['chain']],
                    chosen=office['resolution']['chosen'],
                    adapter_digest=selected['adapter_digest'],
                    charter_digest=selected['charter_digest'])
            def assert_tests(matrix):
                assert matrix == {key: wanted for key in keys}, (recipe, matrix)
            assert_tests(tests)
            mutations = ['sonnet', 'provider', 'concrete', 'route', 'status',
                         'fallback', 'office-effort', 'compiled-effort', 'missing', 'replaced']
            for key in keys:
                for mutation in mutations:
                    bad = copy.deepcopy(tests)
                    row = bad[key]
                    if mutation == 'sonnet':
                        row.update(provider='claude', chain=['sonnet'], model='sonnet',
                                   models=['sonnet'], concrete='claude-sonnet-5-6')
                    elif mutation == 'provider':
                        row['provider'] = 'claude'
                    elif mutation == 'concrete':
                        row['concrete'] = 'dashscope/glm-5.3'
                    elif mutation == 'route':
                        row['route'] = 'uncontracted'
                    elif mutation == 'status':
                        row['resolution'] = [('glm-flash', 'dsh', 'blocked')]
                    elif mutation == 'fallback':
                        row['chain'].append('sonnet')
                    elif mutation == 'office-effort':
                        row['efforts'] = {'glm-flash': 'high'}
                    elif mutation == 'compiled-effort':
                        row['effort'] = 'high'
                        row['candidates'][0]['effort'] = 'high'
                    elif mutation == 'missing':
                        del bad[key]
                    else:
                        row['agent'] = 'review-tests'
                    try:
                        assert_tests(bad)
                    except AssertionError:
                        pass
                    else:
                        raise AssertionError(('tests mutant accepted', recipe, key, mutation))
            dump(out / (recipe + '-tests-matrix.json'),
                 dict(actual=tests, negative_controls=mutations, providers_called=False))
        # Resolve inherited efforts instead of inferring them from model aliases.
        for key in ['intake', *[k for k in agents if k.startswith('implement')]]:
            if recipe == 'self' or key not in agents:
                continue
            result = call([engine, 'library', 'agents', 'show', agents[key]['agent']], ROOT,
                          out / (recipe + '-' + key.replace(':', '-') + '-office'))
            assert result.returncode == 0, result.stderr
            office = json.loads(result.stdout)
            model = 'luna' if recipe == 'codex-fast' else 'sol'
            # Operator, 2026-11-16: every Sol 6.1 seat at medium; Luna keeps xhigh.
            effort = 'xhigh' if recipe == 'codex-fast' else 'medium'
            if recipe == 'mixed-opus-terra':
                # Terra 6.1 keeps high; Opus runs at medium (2026-11-16).
                model, effort = ('terra61', 'high') if key == 'intake' else ('opus', 'medium')
            if recipe in ['claude-careful', 'claude-dashscope']:
                model, effort = ('haiku55' if key == 'intake' else 'sonnet'), 'high'
            assert office['models'] == [model] and office['efforts'] == {model: effort}
        if recipe == 'codex-fast':
            selected = agents['triage']
            result = call([engine, 'library', 'agents', 'show', selected['agent']], ROOT, out / 'triage-office')
            assert result.returncode == 0, result.stderr
            office = json.loads(result.stdout)
            adapter = json.loads((ROOT / '.brokkr/adapters/claude.json').read_text())
            triage = dict(agent=selected['agent'], provider=selected['provider'],
                chain=selected['chain'], models=office['models'], efforts=office['efforts'],
                concrete=[adapter['models'][model] for model in office['models']],
                resolution=[(c['model'], c['provider'], c['status'])
                            for c in office['resolution']['chain']])
            def assert_triage(matrix):
                assert matrix == {'triage': wanted_triage}, matrix
            assert_triage({'triage': triage})
            # Each mutant must fail the comparison that accepted the real route.
            mutations = ['missing', 'provider', 'alias', 'model', 'effort', 'fallback']
            for mutation in mutations:
                bad = {'triage': copy.deepcopy(triage)}
                if mutation == 'missing':
                    del bad['triage']
                elif mutation == 'provider':
                    bad['triage']['provider'] = 'codex'
                elif mutation == 'alias':
                    bad['triage']['chain'] = ['sol']
                elif mutation == 'model':
                    bad['triage']['concrete'] = ['claude-sonnet-5-6']
                elif mutation == 'effort':
                    bad['triage']['efforts'] = {'opus': 'high'}
                else:
                    bad['triage']['chain'].append('sol')
                try:
                    assert_triage(bad)
                except AssertionError:
                    pass
                else:
                    raise AssertionError(('triage mutant accepted', mutation))
            dump(out / 'triage-matrix.json', dict(actual=triage, negative_controls=mutations,
                                                providers_called=False))
        # Negative controls run the same whole-matrix assertion used above.
        for key in [k for k in actual if k.startswith('review')]:
            for mutation in ['missing', 'pro', 'fallback', 'merged', 'astra']:
                bad = copy.deepcopy(actual)
                if mutation == 'missing':
                    del bad[key]
                elif mutation == 'astra':
                    # The pre-0098 Astra route must not satisfy the matrix.
                    bad[key] = ('codex', ['astra'])
                else:
                    bad[key] = ('dsh', ['deepseek-pro']) if mutation == 'pro' else ('claude', ['fable', 'sol']) if mutation == 'fallback' else ('codex', ['sol'])
                assert bad != expected[recipe], (recipe, key, mutation)
    base = manifests['self']
    shared_design = {k: v for k, v in base['agents'].items() if k.startswith('design:')}
    for recipe, manifest in manifests.items():
        design = {k: v for k, v in manifest['agents'].items() if k.startswith('design:')}
        # claude-careful and claude-dashscope replace the design crew; their
        # routes are pinned below.
        assert (design != shared_design) == (recipe in ['claude-careful', 'claude-dashscope']), recipe
        for key in ['design:check', 'verify', 'ship']:
            assert manifest['drivers'][key] == base['drivers'][key], (recipe, key)
            assert manifest['hands'][key] == base['hands'][key], (recipe, key)
            assert manifest['boundary'][key] == base['boundary'][key], (recipe, key)
    mixed_route(engine, out, manifests)
    claude_careful_route(engine, out, manifests)
    claude_dashscope_route(engine, out, manifests)
    print('resolved triage/intake, work/review matrices and negative controls passed', flush=True)


# Operator-directed mixed route (proposed 0090, review members per proposed
# 0098): office, provider, concrete pin,
# adapter route and office effort for each of its seven model seats.
MIXED_ROUTE = {
    'intake': ('mixed-terra-intake', 'codex', 'terra61', 'gpt-6.1-terra', None, 'high'),
    'implement': ('mixed-opus-implementer', 'claude', 'opus', 'claude-opus-5-6', None, 'medium'),
    'review:correctness': ('codex-review-astra-correctness', 'dsh', 'flash', 'deepseek-flash',
                           ('deepseek-official', 'uncontracted'), 'high'),
    'review:security': ('codex-review-security', 'dsh', 'flash', 'deepseek-flash',
                        ('deepseek-official', 'uncontracted'), 'high'),
    'review:tests': ('codex-review-tests', 'dsh', 'glm-flash', 'spark-glm/GLM-5.3-Flash-EXL3',
                     ('spark-glm', 'local'), None),
    'review:guarantees': ('codex-review-guarantees', 'dsh', 'flash', 'deepseek-flash',
                          ('deepseek-official', 'uncontracted'), 'high'),
    'review:independent': ('codex-review-independent', 'claude', 'fable', 'claude-fable-5-2', None, 'medium'),
}


def mixed_route(engine, out, manifests):
    mixed, careful = manifests['mixed-opus-terra'], manifests['codex-careful']
    adapters = {name: json.loads((ROOT / f'.brokkr/adapters/{name}.json').read_text())
                for name in ['codex', 'claude', 'dsh']}
    source = json.loads((ROOT / '.brokkr/recipes/mixed-opus-terra/bundle.json').read_text())
    observed = {}
    for key in MIXED_ROUTE:
        selected = mixed['agents'].get(key)
        if selected is None:
            continue
        result = call([engine, 'library', 'agents', 'show', selected['agent']], ROOT,
                      out / ('mixed-' + key.replace(':', '-') + '-office'))
        assert result.returncode == 0, result.stderr
        office = json.loads(result.stdout)
        site = mixed['capabilities']['sites'][key]
        pins = [p for c in site['candidates'] for p in c['model_pins']['read']]
        observed[key] = dict(agent=selected['agent'], site_office=site['office'],
            provider=selected['provider'], chain=selected['chain'], model=selected['model'],
            chosen_index=selected['chosen_index'], skipped=selected['skipped'],
            effort=selected.get('effort'), models=office['models'], efforts=office['efforts'],
            resolution=[(c['model'], c['provider'], c['status']) for c in office['resolution']['chain']],
            chosen=office['resolution']['chosen'], concrete=[p['id'] for p in pins],
            route=[(p['route'], adapters[selected['provider']]['routes'][p['route']])
                   for p in pins if 'route' in p],
            charter=office['charter'], limits=office.get('limits'),
            hands=mixed['hands'].get(key), boundary=mixed['boundary'].get(key))
    observed['source'] = dict(extends=source['extends'], override=source['override'],
                              seats=sorted(source['seats']))
    observed['aliases'] = {a: adapters['codex']['models'][a] for a in ['terra', 'terra61']}

    def charter(agent):
        office = json.loads((ROOT / f'.brokkr/agents/{agent}.json').read_text())
        while 'charter' not in office:
            office = json.loads((ROOT / f".brokkr/agents/{office['extends']}.json").read_text())
        return office['charter']
    wanted = {}
    for key, (agent, provider, model, concrete, route, effort) in MIXED_ROUTE.items():
        work = key in ['intake', 'implement']
        base = 'intake' if key == 'intake' else 'implementer'
        wanted[key] = dict(agent=agent, site_office=agent, provider=provider, chain=[model],
            model=model, chosen_index=0, skipped=[], effort=None, models=[model],
            efforts={model: effort} if effort else {},
            resolution=[(model, provider, 'ok')],
            chosen={'index': 0, 'model': model, 'provider': provider},
            concrete=[concrete], route=[route] if route else [], charter=charter(agent),
            limits=json.loads((ROOT / f'.brokkr/agents/{base}.json').read_text())['limits'] if work else None,
            hands=careful['hands'].get(key), boundary=careful['boundary'].get(key))
    wanted['source'] = dict(extends='codex-careful', seats=['implement', 'intake'],
        override={'bundle': ['description'], 'seats': ['intake', 'implement']})
    wanted['aliases'] = {'terra': 'gpt-5.6-terra', 'terra61': 'gpt-6.1-terra'}
    # Limits are the office layer; the recipe's own 7200s seat limit is source-only.
    assert source['seats']['implement']['limits'] == {'max_attempts': 3, 'timeout_seconds': 7200}
    assert wanted['implement']['limits']['timeout_seconds'] == 14400

    def assert_mixed(matrix):
        assert matrix == wanted, matrix
        # Everything outside the two work seats is careful's, field for field.
        for section in set(mixed) | set(careful):
            if section in ['agents', 'capabilities', 'files', 'bundle_name']:
                continue
            assert mixed[section] == careful[section], section
        for section in ['agents', 'sites']:
            a = mixed[section] if section == 'agents' else mixed['capabilities']['sites']
            b = careful[section] if section == 'agents' else careful['capabilities']['sites']
            assert set(a) == set(b), section
            assert sorted(k for k in a if a[k] != b[k]) == ['implement', 'intake'], section
        assert {k: v for k, v in mixed['capabilities'].items() if k != 'sites'} == \
            {k: v for k, v in careful['capabilities'].items() if k != 'sites'}
    assert_mixed(observed)
    mutations = ['model', 'provider', 'concrete', 'route', 'effort', 'compiled-effort',
                 'status', 'fallback', 'missing', 'replaced', 'hands', 'boundary']
    rejected = []
    for key in MIXED_ROUTE:
        for mutation in mutations:
            bad = copy.deepcopy(observed)
            row = bad[key]
            if mutation == 'model':
                row['concrete'] = ['claude-sonnet-5-6']
            elif mutation == 'provider':
                row['provider'] = 'codex' if row['provider'] != 'codex' else 'claude'
            elif mutation == 'concrete':
                row['concrete'] = ['dashscope/glm-5.3']
            elif mutation == 'route':
                row['route'] = [('spark-glm', 'local')] if key != 'review:tests' else [('dashscope', 'uncontracted')]
            elif mutation == 'effort':
                row['efforts'] = {row['model']: 'xhigh'}
            elif mutation == 'compiled-effort':
                row['effort'] = 'high'
            elif mutation == 'status':
                row['resolution'] = [(row['model'], row['provider'], 'blocked')]
            elif mutation == 'fallback':
                row['chain'].append('sonnet')
            elif mutation == 'missing':
                del bad[key]
            elif mutation == 'replaced':
                row['agent'] = 'review-correctness' if key.startswith('review') else 'implementer'
            elif mutation == 'hands':
                row['hands'] = {'kind': 'workspace', 'network': True, 'binds': []}
            else:
                row['boundary'] = 'harness'
            rejected.append(refuses(assert_mixed, bad, ('mixed', key, mutation)))
    for mutation in ['alias', 'terra61', 'override', 'seat', 'merged', 'extra-member']:
        bad = copy.deepcopy(observed)
        if mutation == 'alias':
            bad['aliases']['terra'] = 'gpt-6.1-terra'
        elif mutation == 'terra61':
            bad['aliases']['terra61'] = 'gpt-5.6-terra'
        elif mutation == 'override':
            bad['source']['override']['seats'].append('review')
        elif mutation == 'seat':
            bad['source']['seats'].append('review')
        elif mutation == 'merged':
            bad['review:guarantees'] = copy.deepcopy(bad['review:correctness'])
        else:
            bad['review:extra'] = copy.deepcopy(bad['review:tests'])
        rejected.append(refuses(assert_mixed, bad, ('mixed', mutation)))
    dump(out / 'mixed-route-matrix.json', dict(actual=observed, rejected=rejected,
         presence='unknown: resolution is not a provider invocation', providers_called=False))


# Operator-directed zero-Codex careful lane (proposed 0099): office, provider,
# concrete pin, adapter route, office effort (None: not applicable) and
# workspace hands for each of its ten model seats.
CLAUDE_CAREFUL_ROUTE = {
    'intake': ('claude-intake', 'claude', 'haiku55', 'claude-haiku-5-5', None, 'high', True),
    'design:positions:simplicity': ('claude-position-simplicity', 'claude', 'opus',
                                    'claude-opus-5-6', None, 'medium', True),
    'design:positions:robustness': ('dsh-position-robustness', 'dsh', 'flash', 'deepseek-flash',
                                    ('deepseek-official', 'uncontracted'), 'high', False),
    'design:chief': ('claude-chief-architect', 'claude', 'fable', 'claude-fable-5-2', None, 'medium', True),
    'implement': ('claude-implementer', 'claude', 'sonnet', 'claude-sonnet-5-6', None, 'high', True),
    'review:correctness': ('codex-review-correctness', 'claude', 'fable', 'claude-fable-5-2',
                           None, 'medium', False),
    'review:security': ('codex-review-security', 'dsh', 'flash', 'deepseek-flash',
                        ('deepseek-official', 'uncontracted'), 'high', False),
    'review:guarantees': ('codex-review-guarantees', 'dsh', 'flash', 'deepseek-flash',
                          ('deepseek-official', 'uncontracted'), 'high', False),
    'review:tests': ('codex-review-tests', 'dsh', 'glm-flash', 'spark-glm/GLM-5.3-Flash-EXL3',
                     ('spark-glm', 'local'), None, False),
    'review:independent': ('claude-review-independent', 'claude', 'opus', 'claude-opus-5-6',
                           None, 'medium', False),
}
VALIDATOR = ['scripts/design-check.sh', 'scripts/speckit/check-prerequisites.sh',
             'scripts/speckit/common.sh']


def claude_careful_route(engine, out, manifests):
    cc, careful = manifests['claude-careful'], manifests['codex-careful']
    adapters = {name: json.loads((ROOT / f'.brokkr/adapters/{name}.json').read_text())
                for name in ['codex', 'claude', 'dsh']}
    source = json.loads((ROOT / '.brokkr/recipes/claude-careful/bundle.json').read_text())
    observed = {}
    for key in CLAUDE_CAREFUL_ROUTE:
        selected = cc['agents'].get(key)
        if selected is None:
            continue
        result = call([engine, 'library', 'agents', 'show', selected['agent']], ROOT,
                      out / ('claude-careful-' + key.replace(':', '-') + '-office'))
        assert result.returncode == 0, result.stderr
        office = json.loads(result.stdout)
        site = cc['capabilities']['sites'][key]
        pins = [p for c in site['candidates'] for p in c['model_pins']['read']]
        observed[key] = dict(agent=selected['agent'], site_office=site['office'],
            provider=selected['provider'], chain=selected['chain'], model=selected['model'],
            chosen_index=selected['chosen_index'], skipped=selected['skipped'],
            effort=selected.get('effort'), models=office['models'], efforts=office['efforts'],
            resolution=[(c['model'], c['provider'], c['status']) for c in office['resolution']['chain']],
            chosen=office['resolution']['chosen'], concrete=[p['id'] for p in pins],
            route=[(p['route'], adapters[selected['provider']]['routes'][p['route']])
                   for p in pins if 'route' in p],
            charter=office['charter'], limits=office.get('limits'),
            hands=cc['hands'].get(key), boundary=cc['boundary'].get(key))
    # The whole composed route, not only the ten rows: every hired provider
    # and every concrete pin any site can read.
    sites = cc['capabilities']['sites'].values()
    observed['providers'] = sorted({a['provider'] for a in cc['agents'].values()}
                                   | {c['provider'] for s in sites for c in s['candidates']})
    observed['pins'] = sorted({p['id'] for s in sites for c in s['candidates']
                               for p in c['model_pins']['read']})
    observed['source'] = dict(extends=source['extends'], override=source['override'],
        seats=sorted(source['seats']),
        limits={k: source['seats'][k].get('limits') for k in ['implement', 'review']})
    observed['validator'] = {k: v for k, v in cc['files'].items() if k.startswith('scripts/')}
    observed['aliases'] = {a: adapters['claude']['models'][a] for a in ['haiku', 'haiku55']}

    def charter(agent):
        office = json.loads((ROOT / f'.brokkr/agents/{agent}.json').read_text())
        while 'charter' not in office:
            office = json.loads((ROOT / f".brokkr/agents/{office['extends']}.json").read_text())
        return office['charter']
    base_limits = {key: json.loads((ROOT / f'.brokkr/agents/{base}.json').read_text())['limits']
                   for key, base in [('intake', 'intake'), ('implement', 'implementer')]}
    wanted = {}
    for key, (agent, provider, model, concrete, route, effort, hands) in CLAUDE_CAREFUL_ROUTE.items():
        wanted[key] = dict(agent=agent, site_office=agent, provider=provider, chain=[model],
            model=model, chosen_index=0, skipped=[], effort=None, models=[model],
            efforts={model: effort} if effort else {},
            resolution=[(model, provider, 'ok')],
            chosen={'index': 0, 'model': model, 'provider': provider},
            concrete=[concrete], route=[route] if route else [], charter=charter(agent),
            limits=base_limits.get(key),
            hands=careful['hands']['intake'] if hands else None,
            boundary='namespace' if hands else None)
    wanted['providers'] = ['claude', 'dsh', 'exec']
    wanted['pins'] = sorted({row[3] for row in CLAUDE_CAREFUL_ROUTE.values()})
    four_hours = {'max_attempts': 3, 'timeout_seconds': 14400}
    wanted['source'] = dict(extends='codex-careful', seats=['design', 'implement', 'intake', 'review'],
        override={'bundle': ['description'], 'seats': ['intake', 'design', 'implement', 'review']},
        limits={'implement': four_hours, 'review': four_hours})
    wanted['validator'] = {k: manifests['self']['files'][k] for k in VALIDATOR}
    wanted['aliases'] = {'haiku': 'claude-haiku-4-5-20251001', 'haiku55': 'claude-haiku-5-5'}
    assert all(p['provider'] != 'codex' for p in cc['agents'].values())

    def assert_claude_careful(matrix):
        assert matrix == wanted, matrix
        # Outside the model offices, everything is careful's, field for field.
        for section in set(cc) | set(careful):
            if section in ['agents', 'capabilities', 'files', 'bundle_name', 'hands', 'boundary']:
                continue
            assert cc[section] == careful[section], section
        for section in ['hands', 'boundary']:
            # Only the hands-less dsh robustness position drops out.
            assert set(careful[section]) - set(cc[section]) == {'design:positions:robustness'}, section
            assert all(cc[section][k] == careful[section][k] for k in cc[section]
                       if k not in ['intake', 'implement', 'design:chief',
                                    'design:positions:simplicity']), section
        assert set(cc['agents']) == set(careful['agents'])
        assert set(cc['capabilities']['sites']) == set(careful['capabilities']['sites'])
        assert {k: v for k, v in cc['capabilities'].items() if k != 'sites'} == \
            {k: v for k, v in careful['capabilities'].items() if k != 'sites'}
    assert_claude_careful(observed)
    mutations = ['model', 'provider', 'concrete', 'route', 'effort', 'compiled-effort',
                 'status', 'fallback', 'missing', 'replaced', 'hands', 'boundary']
    rejected = []
    for key in CLAUDE_CAREFUL_ROUTE:
        for mutation in mutations:
            bad = copy.deepcopy(observed)
            row = bad[key]
            if mutation == 'model':
                row['concrete'] = ['gpt-6.2-sol']
            elif mutation == 'provider':
                row['provider'] = 'codex'
            elif mutation == 'concrete':
                row['concrete'] = ['dashscope/glm-5.3']
            elif mutation == 'route':
                row['route'] = [('spark-glm', 'local')] if key != 'review:tests' else [('dashscope', 'uncontracted')]
            elif mutation == 'effort':
                row['efforts'] = {row['model']: 'xhigh'}
            elif mutation == 'compiled-effort':
                row['effort'] = 'high'
            elif mutation == 'status':
                row['resolution'] = [(row['model'], row['provider'], 'blocked')]
            elif mutation == 'fallback':
                row['chain'].append('sonnet' if row['model'] != 'sonnet' else 'opus')
            elif mutation == 'missing':
                del bad[key]
            elif mutation == 'replaced':
                row['agent'] = 'review-correctness' if key.startswith('review') else 'implementer'
            elif mutation == 'hands':
                row['hands'] = {'kind': 'workspace', 'network': True, 'binds': []}
            else:
                row['boundary'] = 'harness'
            rejected.append(refuses(assert_claude_careful, bad, ('claude-careful', key, mutation)))
    for mutation in ['codex-provider', 'gpt-pin', 'haiku-4.5', 'glm-effort', 'codex-design',
                     'validator', 'implement-limit', 'review-limit', 'historical-haiku',
                     'merged', 'extra-member']:
        bad = copy.deepcopy(observed)
        if mutation == 'codex-provider':
            bad['providers'] = sorted(bad['providers'] + ['codex'])
        elif mutation == 'gpt-pin':
            bad['pins'] = sorted(bad['pins'] + ['gpt-6.2-sol'])
        elif mutation == 'haiku-4.5':
            bad['intake']['concrete'] = ['claude-haiku-4-5-20251001']
        elif mutation == 'glm-effort':
            bad['review:tests']['efforts'] = {'glm-flash': 'high'}
        elif mutation == 'codex-design':
            bad['design:positions:simplicity'].update(agent='codex-position-simplicity',
                site_office='codex-position-simplicity', provider='codex', chain=['sol'],
                model='sol', models=['sol'], efforts={'sol': 'high'}, concrete=['gpt-6.2-sol'])
        elif mutation == 'validator':
            bad['validator']['scripts/design-check.sh'] = '0' * 64
        elif mutation == 'implement-limit':
            bad['source']['limits']['implement'] = {'max_attempts': 3, 'timeout_seconds': 7200}
        elif mutation == 'review-limit':
            bad['source']['limits']['review'] = {'max_attempts': 3, 'timeout_seconds': 3600}
        elif mutation == 'historical-haiku':
            bad['aliases']['haiku'] = 'claude-haiku-5-5'
        elif mutation == 'merged':
            bad['review:guarantees'] = copy.deepcopy(bad['review:security'])
        else:
            bad['review:extra'] = copy.deepcopy(bad['review:tests'])
        rejected.append(refuses(assert_claude_careful, bad, ('claude-careful', mutation)))
    dump(out / 'claude-careful-route-matrix.json', dict(actual=observed, rejected=rejected,
         presence='unknown: resolution is not a provider invocation', providers_called=False))


# Operator-directed DashScope chief (accepted 0141, 2026-11-30): the design
# chief is Qwen 4.0 Max on DashScope through dsh; every other seat, gate and
# file is claude-careful's.
DASHSCOPE_CHIEF = dict(agent='dsh-chief-architect', site_office='dsh-chief-architect',
    provider='dsh', chain=['qwen-max'], model='qwen-max', chosen_index=0, skipped=[],
    effort=None, models=['qwen-max'], efforts={},
    resolution=[('qwen-max', 'dsh', 'ok')],
    chosen={'index': 0, 'model': 'qwen-max', 'provider': 'dsh'},
    concrete=['dashscope/qwen4-max'],
    route=[('dashscope', {'egress': 'uncontracted', 'overlay': {
        'file': 'overlays/dashscope-qwen4-max.yml',
        'sha256': '4093b5a0f7262ce1538607039005fab8ce87c58bcb61aeceec0ea756f2093434'}})],
    charter='charters/chief-architect.md', hands=None, boundary=None)


def claude_dashscope_route(engine, out, manifests):
    cd, cc = manifests['claude-dashscope'], manifests['claude-careful']
    dsh = json.loads((ROOT / '.brokkr/adapters/dsh.json').read_text())
    source = json.loads((ROOT / '.brokkr/recipes/claude-dashscope/bundle.json').read_text())
    key = 'design:chief'
    selected = cd['agents'][key]
    result = call([engine, 'library', 'agents', 'show', selected['agent']], ROOT,
                  out / 'claude-dashscope-design-chief-office')
    assert result.returncode == 0, result.stderr
    office = json.loads(result.stdout)
    site = cd['capabilities']['sites'][key]
    pins = [p for c in site['candidates'] for p in c['model_pins']['read']]
    sites = cd['capabilities']['sites'].values()
    observed = dict(chief=dict(agent=selected['agent'], site_office=site['office'],
            provider=selected['provider'], chain=selected['chain'], model=selected['model'],
            chosen_index=selected['chosen_index'], skipped=selected['skipped'],
            effort=selected.get('effort'), models=office['models'], efforts=office['efforts'],
            resolution=[(c['model'], c['provider'], c['status'])
                        for c in office['resolution']['chain']],
            chosen=office['resolution']['chosen'], concrete=[p['id'] for p in pins],
            route=[(p['route'], dsh['routes'][p['route']]) for p in pins if 'route' in p],
            charter=office['charter'], hands=cd['hands'].get(key),
            boundary=cd['boundary'].get(key)),
        providers=sorted({a['provider'] for a in cd['agents'].values()}
                         | {c['provider'] for s in sites for c in s['candidates']}),
        source=dict(extends=source['extends'], override=source['override'],
                    seats=sorted(source['seats'])),
        validator={k: v for k, v in cd['files'].items() if k.startswith('scripts/')},
        alias=dsh['models']['qwen-max'])
    # The design seat is claude-careful's but for the chief's office.
    design = copy.deepcopy(json.loads(
        (ROOT / '.brokkr/recipes/claude-careful/bundle.json').read_text())['seats']['design'])
    for step in design['sequence']:
        if step.get('name') == 'chief':
            step['agent'] = 'dsh-chief-architect'
    wanted = dict(chief=DASHSCOPE_CHIEF, providers=['claude', 'dsh', 'exec'],
        source=dict(extends='claude-careful', seats=['design'],
                    override={'bundle': ['description'], 'seats': ['design']}),
        validator={k: manifests['self']['files'][k] for k in VALIDATOR},
        alias='dashscope/qwen4-max')
    assert source['seats']['design'] == design

    def assert_claude_dashscope(matrix):
        assert matrix == wanted, matrix
        # Everything else is claude-careful's, field for field.
        for section in set(cd) | set(cc):
            if section in ['agents', 'capabilities', 'files', 'bundle_name', 'hands', 'boundary']:
                continue
            assert cd[section] == cc[section], section
        for section in ['agents', 'hands', 'boundary']:
            rest = lambda m: {k: v for k, v in m[section].items() if k != key}
            assert rest(cd) == rest(cc), section
        assert set(cd['agents']) == set(cc['agents'])
        assert {k: v for k, v in cd['capabilities']['sites'].items() if k != key} == \
            {k: v for k, v in cc['capabilities']['sites'].items() if k != key}
        assert {k: v for k, v in cd['capabilities'].items() if k != 'sites'} == \
            {k: v for k, v in cc['capabilities'].items() if k != 'sites'}
    assert_claude_dashscope(observed)
    rejected = []
    for mutation in ['fable', 'provider', 'concrete', 'route', 'effort', 'compiled-effort',
                     'status', 'fallback', 'replaced', 'hands', 'boundary', 'codex-provider',
                     'override', 'validator', 'alias']:
        bad = copy.deepcopy(observed)
        row = bad['chief']
        if mutation == 'fable':
            row.update(agent='claude-chief-architect', site_office='claude-chief-architect',
                       provider='claude', chain=['fable'], model='fable', models=['fable'],
                       efforts={'fable': 'medium'}, concrete=['claude-fable-5-2'], route=[])
        elif mutation == 'provider':
            row['provider'] = 'claude'
        elif mutation == 'concrete':
            row['concrete'] = ['dashscope/qwen3.8-max']
        elif mutation == 'route':
            row['route'] = [('spark-glm', 'local')]
        elif mutation == 'effort':
            row['efforts'] = {'qwen-max': 'high'}
        elif mutation == 'compiled-effort':
            row['effort'] = 'high'
        elif mutation == 'status':
            row['resolution'] = [('qwen-max', 'dsh', 'blocked')]
        elif mutation == 'fallback':
            row['chain'].append('fable')
        elif mutation == 'replaced':
            row['agent'] = 'chief-architect'
        elif mutation == 'hands':
            row['hands'] = {'kind': 'workspace', 'network': True, 'binds': []}
        elif mutation == 'boundary':
            row['boundary'] = 'namespace'
        elif mutation == 'codex-provider':
            bad['providers'] = sorted(bad['providers'] + ['codex'])
        elif mutation == 'override':
            bad['source']['override']['seats'].append('review')
        elif mutation == 'validator':
            bad['validator']['scripts/design-check.sh'] = '0' * 64
        else:
            bad['alias'] = 'dashscope/qwen3.8-max'
        rejected.append(refuses(assert_claude_dashscope, bad, ('claude-dashscope', mutation)))
    dump(out / 'claude-dashscope-route-matrix.json', dict(actual=observed, rejected=rejected,
         presence='unknown: resolution is not a provider invocation', providers_called=False))


def refuses(comparator, bad, label):
    try:
        comparator(bad)
    except AssertionError:
        return label
    raise AssertionError(('mutant accepted',) + label)


def fixture(engine, out, name, roles, outcomes, fallback=False, single=False, redesign=False, boxed=False):
    case = out / name
    case.mkdir()
    (case / 'driver.py').write_text(DRIVER)
    dump(case / 'outcomes.json', outcomes)
    (case / 'candidate.txt').write_text('verified candidate\n')
    (case / '.gitignore').write_text('.forge/\n')
    (case / 'house.txt').write_text('Local controlled proof, no delivery.\n')
    dump(case / 'realms.json', {'schema': 'forge.realms/v4', 'realms': [
        dict(name='probe', path='.', default_branch='main', house='house.txt', boundary='namespace' if boxed else 'harness')],
        'journal': '.forge/probe.db'})
    # Existing policies are used verbatim for review rules, including all hard stops.
    policy = json.loads((ROOT / '.brokkr/recipes/self/policy.json').read_text())
    review_rules = [r for r in policy['rules'] if r['from'] == 'review']
    table = dict(schema=policy['schema'], phases=['prepare','verify','review','ship','done','stop'],
                 initial='prepare', terminal=['done','stop'], shippable_from=['review'], rules=[
        dict(id='PREPARE', **{'from':'prepare'}, result='complete', next='verify', reason='Fixture setup.'),
        dict(id='VERIFIED', **{'from':'verify'}, result='verified', next='review', reason='Candidate witness.'),
        *review_rules,
        dict(id='SHIPPED', **{'from':'ship'}, result='shipped', next='done', reason='Local terminal only.')])
    # Decision 0102's 2026-10-31 addendum: with `redesign`, self's returns to
    # design enter a live phase whose controlled check answers `designed` and
    # returns to verify, so self's spec-defect rows, ids and conditions
    # verbatim, drive a real loop through review until they ship or park at
    # the sixth review. The engine seats a phase named `design` only in a
    # realm with a dialect, which this fixture realm lacks, so the stand-in
    # is named `redesign`. (The real route runs design -> implement ->
    # verify; implement is a terminal here like every other return target.)
    if redesign:
        table['phases'].insert(1, 'redesign')
        table['rules'].insert(1, dict(id='REDESIGNED', **{'from':'redesign'}, result='designed',
                                      next='verify', reason='Fixture redesign.'))
        for rule in table['rules']:
            if rule.get('next') == 'design':
                rule['next'] = 'redesign'
    # Return targets exist but are terminal in this fixture: policy full traces are
    # separately covered by the source-linked policy sweep, not guessed here.
    # A parking rule names no next phase and stays a park.
    for rule in table['rules']:
        if 'next' in rule and rule['next'] not in table['phases']:
            rule['next'] = 'stop'
    bundle_dir = case / 'recipes/probe'
    bundle_dir.mkdir(parents=True)
    (bundle_dir / 'exec.py').write_text(EXEC)
    exec_adapter = json.loads((ROOT/'.brokkr/adapters/exec.json').read_text())
    dump(case/'adapters/exec.json', exec_adapter)
    models = {role: role for role in roles}
    if fallback:
        models.update({'qwen-max':'dashscope/qwen4-max','sonnet':'claude-sonnet-5-6'})
    adapter = dict(provider='controlled', trust_tier='trusted', egress='uncontracted', binary='python3',
        driver=['python3', str(case/'driver.py')], models=models, judges=list(models),
        model_flag='--model', efforts=[], effort_flag='unsupported', tool_permissions='unsupported',
        # Synthetic declarations: the engine launches no model seat without
        # them. The driver is this fixture's own script and loads no MCP server.
        mcp={'carriage': {'measured': 'synthetic: controlled fixture driver'}, 'shapes': [
            dict(invocation=invocation, hands=hands,
                 measured_on=dict(harness='<custom>', binary='python3', version='1', host='linux'),
                 **{axis: {'measured': 'synthetic: controlled fixture driver'}
                    for axis in ['ambient', 'native_write', 'store_read', 'process_read']})
            for invocation in ['cold', 'replacement'] for hands in ['none', 'boxed']]},
        native_capabilities={'unmeasured': 'the controlled driver is a script and serves no model'},
        harness_auth={'names': [], 'measured': 'the controlled driver reads no authentication name'},
        hands={'workspace':[]})
    dump(case/'adapters/controlled.json', adapter)
    panel = {}
    for role in roles:
        dump(case/f'agents/{role}.json', {'description':'Controlled review member', 'charter':'review.md',
            'models':['qwen-max','sonnet'] if fallback and role=='correctness' else [role],
            **({'inputs':list(SAFE)} if single else {}),
            **({'hands':{'kind':'workspace','network':False,'binds':[]}} if boxed else {})})
        panel[role] = {'class':'gate','agent':role}
    (case/'agents/review.md').write_text('Read-only controlled reviewer.\n')
    def exec_seat(word):
        return {'class':'gate','driver':{'command':['{brokkr}','driver','exec','--','python3',
                './exec.py','{prompt_file}',word]}, 'hands':{'kind':'workspace','network':False,'binds':[]},
                'results':[word], 'limits':{'max_attempts':1,'timeout_seconds':30}}
    review = dict(results=['clean','residual','security-hold'], inputs=list(SAFE),
                  limits={'max_attempts':3,'timeout_seconds':30})
    review.update(panel[roles[0]] if single else {'aggregate':'review-panel','panel':panel})
    if single:
        del review['inputs']
    bundle = dict(name='probe', policy='policy.json', protected_phase='review', seats={
        'prepare':exec_seat('complete'), 'verify':exec_seat('verified'), 'review':review,
        'ship':exec_seat('shipped')})
    if redesign:
        bundle['seats']['redesign'] = exec_seat('designed')
    dump(bundle_dir/'bundle.json', bundle)
    dump(bundle_dir/'policy.json', table)
    for args in [['git','init','-qb','main'], ['git','config','user.email','probe@invalid'],
                 ['git','config','user.name','Routing proof'], ['git','add','.'],
                 ['git','-c','commit.gpgsign=false','commit','-qm','Prepare controlled review']]:
        subprocess.run(args,cwd=case,check=True,capture_output=True)
    run = call([engine,'run','--bundle','recipes/probe','--db','.forge/probe.db',
                '--feature','Controlled offline review proof; no publication','--no-view'],case,out/(name+'-run'))
    view = call([engine,'runs','inspect','--db','.forge/probe.db','--run','latest','--json'],case,out/(name+'-inspect'))
    assert view.returncode == 0, (name,run.stderr,view.stderr)
    data = json.loads(view.stdout)
    journal = [{'type':e['event_type'],'payload':json.loads(e['payload_json'])} for e in data['journal']]
    calls_path = case/'.forge/calls.jsonl'
    calls = [json.loads(line) for line in calls_path.read_text().splitlines()] if calls_path.exists() else []
    return dict(case=name,status=data['summary']['status'],calls=calls,journal=journal)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--engine',required=True,type=Path)
    parser.add_argument('--out',required=True,type=Path)
    args=parser.parse_args()
    engine=args.engine.resolve();out=args.out.resolve();out.mkdir(parents=True,exist_ok=False)
    record=json.loads((ROOT/'.brokkr/recipes/self/tooling.json').read_text())['brokkr']
    digest=hashlib.sha256(engine.read_bytes()).hexdigest()
    assert digest==record['binary_sha256'], 'Refuse an unrecorded engine'
    resolved_matrix(engine,out)
    rows=[]
    # Brokkr 0.20.0 retries a failed panel, and so reaches a member's fallback
    # model, only when every member's hands are boxed. Fallback cases box them.
    def check(name,roles,outcomes,want,fallback=False,single=False,redesign=False,boxed=None):
        row=fixture(engine,out,name,roles,outcomes,fallback,single,redesign,
                    fallback if boxed is None else boxed)
        assert (row['status']=='completed')==want,(name,row['status'])
        rows.append(row)
        print(name,row['status'],flush=True)
        return row
    def rulings(row):
        return [e['payload'] for e in row['journal']
                if e['type']=='transition/decided' and e['payload'].get('from')=='review']
    def entered(row,phase):
        return sum(1 for e in row['journal'] if e['type']=='phase/entered' and e['payload'].get('phase')==phase)
    def spec_defect(roles,name,mode,want,expected,status,designs):
        # Decision 0102's 2026-10-31 addendum, through a live design phase: the
        # review rulings in order, the run's end, and how often design ran.
        row=check(name,roles,{roles[-1]:mode},want,redesign=True)
        ids=[r.get('rule_id') for r in rulings(row)]
        assert ids==expected,(name,ids)
        assert row['status']==status,(name,row['status'])
        assert entered(row,'redesign')==designs,(name,entered(row,'redesign'))
        assert entered(row,'ship')==(1 if want else 0),name
        return row
    for mode,want in [('fail',True),('clean',True),('high',False),('bad-clean',False),('null',False),('string',False),('absent',False)]:
        row=check('qwen-'+mode,['correctness','security'],{'dashscope/qwen4-max':mode},want,True)
        models=[c['model'] for c in row['calls'] if c['seat']=='review:correctness']
        assert models==(['dashscope/qwen4-max','claude-sonnet-5-6'] if mode=='fail' else ['dashscope/qwen4-max']),models
    row=check('exhausted',['correctness','security'],{'dashscope/qwen4-max':'fail','claude-sonnet-5-6':'fail'},False,True)
    assert [c['model'] for c in row['calls'] if c['seat']=='review:correctness']==['dashscope/qwen4-max','claude-sonnet-5-6','claude-sonnet-5-6']
    # The unboxed twin of qwen-fail: the first failure parks for the operator and
    # the fallback model is never called.
    row=check('unboxed-fail',['correctness','security'],{'dashscope/qwen4-max':'fail'},False,True,boxed=False)
    assert row['status']=='awaiting_operator',row['status']
    assert [c['model'] for c in row['calls'] if c['seat']=='review:correctness']==['dashscope/qwen4-max'],row['calls']
    row=check('security-failure',['correctness','security'],{'security':'fail'},False,True)
    assert all(c['model']=='security' for c in row['calls'] if c['seat']=='review:security')
    for roles in [['security'],['correctness','security'],['correctness','security','tests'],
                  ['correctness','security','tests','guarantees','independent']]:
        n=len(roles);single=n==1
        check(f'{n}-clean',roles,{},True,single=single)
        for mode in ['hold','high','security','null','string','absent','scope','missing','cross-attempt','cross-effect','edit']:
            subject='security' if mode=='hold' else roles[-1]
            row=check(f'{n}-{mode}',roles,{subject:mode},False,single=single)
            if mode=='scope':
                # Decision 0102's 2026-10-31 addendum: no longer a hard stop.
                assert [r.get('rule_id') for r in rulings(row)]==['REVIEW-RESIDUAL-SPEC-REDESIGN'],rulings(row)
            if mode=='missing':
                assert not any(e['type']=='effect/succeeded' and e['payload'].get('result',{}).get('result')=='clean' for e in row['journal'])
        if n==5:
            # Decision 0102: a medium returns to implement (terminal here); a low ships.
            row=check('independent-medium',roles,{'independent':'medium'},False)
            assert any(e['type']=='transition/decided' and e['payload'].get('rule_id')=='REVIEW-RESIDUAL-REWORK' for e in row['journal']),row['journal']
            row=check('independent-low',roles,{'independent':'low'},True)
            assert any(e['type']=='transition/decided' and e['payload']['from']=='review' and e['payload']['result']=='residual' for e in row['journal'])
            # Decision 0102's 2026-10-31 addendum: a spec defect returns to design,
            # shares the five returns, then parks; unknown facts still stop.
            redesign=['REVIEW-RESIDUAL-SPEC-REDESIGN']
            spec_defect(roles,'spec-redesign','scope-once',True,
                        redesign+['REVIEW-CLEAN-NO-FIXES'],'completed',1)
            spec_defect(roles,'spec-clean-redesign','clean-scope-once',True,
                        ['REVIEW-CLEAN-SPEC-REDESIGN','REVIEW-CLEAN-NO-FIXES'],'completed',1)
            spec_defect(roles,'spec-exhausted','scope',False,
                        redesign*5+['REVIEW-RESIDUAL-SPEC-EXHAUSTED'],'awaiting_operator',5)
            spec_defect(roles,'spec-clean-exhausted','clean-scope',False,
                        ['REVIEW-CLEAN-SPEC-REDESIGN']*5+['REVIEW-CLEAN-SPEC-EXHAUSTED'],
                        'awaiting_operator',5)
            row=spec_defect(roles,'spec-absent','scope-absent',False,
                            ['REVIEW-RESIDUAL-UNSAFE'],'stopped',0)
            assert rulings(row)[0]['inputs'].get('has_security_residual') is None,rulings(row)
            spec_defect(roles,'spec-clean-fixes','clean-scope-fixes',False,
                        ['REVIEW-CLEAN-UNSAFE'],'stopped',0)
            # A spec defect beside a security residual redesigns and parks; it never ships.
            row=spec_defect(roles,'spec-security','scope-security',False,
                            ['REVIEW-RESIDUAL-SPEC-SECURITY-REDESIGN']*5
                            +['REVIEW-RESIDUAL-SPEC-SECURITY-EXHAUSTED'],'awaiting_operator',5)
            assert all(r['inputs']['has_security_residual'] is True for r in rulings(row)),rulings(row)
            assert not any(r.get('next')=='ship' for r in rulings(row)),rulings(row)
    dump(out/'receipt.json',dict(engine_sha256=digest,providers_called=False,
        limitations=['Controlled protocol participants do not prove live-provider compatibility.',
                     'Return destinations are terminal in dispatch fixtures, except the spec-defect cases\' redesign stand-in for design, whose controlled check returns straight to verify; full policy traces require the core evaluator.'],rows=rows))


if __name__=='__main__':
    main()
