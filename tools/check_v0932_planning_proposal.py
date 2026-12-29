#!/usr/bin/env python3
"""PVF planning_contract/docs_only: local deterministic low-resource proposal proof.
No old tracker mutation, applied replacement or product acceptance is a PASS.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import re
ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'docs/milestones/v0.93.2'
EXPECTED_BODIES = {1302: '4cb2fec30bedc8c56e2ffb062d5a8a611113937524da1cbb623e27112a0d28eb', 1313: 'a085bb0c165b2dae92c6cfaf539a48d82fd522095bcd457636e703f1cec4ba12', 1403: '253ba9fbc631f243d32565cd323560b7941e104dd26ebe63ad86a272df13fcb2', 1405: '130f4d9fdabc3b4cd5e6ac6fb92edce5f30d91f98f3153b5d592fc3c095251ad', 1416: '326f412f6c174322585cbe330b46ce705b44706eabcb5c663e3a890350567ba2', 1439: '425ec771ee05d641e1c1c18a24ef0f5c036ff137eec076291fb528359cdb5e28'}


def require(ok, why):
    if not ok:
        raise ValueError(why)


def check(d):
    require(d['schema'] == 'adl.v0932.planning_replacement_proposal.v1' and d['issue'] == 1310, 'identity')
    require(d['predecessor'] == {'issue': 1309, 'pr': 1447, 'head': 'f5640d3dcb1cb1e62948068397f39301b3e689d6', 'merge': '7dd681f90938904df1aa9eb686fb11178113cb01', 'state': 'merged', 'pending': None}, 'predecessor acceptance')
    require(d['decision_owner'] == 'Daniel' and d['stop_before_issue'] == 1312, 'operator boundary')
    for k in ['old_issues_changed', 'old_issues_closed', 'historical_plans_edited', 'replacement_applied', 'new_milestones_created', 'future_activation_authorized', 'criteria_waived', 'product_qualified', 'product_launched', 'release_approved', 'milestone_closed']:
        require(d[k] is False, 'false effect or acceptance: ' + k)
    require(d['handoff_reference'] == 'docs/milestones/v0.93.2/evidence/1309-owner-handoff.json' and hashlib.sha256((ROOT / d['handoff_reference']).read_bytes()).hexdigest() == d['handoff_sha256'], 'handoff drift')
    rows = d['old_planning_records']
    require(len(rows) == 6 and {r['issue'] for r in rows} == set(EXPECTED_BODIES), 'old record coverage')
    for r in rows:
        require(r['body_sha256'] == EXPECTED_BODIES[r['issue']] and r['url'] == f"https://github.com/agent-logic/agent-design-language/issues/{r['issue']}" and r['state'] == ('open' if r['issue'] == 1313 else 'closed'), 'old record identity')
        require(r['decision_owner'] == 'Daniel' and r['proposal_status'] == 'pending_owner_decision' and r['replacement_applied'] is False and r['old_issue_write_performed'] is False and all(r[k].strip() for k in ['would_replace', 'proposed_replacement', 'preserve']), 'applied or lost proposal')
    handoff = json.loads((ROOT / d['handoff_reference']).read_text())
    expected = {r['path'] for r in handoff['source_files']} | {'docs/milestones/v0.93.2/SPRINT_v0.93.2.md', 'docs/milestones/v0.93.2/EXECUTION_PLAN_v0.93.2.json', 'docs/milestones/v0.93.2/WP_EXECUTION_SPECIFICATIONS_v0.93.2.yaml', 'docs/milestones/v0.93.3/REALLOCATION_1416.json'}
    files = d['source_files']
    require(len(files) == len(expected) == 16 and {r['path'] for r in files} == expected, 'source coverage')
    for r in files:
        p = (ROOT / r['path']).resolve()
        require(p.is_relative_to(ROOT) and p.is_file() and hashlib.sha256(p.read_bytes()).hexdigest() == r['sha256'], 'historical source drift')
    require(not re.search(r'/Users/|/Volumes/|/private/|gh[pousr]_[A-Za-z0-9]{20,}', json.dumps(d)), 'private evidence')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    d = json.loads((BASE / 'evidence/1310-planning-replacement-proposal.json').read_text())
    check(d)
    doc = BASE / 'PLANNING_REPLACEMENT_PROPOSAL_1310.md'
    text = doc.read_text()
    normal = ' '.join(text.lower().split())
    for s in ['proposal only', 'no old issue is changed or closed', 'pending daniel', 'codefriend is not qualified or launched', 'stop before #1312', 'internal review is not an external-review replacement']:
        require(s in normal, 'document boundary')
    require(not re.search(r'/Users/|/Volumes/|/private/', text), 'private document')
    links = 0
    for target in re.findall(r'\]\(([^)]+)\)', text):
        if target.startswith(('http:', 'https:', '#')):
            continue
        p = (doc.parent / target.split('#')[0]).resolve()
        require(p.is_relative_to(ROOT) and p.is_file(), 'broken link')
        links += 1
    refused = 0
    if args.self_test:
        for mutate in [lambda d: d['old_planning_records'].pop(), lambda d: d['predecessor'].update(state='open'), lambda d: d['old_planning_records'][0].update(replacement_applied=True), lambda d: d.update(old_issues_closed=True), lambda d: d.update(historical_plans_edited=True), lambda d: d['source_files'][0].update(sha256='0' * 64), lambda d: d['old_planning_records'][1].update(body_sha256='0' * 64), lambda d: d['old_planning_records'][1].update(state='closed'), lambda d: d.update(criteria_waived=True), lambda d: d.update(product_qualified=True), lambda d: d.update(scope='/Users/private')]:
            changed = copy.deepcopy(d)
            mutate(changed)
            try:
                check(changed)
            except ValueError:
                refused += 1
            else:
                raise ValueError('false proposal control admitted')
    print(f'v0932 planning proposal checks PASS: 6 old records, 16 source pins, {links} links, {refused} adverse controls; proposed only/no old issue mutation')


if __name__ == '__main__':
    main()
