#!/usr/bin/env python3
"""PVF docs_only: deterministic engineering-manifest/link contract, low CPU/local I/O.

Local engineering proof gate; not a product/installed/release acceptance gate.
--self-test checks malformed provenance and false approval/deferral claims.
"""
import argparse
import copy
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'docs/milestones/v0.93.2'
DOCS = ['PUBLICATION_FINALIZATION_1305.md', 'RELEASE_NOTES_v0.93.2.md',
        'RELEASE_PLAN_v0.93.2.md', 'STATUS_v0.93.2.md']


def require(ok, message):
    if not ok:
        raise ValueError(message)


def check(data):
    require(data['schema'] == 'adl.v0932.engineering_publication_manifest.v1'
            and data['issue'] == 1305 and data['milestone'] == 'v0.93.2', 'identity')
    for flag in ['product_qualified', 'product_launched', 'release_approved',
                 'release_published', 'tag_created', 'milestone_closed']:
        require(data[flag] is False, 'unsupported approval: ' + flag)
    producer = data['producer']
    require(producer['repository'] == 'agent-logic/agent-design-language'
            and producer['conclusion'] == 'success' and producer['attempt'] == 1
            and producer['run'] == 51705701337, 'producer')
    require(producer['head'] == data['source']['documentation_revision']
            == '1b52c435499323a908541f01ee4585726df4584c', 'producer attribution')
    require(producer['tested_revision'] == '4750f0eb54760e2cc40928508b137c5eaa16d823'
            and producer['tested_tree'] == '296d1b0d645ba9ac29e3c34994f2dea04e51d34a'
            and producer['tested_parents'] == ['afc1f7e4868f4e0e3cd1cd8ae0bcfce73ed3a07b', producer['head']]
            and producer['accepted_merge_same_tree'] is True, 'tested comparison')
    require(data['source']['accepted_merge'] == '1e372a064d53f74afa70b92baec6707c0be166f4', 'predecessor merge')
    require(data['source']['engineering_revision'] == data['scenario_counts']['source_revision']
            == '1dd652deec47b60fed459d192898181eb99f298b', 'scenario source')
    require({k: data['scenario_counts'][k] for k in ['public_packages', 'consumer_cases',
            'uts_fixtures', 'canonical_cases', 'sandbox_negatives']} == {
            'public_packages': 5, 'consumer_cases': 8, 'uts_fixtures': 21,
            'canonical_cases': 23, 'sandbox_negatives': 5}, 'scenario denominator')
    require(data['external_review'] == {'status': 'deferred', 'owner': 'Daniel',
            'reconsider_in': 'v0.93.3', 'internal_replacement': False}, 'external deferral')
    expected = {17817700382: 'public-adl-coverage-51705701337-1',
                17817296947: 'transpiler-demo-ubuntu-latest',
                17816821999: 'transpiler-demo-macos-15',
                17815949607: 'public-adl-qualification-51705701337-1'}
    artifacts = data['artifacts']
    require(len(artifacts) == 4 and {a['id'] for a in artifacts} == set(expected), 'artifact denominator')
    for artifact in artifacts:
        require(artifact['name'] == expected[artifact['id']] and artifact['bytes'] > 0, 'artifact identity')
        require(re.fullmatch('[0-9a-f]{64}', artifact['sha256']) is not None, 'artifact digest')
        require(artifact['url'] == producer['url'] + '/artifacts/' + str(artifact['id']), 'artifact link')
        require(bool(artifact['expires_at']) and artifact['role'] == 'engineering CI evidence, not published release asset', 'artifact limits')
    require(not re.search(r'/Users/|/Volumes/|/private/|gh[pousr]_[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16}', json.dumps(data)), 'private data')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    data = json.loads((BASE / 'evidence/1305-publication-manifest.json').read_text())
    check(data)
    links = 0
    for name in DOCS:
        p = BASE / name
        text = p.read_text()
        require(not re.search(r'/Users/|/Volumes/|/private/|gh[pousr]_[A-Za-z0-9]{20,}', text), 'private document')
        for target in re.findall(r'\]\(([^)]+)\)', text):
            if target.startswith(('https://', 'http://', '#')):
                continue
            q = (p.parent / target.split('#')[0]).resolve()
            require(q.is_relative_to(ROOT) and q.is_file(), 'broken local link')
            links += 1
    packet = (BASE / DOCS[0]).read_text()
    for required in ['CodeFriend is not qualified or launched', 'External review is deferred',
                     'internal review is not a replacement', 'not a published release']:
        require(required in packet, 'missing claim boundary')
    refused = 0
    if args.self_test:
        mutations = [lambda d: d['artifacts'].pop(),
                     lambda d: d['artifacts'][0].update(sha256='invalid'),
                     lambda d: d['producer'].update(head='0' * 40),
                     lambda d: d.update(product_qualified=True),
                     lambda d: d.update(release_published=True),
                     lambda d: d['external_review'].update(status='passed'),
                     lambda d: d['scenario_counts'].update(consumer_cases=7),
                     lambda d: d.update(scope='/Users/private/source'),
                     lambda d: d['producer'].update(tested_revision='0' * 40)]
        for mutate in mutations:
            candidate = copy.deepcopy(data)
            mutate(candidate)
            try:
                check(candidate)
            except ValueError:
                refused += 1
            else:
                raise ValueError('adverse control accepted')
    print(f'v0932 publication checks PASS: 4 artifacts, {links} local links, {refused} adverse controls; no release/product acceptance')


if __name__ == '__main__':
    main()
