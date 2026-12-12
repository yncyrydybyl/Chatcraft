#!/usr/bin/env python3
"""Measure ChatCraft against features.tsv with Craft Anything's own tools.

Every piece of evidence comes from Craft Anything (https://github.com/storytold/craft-anything)
run on ChatCraft itself: its Rust-binary and app-folder analysis, a trace of each feature's
UI text in the release binary, the benchmark and test output, and finally
`app-rebuild-claim-check`, which marks every expectation without evidence as a gap.

Only our own build and source are examined (Deep mode is needed to look inside a target,
and the target here is ChatCraft). No proprietary client is opened.

Usage, from the repository root:
    cargo build --release
    CA_CLI=/path/to/craft-anything-cli python3 checks/craft-anything/run.py

Needs a display for the benchmark (e.g. Xvfb on DISPLAY=:99). Writes results/ next to this
file and keeps the Craft Anything project in results/project.cany (not committed).
"""

import json
import os
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
CLI = os.environ.get("CA_CLI", "craft-anything-cli")
OUT = HERE / "results"
PROJECT = OUT / "project.cany"
BIN = ROOT / "target" / "release" / "chatcraft"


def ca(*args):
    """Run one Craft Anything tool in this check's project and return its JSON."""
    res = subprocess.run([CLI, "--project", str(PROJECT), "--deep", *args],
                         capture_output=True, text=True, timeout=900)
    data = json.loads(res.stdout)
    if "error" in data:
        sys.exit(f"{args[0]}: {data['error']['message']}")
    return data


def evidence_id(data):
    result = data.get("result", {})
    if isinstance(result, dict) and "record" in result:
        return result["record"]["evidence_id"]
    return data["id"]


def main():
    if not BIN.exists():
        sys.exit("build first: cargo build --release")
    OUT.mkdir(exist_ok=True)

    # Benchmark and tests, saved as files so Craft Anything can read them as evidence.
    bench = subprocess.run([str(BIN), "--bench", "5000"], capture_output=True, text=True,
                           timeout=300, cwd=ROOT).stdout
    report = bench[bench.index("{"):bench.rindex("}") + 1]
    (OUT / "bench-5000.json").write_text(report + "\n")
    tests = subprocess.run(["cargo", "test", "--workspace"], capture_output=True, text=True, cwd=ROOT)
    lines = [l for l in (tests.stdout + tests.stderr).splitlines() if l.startswith("test result")]
    (OUT / "tests.log").write_text("\n".join(lines) + "\n")
    passed = sum(int(l.split()[3]) for l in lines)
    failed = sum(int(l.split()[5]) for l in lines)

    rust = evidence_id(ca("native-rust-binary-show", "--path", str(BIN), "--detail", "summary"))
    folder = evidence_id(ca("app-folder-explain", "--path", str(BIN.parent), "--max-depth", "1"))
    bench_ev = evidence_id(ca("core-text-read", "--path", str(OUT / "bench-5000.json")))
    tests_ev = evidence_id(ca("core-text-read", "--path", str(OUT / "tests.log")))

    numbers = json.loads(report)
    expectations = [
        {"description": "Pure Rust native program, no Electron/Chromium runtime",
         "evidence_ids": [rust, folder]},
        {"description": (f"Phoenix-style performance with {numbers['messages_loaded']} messages: "
                         f"{numbers['rss']} RSS, {numbers['first_frame_ms']} ms to first frame, "
                         f"{numbers['frame_ui_mean_ms']} ms UI per frame, "
                         f"{numbers['idle_frames_in_3s']} frames in 3 s idle"),
         "evidence_ids": [bench_ev]},
        {"description": f"Unit tests pass ({passed} passed, {failed} failed)",
         "evidence_ids": [tests_ev] if failed == 0 else []},
    ]
    rows = []
    for line in (HERE / "features.tsv").read_text().splitlines():
        if line.startswith("#") or not line.strip():
            continue
        key, feature, query, false_positive = (line.split("\t") + [""])[:4]
        if query.startswith("source:"):
            _, path, offset, limit = query.split(":")
            data = ca("core-text-read", "--path", str(ROOT / path), "--offset", offset, "--limit", limit)
            hits = 1
        else:
            data = ca("core-feature-find", str(BIN), "--query", query, "--case-sensitive", "true")
            hits = len(data["result"]["strings"])
        found = hits > 0 and not false_positive
        rows.append({"key": key, "feature": feature, "query": query, "hits": hits,
                     "false_positive": false_positive, "evidence_id": evidence_id(data), "found": found})
        expectations.append({"description": feature,
                             "evidence_ids": [evidence_id(data)] if found else []})
        print(f"{'ok ' if found else 'gap'} {feature}", file=sys.stderr)

    spec = {"specification": {
        "goal": ("ChatCraft: a native Rust community-chat client on Matrix, measured against a "
                 "clean-room feature list of a modern community chat client"),
        "expectations": expectations}}
    (OUT / "spec.json").write_text(json.dumps(spec, indent=1) + "\n")
    check = ca("app-rebuild-claim-check", f"@{OUT / 'spec.json'}")
    result = check["result"]
    (OUT / "claim-check.json").write_text(json.dumps(result, indent=1) + "\n")
    (OUT / "features.json").write_text(json.dumps(rows, indent=1) + "\n")

    gaps = [e["description"] for e in result["expectations"] if not e["satisfied"]]
    ca("core-brief-write", "--json", json.dumps({
        "question": "How much of a modern community chat client does ChatCraft cover, and does it meet Phoenix-style performance goals?",
        "purpose": "Gap list for a clean-room Rust/Matrix rebuild",
        "targets": ["target/release/chatcraft", "crates/"],
        "constraints": ["Only ChatCraft, our own code, was examined.",
                        "No proprietary client code, files, logos or text were examined; the feature list comes from public descriptions of community chat clients."],
        "done_when": "Every feature on the list is either backed by evidence or listed as a gap."}))
    ca("core-finding-record", "--json", json.dumps({
        "statement": f"{result['satisfied']} of {result['total']} expectations are backed by evidence. Gaps: {', '.join(gaps) or 'none'}.",
        "evidence_ids": [check["id"]], "confidence": "derived"}))
    ca("core-report-write", "--path", str(OUT / "report.md"), "--include-evidence", "false")
    print(f"{result['satisfied']} of {result['total']} satisfied; {len(gaps)} gaps")


if __name__ == "__main__":
    main()
