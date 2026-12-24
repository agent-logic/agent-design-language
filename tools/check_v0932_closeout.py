#!/usr/bin/env python3
"""PVF docs_only: deterministic local contract check; no product acceptance.

Low-resource engineering release gate for ADL #1303. --self-test additionally
checks refusal of omitted evidence, altered carryover, and false product claims.
"""

import argparse
import collections
import copy
import hashlib
import json
from pathlib import Path
import re


ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "docs/milestones/v0.93.2"
DOCS = [
    "SCOPE_AMENDMENT_v0.93.2.md", "CARRYOVER_v0.93.2.md",
    "QUALITY_GATE_v0.93.2.md", "STATUS_v0.93.2.md",
]


def require(condition, message):
    if not condition:
        raise ValueError(message)


def check_ledger(data):
    require(data["schema"] == "adl.v0932.engineering_quality_gate.v1", "schema")
    require(data["issue"] == 1303, "issue identity")
    for flag in ["product_qualified", "product_launched", "publication_authorized", "milestone_closed"]:
        require(data[flag] is False, "unsupported acceptance: " + flag)
    expected = {}
    for line in (BASE / "ADR_COVERAGE_v0.93.2.md").read_text().splitlines():
        fields = [f.strip() for f in line.strip("|").split("|")]
        if len(fields) >= 4 and fields[1] in {"covered", "documented_no_new_adr"}:
            owner, issue = re.search(r"https://github.com/(agent-logic/[^/]+)/issues/(\d+)", fields[3]).groups()
            expected[fields[0]] = (owner, int(issue))
    rows = data["rows"]
    require(len(expected) == data["denominator"] == len(rows) == 38, "denominator")
    require({r["id"] for r in rows} == set(expected), "missing or duplicate identity")
    observed = {(i["repository"], i["number"]): i for i in data["observed_issues"]}
    counts = collections.Counter(r["disposition"] for r in rows)
    require(dict(counts) == data["counts"] == {
        "retained_source": 25, "carried_product": 3, "pending_tail": 10,
    }, "disposition denominator")
    for row in rows:
        require((row["repository"], row["issue"]) == expected[row["id"]], "coverage source substitution")
        original = observed[(row["repository"], row["issue"])]
        require((row["observed_state"], row["state_reason"], row["source_prs"])
                == (original["state"], original["stateReason"], original["source_prs"]), "observed provenance drift")
        require(bool(row["original_acceptance"]) and bool(row["original_adverse_cases"]), "lost obligation")
        require(row["source_issue"] == f'https://github.com/{row["repository"]}/issues/{row["issue"]}', "source identity")
        if row["id"] in {"ADL-1275", "CSDLC-304"}:
            require(hashlib.sha256(row["original_acceptance"].encode()).hexdigest()
                    == row["requirements_sha256"], "sidecar requirements drift")
        if row["id"].startswith("TAIL-"):
            require(row["disposition"] == "pending_tail" and row["observed_state"] == "OPEN", "unexecuted tail")
        elif row["id"] in {"INTEGRATE", "QUALIFY", "CF-92"}:
            require(row["disposition"] == "carried_product", "unqualified product gate")
        else:
            require(row["disposition"] == "retained_source" and row["observed_state"] == "CLOSED"
                    and row["state_reason"] == "COMPLETED", "closure is not acceptance")
        for pr in row["source_prs"]:
            require(pr["merged"] is True and pr["state"] == "MERGED", "unmerged source")
            require(re.fullmatch(r"[0-9a-f]{40}", pr["headRefOid"]) is not None, "source head")
            require(re.fullmatch(r"[0-9a-f]{40}", pr["mergeCommit"]["oid"]) is not None, "merge identity")
    carry = data["carryover"]
    require(len(carry) == 3 and {c["issue"] for c in carry} == {92, 172, 291}, "carryover identities")
    for item in carry:
        require(item["observed_state"] == "OPEN" and item["disposition"] == "carryover_unqualified", "carryover status")
        require(item["destination_repository"] == "agent-logic/codefriend-lite"
                and item["destination_issue"] is None, "unaccepted owner mapping")
        require(hashlib.sha256(item["requirements"].encode()).hexdigest() == item["requirements_sha256"], "altered requirements")
        require(item["requirements"].strip() in (BASE / "CARRYOVER_v0.93.2.md").read_text(), "carryover document drift")
    require({i["number"] for i in data["open_milestone_issues"]} == set(range(1303, 1314)), "milestone open issue set")
    for relative, digest in data["source_files"].items():
        require(hashlib.sha256((BASE / relative).read_bytes()).hexdigest() == digest, "retained source drift")


def check_documents():
    links = 0
    for name in DOCS:
        path = BASE / name
        text = path.read_text()
        require(not re.search(r"/Users/|/Volumes/|/private/|gh[pousr]_[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16}", text), "private evidence in public text")
        for target in re.findall(r"\]\(([^)]+)\)", text):
            if target.startswith(("https://", "http://", "#")):
                continue
            local = (path.parent / target.split("#")[0]).resolve()
            require(local.is_relative_to(ROOT) and local.is_file(), "missing local link: " + target)
            links += 1
    quality = (BASE / "QUALITY_GATE_v0.93.2.md").read_text()
    require("CodeFriend is not qualified or launched" in quality, "product claim boundary")
    require("Historical product quality plan" in quality, "historical scope lost")
    require("remote #1303 body remains historical" in (BASE / "SCOPE_AMENDMENT_v0.93.2.md").read_text(), "tracker reconciliation boundary")
    return links


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    data = json.loads((BASE / "evidence/1303-engineering-ledger.json").read_text())
    check_ledger(data)
    links = check_documents()
    refused = 0
    if args.self_test:
        mutations = [
            lambda d: d["rows"].pop(),
            lambda d: d.update(product_qualified=True),
            lambda d: d.update(product_launched=True),
            lambda d: d["carryover"].pop(),
            lambda d: d["carryover"][0].update(requirements="launch waived"),
            lambda d: d["rows"][0].update(state_reason="NOT_PLANNED"),
            lambda d: d["rows"][0].update(original_adverse_cases=""),
            lambda d: d["source_files"].update({"ADR_COVERAGE_v0.93.2.md": "0" * 64}),
            lambda d: d["rows"][0].update(issue=999999, source_issue="https://github.com/agent-logic/agent-design-language/issues/999999"),
            lambda d: d["rows"][0]["source_prs"][0].update(headRefOid="0" * 40),
        ]
        for mutate in mutations:
            changed = copy.deepcopy(data)
            mutate(changed)
            try:
                check_ledger(changed)
            except ValueError:
                refused += 1
            else:
                raise ValueError("negative control incorrectly accepted")
    print(f"v0932 engineering checks PASS: 38 identities, 3 carryovers, {links} local links, {refused} adverse controls; no product qualification")


if __name__ == "__main__":
    main()
