#!/usr/bin/env python3
"""PVF docs_only: deterministic local deferral-record proof; low CPU and local I/O.

Engineering documentation gate, not external review or product/release acceptance.
--self-test rejects false completion, substitution and lost original obligations.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'docs/milestones/v0.93.2'


def require(ok, message):
    if not ok:
        raise ValueError(message)


def check(data):
    require(data['schema'] == 'adl.v0932.external_review_deferral.v1' and data['issue'] == 1307, 'identity')
    require(data['source_issue'] == 'https://github.com/agent-logic/agent-design-language/issues/1307', 'original issue')
    require(data['status'] == 'deferred' and data['owner'] == 'Daniel'
            and data['reconsider_in'] == 'v0.93.3', 'operator disposition')
    for flag in ['external_review_performed', 'external_review_passed', 'internal_review_substituted',
                 'product_qualified', 'product_launched', 'release_approved', 'milestone_closed']:
        require(data[flag] is False, 'false acceptance: ' + flag)
    require(data['external_reviewer'] is None and data['external_review_output'] is None
            and data['destination_issue'] is None and data['documentation_disposition_only'] is True
            and data['original_criteria_preserved'] is True, 'unperformed review boundary')
    predecessor = data['predecessor']
    require(predecessor == {'issue': 1306, 'pull_request': 1444,
            'reviewed_head': 'd6f02ba98107a640901ec4ab982ddbce2f5d9a6e',
            'merge_commit': '7cef743cc4aea759882beced45e9e1e6926aecd5',
            'accepted': True, 'CI_run': 51710729899, 'CI_jobs_passed': 8}, 'predecessor acceptance')
    require(data['source_body_sha256'] == '1669726541199bebd1094bc45565d5380ed8767e1b9b9a07ac37673c3bda020b', 'original body identity')
    digest = hashlib.sha256(json.dumps(data['original_obligation'], sort_keys=True,
                                      separators=(',', ':')).encode()).hexdigest()
    require(digest == data['original_sections_sha256']
            == '4248632704ec29726b1b4725b78364510aec25d8d8d410956879579b918c441d', 'altered original criteria')
    require(not re.search(r'/Users/|/Volumes/|/private/|gh[pousr]_[A-Za-z0-9]{20,}', json.dumps(data)), 'private evidence')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    data = json.loads((BASE / 'evidence/1307-external-review-deferral.json').read_text())
    check(data)
    document = BASE / 'EXTERNAL_REVIEW_DEFERRAL_1307.md'
    text = document.read_text()
    normalized = ' '.join(text.lower().split())
    for boundary in ['internal review is not a replacement', 'closing 1307 completes this approved',
                     'stop before 1308', 'codefriend is not qualified or launched']:
        require(boundary in normalized, 'missing documentary boundary')
    for field in ['required_outcome', 'acceptance_criteria', 'required_negative_cases']:
        require(data['original_obligation'][field] in text, 'original criteria not rendered')
    require(not re.search(r'/Users/|/Volumes/|/private/', text), 'private document')
    links = 0
    for target in re.findall(r'\]\(([^)]+)\)', text):
        if target.startswith(('http://', 'https://', '#')):
            continue
        p = (document.parent / target.split('#')[0]).resolve()
        require(p.is_relative_to(ROOT) and p.is_file(), 'missing local evidence')
        links += 1
    refused = 0
    if args.self_test:
        for mutate in [lambda d: d.update(status='passed'),
                       lambda d: d.update(external_review_performed=True),
                       lambda d: d.update(external_review_passed=True),
                       lambda d: d.update(internal_review_substituted=True),
                       lambda d: d.update(owner=''),
                       lambda d: d.update(reconsider_in=None),
                       lambda d: d['predecessor'].update(accepted=False),
                       lambda d: d['original_obligation'].update(acceptance_criteria='waived'),
                       lambda d: d.update(approved_scope='/Users/private/source')]:
            changed = copy.deepcopy(data)
            mutate(changed)
            try:
                check(changed)
            except ValueError:
                refused += 1
            else:
                raise ValueError('false deferral/completion control admitted')
    print(f'v0932 external deferral checks PASS: original obligation retained, {links} links, {refused} adverse controls; review deferred/not passed')


if __name__ == '__main__':
    main()
