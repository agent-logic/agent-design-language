#!/usr/bin/env python3
"""PVF planning_contract/docs_only; deterministic local contract, low CPU/files only.
Engineering handoff release gate; no installed/product acceptance claim.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import re
ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'docs/milestones/v0.93.2'


def require(ok, why):
    if not ok:
        raise ValueError(why)


def check(d):
    require(d['schema'] == 'adl.v0932.owner_handoff.v1' and d['issue'] == 1309, 'identity')
    require(d['input_revision'] == d['predecessor']['merge'] == '1835721d96b962a166fa8af4084e21bfdf254132', 'predecessor revision')
    require(d['predecessor'] == {'issue': 1308, 'pr': 1446, 'head': 'd76465af76bb01988c68bedbbef17625889c8fa3', 'merge': '1835721d96b962a166fa8af4084e21bfdf254132', 'state': 'merged', 'pending': None}, 'missing predecessor acceptance')
    require(d['decision_owner'] == 'Daniel' and d['next_milestone_selection'] == 'deferred_until_engineering_closeout' and d['stop_before_issue'] == 1312, 'decision boundary')
    for k in ['new_owner_issues_created', 'destination_adoption_claimed', 'future_milestone_activated', 'product_qualified', 'product_launched', 'old_issue_mutations_performed', 'release_approved', 'milestone_closed']:
        require(d[k] is False, 'false completion: ' + k)
    files = d['source_files']
    require(len(files) == 12 and len({r['path'] for r in files}) == 12, 'source denominator')
    for r in files:
        p = (ROOT / r['path']).resolve()
        require(p.is_relative_to(ROOT) and p.is_file() and hashlib.sha256(p.read_bytes()).hexdigest() == r['sha256'] and p.stat().st_size == r['bytes'], 'source drift')
    ledger = json.loads((BASE / 'evidence/1303-engineering-ledger.json').read_text())
    expected = [{'identity': r['id'], 'original_source': r['source_issue'], 'original_owner': r['repository'], 'retained_disposition': r['disposition'], 'requirements_reference': 'docs/milestones/v0.93.2/evidence/1303-engineering-ledger.json'} for r in ledger['rows']]
    require(d['retained_current_identities'] == expected and len(expected) == 38, 'identity or disposition lost')
    carry = [{'issue': r['issue'], 'source': r['url'], 'source_body_sha256': r['source_body_sha256'], 'requirements_sha256': r['requirements_sha256'], 'destination_repository': 'agent-logic/codefriend-lite', 'destination_issue': None, 'adoption': 'pending_Daniel_decision', 'criteria_waived': False} for r in ledger['carryover']]
    require(d['product_carryover'] == carry, 'original criteria or adoption drift')
    future = json.loads((ROOT / 'docs/milestones/v0.93.3/EXECUTION_PLAN_v0.93.3.json').read_text())
    require(d['latest_route_source'] == 'docs/milestones/v0.93.3/REORGANIZATION_1439.md', 'obsolete owner route')
    require(d['latest_future_routes'] == [{'identity': r['id'], 'delivery': r['delivery'], 'requirements_reference': 'docs/milestones/v0.93.3/EXECUTION_PLAN_v0.93.3.json'} for r in future['work_packages']], 'latest route drift')
    require(not re.search(r'/Users/|/Volumes/|/private/|gh[pousr]_[A-Za-z0-9]{20,}', json.dumps(d)), 'private evidence')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    data = json.loads((BASE / 'evidence/1309-owner-handoff.json').read_text())
    check(data)
    doc = BASE / 'REPOSITORY_HANDOFF_1309.md'
    text = doc.read_text()
    normalized = ' '.join(text.lower().split())
    for phrase in ['codefriend is not qualified or launched', 'deferred to daniel until engineering closeout', 'stop before #1312', 'must not mutate old issues', 'under-900-second']:
        require(phrase in normalized, 'document boundary')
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
        for mutate in [lambda d: d['retained_current_identities'].pop(), lambda d: d['predecessor'].update(state='open'), lambda d: d['predecessor'].update(pending={}), lambda d: d['source_files'][0].update(sha256='0' * 64), lambda d: d['product_carryover'][0].update(destination_issue=1), lambda d: d['latest_future_routes'][1]['delivery'].update(repository='agent-logic/agent-logic-runtime'), lambda d: d.update(future_milestone_activated=True), lambda d: d.update(old_issue_mutations_performed=True), lambda d: d.update(decision_owner=''), lambda d: d.update(scope='/Users/private')]:
            changed = copy.deepcopy(data)
            mutate(changed)
            try:
                check(changed)
            except ValueError:
                refused += 1
            else:
                raise ValueError('invalid handoff admitted')
    print(f'v0932 handoff checks PASS: 38 retained identities, 3 carryovers, 38 latest routes, 12 source pins, {links} links, {refused} adverse controls; no activation')


if __name__ == '__main__':
    main()
