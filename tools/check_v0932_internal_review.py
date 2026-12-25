#!/usr/bin/env python3
"""PVF docs_only; deterministic low-resource local internal-review record gate.

Checks documentary correspondence and refusal controls, not external review,
product qualification or release acceptance. No network or provider execution.
"""
import argparse
import collections
import copy
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'docs/milestones/v0.93.2'


def require(ok, message):
    if not ok:
        raise ValueError(message)


def check(data):
    require(data['schema'] == 'adl.v0932.internal_review_summary.v1' and data['issue'] == 1306, 'identity')
    require(data['input_revision'] == 'fc2a7dc59459fb3822f6a11dd84d60a66b24b6d8', 'input revision')
    require(data['decision'] == 'pass_for_ADL_engineering_scope_with_explicit_deferrals'
            and data['reviewer'] != data['implementer'] and bool(data['reviewer'])
            and data['actionable_findings'] == [], 'actual independent decision')
    require(data['assessment_record_sha256'] == '6698e24ad24c69ddfb0d405b25a7fce5f2aa919c9a016289a270d37d801c4971', 'original assessment')
    for flag in ['external_review_passed', 'internal_replaces_external', 'product_qualified',
                 'product_launched', 'release_approved', 'milestone_closed', 'assessment_source_mutations_performed']:
        require(data[flag] is False, 'unsupported acceptance: ' + flag)
    ledger = json.loads((BASE / 'evidence/1303-engineering-ledger.json').read_text())
    identities = {row['id']: row for row in ledger['rows']}
    rows = data['identity_dispositions']
    require(len(rows) == data['identity_count'] == 38 and {r['id'] for r in rows} == set(identities), 'identity denominator')
    require(dict(collections.Counter(r['disposition'] for r in rows)) == data['counts']
            == {'retained_source': 25, 'carried_product': 3, 'pending_tail': 10}, 'dated disposition count')
    for row in rows:
        require(row['source_issue'] == identities[row['id']]['source_issue']
                and row['disposition'] == identities[row['id']]['disposition']
                and row['acceptance_preserved'] is True and row['adverse_cases_preserved'] is True, 'lost original obligation')
    assertions = data['assertions']
    require(len(assertions) == 14 and len({a['id'] for a in assertions}) == 14, 'assertion denominator')
    for assertion in assertions:
        require(assertion['status'] == ('deferred' if assertion['id'] == 'external_review' else 'pass')
                and bool(assertion['evidence']), 'assertion disposition')
    carry = data['carryover_checks']
    require(len(carry) == 3 and {c['issue'] for c in carry} == {92, 172, 291}, 'carryover identity')
    originals = {c['issue']: c for c in ledger['carryover']}
    for item in carry:
        require(item['requirements_sha256'] == originals[item['issue']]['requirements_sha256']
                and item['destination_issue'] is None and item['status'] == 'carryover_unqualified', 'carryover claim')
    external = next(r for r in data['residual_obligations'] if r['id'] == 'external-review')
    require(external['status'] == 'deferred_not_passed' and external['owner'] == 'Daniel'
            and external['reconsider_in'] == 'v0.93.3', 'external obligation')
    require(not re.search(r'/Users/|/Volumes/|/private/|gh[pousr]_[A-Za-z0-9]{20,}', json.dumps(data)), 'private evidence')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    data = json.loads((BASE / 'evidence/1306-internal-review.json').read_text())
    check(data)
    document = BASE / 'INTERNAL_REVIEW_1306.md'
    text = document.read_text()
    links = 0
    require('internal review is not a replacement' in ' '.join(text.lower().split()), 'external boundary')
    require(not re.search(r'/Users/|/Volumes/|/private/', text), 'private paths')
    for target in re.findall(r'\]\(([^)]+)\)', text):
        if target.startswith(('http://', 'https://', '#')):
            continue
        p = (document.parent / target.split('#')[0]).resolve()
        require(p.is_relative_to(ROOT) and p.is_file(), 'missing local evidence')
        links += 1
    refused = 0
    if args.self_test:
        for mutate in [lambda d: d['identity_dispositions'].pop(),
                       lambda d: d.update(external_review_passed=True),
                       lambda d: d.update(internal_replaces_external=True),
                       lambda d: d.update(product_qualified=True),
                       lambda d: d['carryover_checks'].pop(),
                       lambda d: d.update(milestone_closed=True)]:
            changed = copy.deepcopy(data)
            mutate(changed)
            try:
                check(changed)
            except ValueError:
                refused += 1
            else:
                raise ValueError('false acceptance control admitted')
    print(f'v0932 internal review checks PASS: 38 identities, 14 assertions, {links} links, {refused} adverse controls; external review deferred')


if __name__ == '__main__':
    main()
