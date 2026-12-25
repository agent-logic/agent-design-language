#!/usr/bin/env python3
"""PVF docs_only: deterministic, low-resource local findings/disposition contract.

Engineering documentary proof only, not external/product/release acceptance.
--self-test rejects lost findings/criteria, invented mapping and false completion.
"""
import argparse
import copy
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'docs/milestones/v0.93.2'
EXPECTED = {'R1303-01': 'accepted_review_finding', 'R1303-02': 'accepted_review_finding',
            'X1303-01': 'ci_dependency_correction', 'X1305-01': 'provenance_correction',
            'X1306-01': 'preproof_validator_correction'}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def check(data):
    require(data['schema'] == 'adl.v0932.closeout_findings.v1' and data['issue'] == 1308, 'identity')
    require(data['input_revision'] == 'a1ecacc77a136c4ba2555f05ff5e181f33f85e35', 'input revision')
    for flag in ['external_review_performed', 'external_review_passed', 'internal_review_substituted',
                 'product_qualified', 'product_launched', 'all_product_work_complete',
                 'all_tail_work_complete', 'release_approved', 'milestone_ready_for_closure', 'milestone_closed']:
        require(data[flag] is False, 'false completion: ' + flag)
    require(data['stop_before_1309'] is False and data['stop_before_1312'] is True, 'next issue boundary')
    decision = data['operator_followup']
    require(decision == {'owner': 'Daniel', 'authorized_issues': [1309, 1310, 1311], 'stop_before_issue': 1312, 'old_issue_mutations_authorized': False, 'tag_release_or_milestone_closure_authorized': False}, 'operator boundary')
    deferred = data['non_error_deferrals']
    require(len(deferred) == 3 and {r['id'] for r in deferred} == {'external-review', 'product-successor-mapping', 'adr-revisit'} and all(r['owner'] == 'Daniel' and r['state'] == 'deferred_not_error' and r['reason'] and r['completion_claimed'] is False for r in deferred), 'non-error deferrals')
    rows = data['findings']
    require(len(rows) == 5 and {r['id'] for r in rows} == set(EXPECTED), 'missing or duplicate finding')
    reviews = {r['id']: r for r in data['review_sources']}
    require(len(data['review_sources']) == len(reviews) == 7 and set(reviews) == {
            '1303-final', '1303-comparison', '1304-source', '1304-comparison',
            '1305-source', '1306-source', '1307-source'}, 'published review source denominator')
    historical = data['historical_review_summary']
    require(set(historical) == {'id', 'kind', 'record_sha256', 'metadata_publicly_disclosed',
            'raw_record_retained', 'resolution_review_id'} and historical['id'] == '1303-initial-private'
            and historical['kind'] == 'private_historical_source_review'
            and historical['metadata_publicly_disclosed'] is False and historical['raw_record_retained'] is True
            and historical['resolution_review_id'] == '1303-final'
            and re.fullmatch('[0-9a-f]{64}', historical['record_sha256'])
            and data['review_judgments_total'] == len(reviews) + 1 == 8, 'historical private review boundary')
    for review in reviews.values():
        require(review['kind'] == 'internal_source_or_comparison_review' and review['verdict'] == 'pass'
                and bool(review['reviewer']) and re.fullmatch('[0-9a-f]{40}', review['reviewed_revision'])
                and re.fullmatch('[0-9a-f]{64}', review['sha256']), 'review attribution')
    for row in rows:
        require(row['kind'] == EXPECTED[row['id']] and row['state'] == 'resolved'
                and row['owner_repository'] == 'agent-logic/agent-design-language'
                and all(row[k].strip() for k in ['requirement', 'problem', 'remediation'])
                and re.fullmatch('[0-9a-f]{40}', row['resolved_revision'])
                and bool(row['evidence']) and set(row['review_sources']).issubset(reviews), 'finding disposition')
        for evidence in row['evidence']:
            if evidence.startswith('https://github.com/agent-logic/'):
                continue
            path = (ROOT / evidence).resolve()
            require(path.is_relative_to(ROOT) and path.is_file(), 'missing remediation evidence')
    require(data['counts'] == {'accepted_review_findings': 2, 'execution_corrections': 3,
            'resolved': 5, 'unresolved_blocking_accepted_engineering_findings': 0}, 'scope denominator')
    require(data['internal_assessment']['actionable_findings'] == [], 'unresolved accepted assessment finding')
    states = data['native_predecessor_observations']
    require(len(states) == 5 and {r['issue'] for r in states} == set(range(1303, 1308))
            and all(r['phase'] == 'merged' and r['pending'] is None for r in states), 'predecessor uncertainty')
    ledger = json.loads((BASE / 'evidence/1303-engineering-ledger.json').read_text())
    originals = {r['issue']: r for r in ledger['carryover']}
    carry = data['carryover']
    require(len(carry) == 3 and {c['issue'] for c in carry} == set(originals), 'lost carryover')
    for row in carry:
        original = originals[row['issue']]
        require(row['source_issue'] == row['current_backlog_handle'] == original['url']
                and row['source_body_sha256'] == original['source_body_sha256']
                and row['requirements_sha256'] == original['requirements_sha256']
                and row['state'] == 'carried_unqualified' and row['observed_state'] == 'OPEN'
                and row['owner_repository'] == 'agent-logic/codefriend-lite'
                and row['destination_issue'] is None and row['mapping_status'] == 'pending_owner_acceptance'
                and row['adoption_claimed'] is False and row['criteria_waived'] is False, 'carryover drift')
    require(data['owner_mapping_observation']['accepted_successor_mapping_claimed'] is False, 'invented adoption')
    residual = {r['id']: r for r in data['residual_obligations']}
    require(len(data['residual_obligations']) == len(residual) == 5 and set(residual) == {
            'external-review', 'product-carryover', 'adr-revisit', 'later-tail', 'release-assets-and-ceremony'}, 'lost residual obligation')
    for row in residual.values():
        require(bool(row['owner']) and bool(row['owner_repository']) and bool(row['reason'])
                and bool(row['existing_handle']) and row['completion_claimed'] is False, 'ownerless or completed residual')
    external = residual['external-review']
    require(external['state'] == 'approved_deferral_not_passed' and external['owner'] == 'Daniel'
            and external['reconsider_in'] == 'v0.93.3', 'external deferral')
    require(residual['later-tail']['existing_issue_numbers'] == list(range(1309, 1314))
            and residual['later-tail']['state'] == 'pending_separate_gates', 'unexecuted later gates')
    require(not re.search(r'/Users/|/Volumes/|/private/|gh[pousr]_[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16}', json.dumps(data)), 'private evidence')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    data = json.loads((BASE / 'evidence/1308-findings-register.json').read_text())
    check(data)
    document = BASE / 'FINDINGS_AND_CARRYOVER_1308.md'
    text = document.read_text()
    normalized = ' '.join(text.lower().split())
    for boundary in ['internal review is not a replacement', 'codefriend is not qualified or launched',
                     'pending owner acceptance', 'stop before 1312']:
        require(boundary in normalized, 'missing scope boundary')
    require(not re.search(r'/Users/|/Volumes/|/private/', text), 'private document')
    links = 0
    for target in re.findall(r'\]\(([^)]+)\)', text):
        if target.startswith(('http://', 'https://', '#')):
            continue
        path = (document.parent / target.split('#')[0]).resolve()
        require(path.is_relative_to(ROOT) and path.is_file(), 'broken local link')
        links += 1
    refused = 0
    if args.self_test:
        mutations = [lambda d: d['non_error_deferrals'][0].update(owner=''),
                     lambda d: d['operator_followup'].update(old_issue_mutations_authorized=True),
                     lambda d: d['findings'].pop(),
                     lambda d: d['findings'][0].update(state='unresolved'),
                     lambda d: d['findings'][1].update(requirement=''),
                     lambda d: d['carryover'][0].update(requirements_sha256='0' * 64),
                     lambda d: d['carryover'][1].update(destination_issue=999),
                     lambda d: d['residual_obligations'][0].update(owner=''),
                     lambda d: d.update(external_review_passed=True),
                     lambda d: d['residual_obligations'][0].update(state='passed'),
                     lambda d: d['residual_obligations'].pop(),
                     lambda d: d.update(all_tail_work_complete=True),
                     lambda d: d.update(scope='/Users/private/evidence'),
                     lambda d: d['review_sources'][0].update(verdict='needs_followup'),
                     lambda d: d['historical_review_summary'].update(reviewed_revision='0' * 40)]
        for mutate in mutations:
            changed = copy.deepcopy(data)
            mutate(changed)
            try:
                check(changed)
            except ValueError:
                refused += 1
            else:
                raise ValueError('false disposition control admitted')
    print(f'v0932 findings checks PASS: 5 resolved rows, 3 carryovers, {links} links, {refused} adverse controls; no product/release acceptance')


if __name__ == '__main__':
    main()
