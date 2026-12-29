#!/usr/bin/env python3
"""PVF planning_contract/docs_only; deterministic, low CPU/local Git and files.

Release-record preparation gate. Historical proof is evaluated in complete,
fixed accepted snapshots; it does not qualify later plans or any product.
"""
import argparse
import copy
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[1]
BASE = 'docs/milestones/v0.93.2/'
HISTORY = [
    (1309, '7dd681f90938904df1aa9eb686fb11178113cb01',
     '1835721d96b962a166fa8af4084e21bfdf254132',
     '1309-owner-handoff.json', 'check_v0932_handoff.py'),
    (1310, '34c19fa72d679624d215d8e11026d3432e4cc6e3',
     '7dd681f90938904df1aa9eb686fb11178113cb01',
     '1310-planning-replacement-proposal.json', 'check_v0932_planning_proposal.py'),
    (1311, '74ce6368b7fdc8400f601554207ba4d0e54dd87f',
     '34c19fa72d679624d215d8e11026d3432e4cc6e3',
     '1311-planning-review.json', 'check_v0932_planning_review.py'),
]


def require(ok, why):
    if not ok:
        raise ValueError(why)


def git(*args):
    p = subprocess.run(['git', *args], cwd=ROOT, capture_output=True)
    require(p.returncode == 0, 'Git history unavailable')
    return p.stdout


def safe_path(value):
    p = PurePosixPath(value)
    require(bool(value) and not p.is_absolute() and '..' not in p.parts
            and str(p) == value and '\\' not in value and '\0' not in value,
            'unsafe historical path')
    return p


def revision(value, expected):
    require(re.fullmatch('[0-9a-f]{40}', value) and value == expected,
            'unexpected snapshot revision')
    require(git('cat-file', '-t', value).strip() == b'commit', 'not a commit')
    git('merge-base', '--is-ancestor', value, 'HEAD')


def blob(rev, path):
    safe_path(path)
    rows = git('ls-tree', '-z', rev, '--', path).split(b'\0')
    require(len(rows) == 2 and rows[-1] == b'', 'missing historical blob')
    meta, name = rows[0].split(b'\t', 1)
    mode, kind, oid = meta.split()
    require(mode in [b'100644', b'100755'] and kind == b'blob'
            and name.decode() == path, 'historical input is not a regular file')
    require(int(git('cat-file', '-s', oid.decode())) <= 8 * 1024 * 1024,
            'historical blob too large')
    return git('cat-file', 'blob', oid.decode())


def source_pins(data, rev):
    rows = data['source_files']
    require(len(rows) == len({r['path'] for r in rows}), 'duplicate source pin')
    for r in rows:
        raw = blob(rev, r['path'])
        require(hashlib.sha256(raw).hexdigest() == r['sha256'],
                'historical source digest mismatch')
        if 'bytes' in r:
            require(len(raw) == r['bytes'], 'historical source size mismatch')


def accepted_record(raw, expected):
    require(raw == expected, 'accepted record changed')


def historical_gate(accepted, script):
    # Run the original gate with every contextual read in the same complete
    # accepted tree, including its own report, predecessor ledger and routes.
    archive = git('archive', '--format=tar', accepted)
    require(len(archive) <= 128 * 1024 * 1024, 'snapshot archive too large')
    with tempfile.TemporaryDirectory(prefix='adl-v0932-history-') as temp:
        root = Path(temp)
        with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
            total = 0
            for member in tar:
                path = safe_path(member.name.rstrip('/'))
                if not member.isfile():
                    continue
                total += member.size
                require(total <= 128 * 1024 * 1024, 'expanded snapshot too large')
                target = root / path
                target.parent.mkdir(parents=True, exist_ok=True)
                with target.open('xb') as out:
                    out.write(tar.extractfile(member).read())
        p = subprocess.run([sys.executable, str(root / 'tools' / script),
                            '--self-test'], cwd=root, capture_output=True,
                           text=True, timeout=60)
        require(p.returncode == 0, 'accepted snapshot gate failed: ' + script)
        return p.stdout.strip()


def canonical_links(data, ledger):
    require(data['schema'] == 'adl.v0932.legacy_codefriend_link_resolution.v1'
            and data['issue'] == 1312, 'link resolution identity')
    require(data['archive_repository'] ==
            {'name': 'agent-logic/codefriend-archive', 'id': 1388432185},
            'wrong historical repository')
    require(data['replacement_repository'] ==
            {'name': 'agent-logic/codefriend', 'id': 1502526054,
             'former_name': 'agent-logic/codefriend-lite',
             'adoption_of_legacy_acceptance': 'deferred_to_Daniel'},
            'replacement is not legacy acceptance')
    require(data['website_repository'] ==
            {'name': 'agent-logic/codefriend.ai', 'id': 1251566536, 'renamed': False}
            and data['website_link'] ==
            'https://github.com/agent-logic/codefriend.ai/issues/21',
            'website identity changed')
    require(data['historical_evidence_json_unchanged'] is True
            and data['current_codefriend_issue_92_is_legacy_launch_issue'] is False
            and data['qualification_or_launch_inferred_from_closed_historical_issues'] is False,
            'false alias or historical acceptance')
    rows = data['verified_legacy_links']
    require(len(rows) == 17 and {r['issue'] for r in rows} ==
            {45, 46, 92, 128, 129, 139, 161, 162, 165, 166, 167, 168,
             169, 170, 171, 172, 291}, 'legacy link denominator')
    for row in rows:
        n = row['issue']
        require(row['original_url'] == f'https://github.com/agent-logic/codefriend/issues/{n}'
                and row['canonical_url'] ==
                f'https://github.com/agent-logic/codefriend-archive/issues/{n}'
                and bool(row['title']) and row['observed_state'] in ['OPEN', 'CLOSED'],
                'wrong canonical issue')
    carry = data['carryovers']
    require([r['issue'] for r in carry] == [92, 172, 291], 'lost canonical carryover')
    for row, original in zip(carry, ledger['carryover']):
        require(row['repository'] == 'agent-logic/codefriend-archive'
                and row['repository_id'] == 1388432185
                and row['canonical_url'] ==
                f"https://github.com/agent-logic/codefriend-archive/issues/{row['issue']}"
                and row['observed_state'] == 'OPEN'
                and row['title'] == original['title']
                and row['source_body_sha256'] == original['source_body_sha256']
                and row['requirements_sha256'] == original['requirements_sha256']
                and row['criteria_changed'] is False
                and row['product_qualified'] is False
                and row['product_launched'] is False, 'legacy carryover changed')


def current_record():
    docs = [ROOT / 'docs/releases/milestones/v0.93.2.md',
            ROOT / BASE / 'CLOSEOUT_APPROVAL_1312.md']
    for doc in docs:
        text = doc.read_text()
        require(not re.search(r'/Users/|/Volumes/|/private/|gh[pousr]_[A-Za-z0-9]{20,}', text),
                'private release material')
        for link in re.findall(r'\]\(([^)]+)\)', text):
            if link.startswith(('https:', '#')):
                continue
            target = (doc.parent / link.split('#')[0]).resolve()
            require(target.is_relative_to(ROOT) and target.is_file(), 'missing release link')
    record = docs[0].read_text()
    for phrase in ['undeployed engineering milestone',
                   'CodeFriend #92 was not launched or qualified and remains OPEN',
                   'External review is deferred to Daniel',
                   'ADR revisits are deferred to Daniel',
                   'not accepted by changing product names',
                   'Proposed decisions remain Proposed']:
        require(phrase in record, 'missing engineering boundary')
    ledger = json.loads((ROOT / BASE / 'evidence/1303-engineering-ledger.json').read_text())
    require(ledger['product_qualified'] is False and ledger['product_launched'] is False,
            'false product acceptance')
    require([r['issue'] for r in ledger['carryover']] == [92, 172, 291],
            'carryover identity loss')
    for row in ledger['carryover']:
        require(hashlib.sha256(row['requirements'].encode()).hexdigest()
                == row['requirements_sha256'], 'carryover criteria changed')
    links = json.loads((ROOT / BASE / 'evidence/1312-codefriend-link-resolution.json').read_text())
    canonical_links(links, ledger)
    for doc in docs:
        require('https://github.com/agent-logic/codefriend-archive/issues/92'
                in doc.read_text(), 'missing canonical launch issue')
        require('https://github.com/agent-logic/codefriend/issues/' not in doc.read_text(),
                'reused product repository URL')
    return links, ledger


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    total = 0
    first = None
    for issue, accepted, input_rev, name, script in HISTORY:
        revision(accepted, accepted)
        revision(input_rev, input_rev)
        path = BASE + 'evidence/' + name
        raw = (ROOT / path).read_bytes()
        accepted_record(raw, blob(accepted, path))
        data = json.loads(raw)
        source_pins(data, input_rev)
        total += len(data['source_files'])
        print(f'#{issue} historical evidence only at {accepted}: '
              + historical_gate(accepted, script))
        if first is None:
            first = (data, input_rev, raw)
    require(total == 51, 'historical denominator')
    links, ledger = current_record()
    refused = 0
    if args.self_test:
        data, rev, raw = first
        wrong_hash = copy.deepcopy(data)
        wrong_hash['source_files'][0]['sha256'] = '0' * 64
        missing = copy.deepcopy(data)
        missing['source_files'][0]['path'] = 'docs/does-not-exist-1312.txt'
        tests = [lambda: safe_path('../outside'), lambda: safe_path('/outside'),
                 lambda: safe_path('docs/../outside'),
                 lambda: revision('0' * 40, rev),
                 lambda: revision('not-a-commit', rev),
                 lambda: accepted_record(raw + b' ', raw),
                 lambda: source_pins(wrong_hash, rev),
                 lambda: source_pins(missing, rev)]
        for mutate in [lambda d: d['archive_repository'].update(name='agent-logic/codefriend'),
                       lambda d: d['archive_repository'].update(id=1502526054),
                       lambda d: d['verified_legacy_links'][0].update(canonical_url='https://github.com/agent-logic/codefriend/issues/45'),
                       lambda d: d['carryovers'].pop(),
                       lambda d: d['carryovers'][0].update(source_body_sha256='0' * 64),
                       lambda d: d['carryovers'][0].update(product_qualified=True),
                       lambda d: d.update(current_codefriend_issue_92_is_legacy_launch_issue=True)]:
            changed = copy.deepcopy(links)
            mutate(changed)
            tests.append(lambda changed=changed: canonical_links(changed, ledger))
        for test in tests:
            try:
                test()
            except ValueError:
                refused += 1
            else:
                raise ValueError('unsafe historical control admitted')
    print(f'v0932 release record checks PASS: 51 historical pins, 3 complete '
          f'accepted snapshots, 2 current documents, 17 canonical legacy links, '
          f'{refused} adverse controls; '
          'no current-plan, product or release approval claim')


if __name__ == '__main__':
    main()
