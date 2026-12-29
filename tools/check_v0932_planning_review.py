#!/usr/bin/env python3
"""PVF planning_contract/docs_only; deterministic low-resource local text/hash proof.
Role: engineering planning-report gate, not installed/product release acceptance.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import re
ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'docs/milestones/v0.93.2'
ASSESSMENT_SHA256 = 'eb0fbbf1b58f95deab87c247eb4f018fab84e1b7ce82b922c6f7b384e6b562a4'
EXPECTED_INPUTS = [(1309, 1447, 'f5640d3dcb1cb1e62948068397f39301b3e689d6', '7dd681f90938904df1aa9eb686fb11178113cb01', 7, 51844350407), (1310, 1448, '448dfb24c44fa51393d5b7d50223b368154be7cb', '34c19fa72d679624d215d8e11026d3432e4cc6e3', 8, 51846590609)]


def require(ok, why):
    if not ok:
        raise ValueError(why)


def check(d):
    require(d['schema'] == 'adl.v0932.independent_planning_review.v1' and d['issue'] == 1311 and d['review_kind'] == 'independent_internal_planning', 'assessment identity')
    require(d['reviewer'] == 'codex/planning_assessment_1311' and d['input_revision'] == '34c19fa72d679624d215d8e11026d3432e4cc6e3' and d['verdict'] == 'pass' and d['findings'] == [], 'review scope/result')
    require(d['inputs'] == [{'issue': n, 'pull_request': pr, 'head': head, 'merge': merge, 'state': 'accepted', 'proof_validators': v, 'ci_run': run, 'actual_ci_jobs': 8, 'observed_checks_including_codecov': 9} for n, pr, head, merge, v, run in EXPECTED_INPUTS], 'predecessor acceptance')
    require(d['counts'] == {'historical_identities': 38, 'product_carryovers': 3, 'latest_routing_entries': 38, 'old_planning_records': 6, 'retained_source_pins': 16, 'reviewed_source_files': 23, 'assertions': 12, 'new_installed_scenarios_executed': 0}, 'scope denominator')
    for k in ['assessment_source_mutations_performed', 'external_review_performed', 'external_review_passed', 'internal_review_substituted', 'product_qualified', 'product_launched', 'future_activation_authorized', 'old_issue_mutations_performed', 'release_approved', 'milestone_closed']:
        require(d[k] is False, 'false acceptance or mutation: ' + k)
    require(d['stop_before_issue'] == 1312 and d['detailed_milestone_selection'] == {'owner': 'Daniel', 'state': 'deferred_until_engineering_closeout'}, 'approval boundary')
    prior = json.loads((BASE / 'evidence/1308-findings-register.json').read_text())
    require(d['non_error_deferrals'] == prior['non_error_deferrals'], 'lost Daniel deferral')
    rows = d['source_files']
    require(len(rows) == len({r['path'] for r in rows}) == 23, 'source coverage')
    for r in rows:
        p = (ROOT / r['path']).resolve()
        require(p.is_relative_to(ROOT) and p.is_file() and hashlib.sha256(p.read_bytes()).hexdigest() == r['sha256'], 'source drift')
    assertions = d['assertions']
    require(len(assertions) == 12 and {r['id'] for r in assertions} == {f'P{n:02}' for n in range(1, 13)}, 'assertion coverage')
    for r in assertions:
        require(r['result'] == 'pass' and bool(r['requirement']) and bool(r['observation']) and bool(r['evidence']), 'assertion result')
        for ref in r['evidence']:
            if ref.startswith('https://github.com/agent-logic/'):
                continue
            p = (ROOT / ref).resolve()
            require(p.is_relative_to(ROOT) and p.is_file(), 'missing review evidence')
    digests = d['retained_evidence_digests']
    require(len(digests) == 10 and len({(r['issue'], r['kind']) for r in digests}) == 10 and all(re.fullmatch('[0-9a-f]{64}', r['sha256']) for r in digests), 'retained evidence')
    require(bool(d['review_limitations']) and not re.search(r'/Users/|/Volumes/|/private/|gh[pousr]_[A-Za-z0-9]{20,}', json.dumps(d)), 'private or unbounded review')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    raw = (BASE / 'evidence/1311-planning-review.json').read_bytes()
    require(hashlib.sha256(raw).hexdigest() == ASSESSMENT_SHA256, 'independent assessment copy drift')
    data = json.loads(raw)
    check(data)
    doc = BASE / 'PLANNING_REVIEW_1311.md'
    text = doc.read_text()
    normal = ' '.join(text.lower().split())
    for phrase in ['no actionable findings', 'internal review is not an external-review replacement', 'codefriend is not qualified or launched', 'stop before #1312', 'the assessment executed no new installed product scenario']:
        require(phrase in normal, 'missing review boundary')
    require(ASSESSMENT_SHA256 in text and 'draft: independent assessment record pending' not in normal, 'assessment correspondence')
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
        for mutate in [lambda d: d['inputs'][0].update(state='pending'), lambda d: d['counts'].update(assertions=11), lambda d: d['source_files'][0].update(sha256='0' * 64), lambda d: d['source_files'].pop(), lambda d: d['assertions'].pop(), lambda d: d['assertions'][0].update(result='fail'), lambda d: d['findings'].append({'state': 'unresolved'}), lambda d: d['non_error_deferrals'][0].update(owner=''), lambda d: d.update(external_review_passed=True), lambda d: d.update(product_launched=True), lambda d: d.update(old_issue_mutations_performed=True), lambda d: d.update(scope='/Users/private')]:
            changed = copy.deepcopy(data)
            mutate(changed)
            try:
                check(changed)
            except ValueError:
                refused += 1
            else:
                raise ValueError('false review control admitted')
    print(f'v0932 planning review checks PASS: 12 assertions, 23 source pins, {links} links, {refused} adverse controls; internal planning only')


if __name__ == '__main__':
    main()
