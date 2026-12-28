#!/usr/bin/env python3
"""Runs the black box verifier against every candidate implementation.

The matrix covers four groups of candidates:

  starter     the shipped slow baseline, which must fail the contract
  reference   the reference solution, which must pass every check
  alternative a correct implementation with a different method
  variants    eight deliberately broken implementations

For every candidate the script writes one JSON report and prints a summary
table. The script only works inside the task environment, because it builds
and runs the Rust code.

Usage:

    python3 harness/run_matrix.py --root /work
"""

from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
from pathlib import Path


def prepare_candidate(root: Path, source: Path, workdir: Path, name: str, tests=None) -> Path:
    """Creates a candidate workspace with the given module installed.

    The candidate workspace is a separate tree from the task package, which is
    what the verifier requires. When a test file is given, it is installed as
    the candidate authored test of that solution.
    """
    candidate = workdir / name
    if candidate.exists():
        shutil.rmtree(candidate)
    candidate.mkdir(parents=True)
    shutil.copytree(root / "starter", candidate / "starter")
    shutil.copy2(source, candidate / "starter" / "src" / "modpow.rs")
    if tests is not None:
        shutil.copy2(tests, candidate / "starter" / "tests" / Path(tests).name)
    return candidate


def run_verifier(root: Path, candidate: Path, report: Path) -> dict:
    """Runs the verifier against one candidate and returns its report."""
    command = [
        sys.executable,
        str(root / "harness" / "verifier.py"),
        "--root",
        str(root),
        "--candidate",
        str(candidate),
        "--json",
        str(report),
    ]
    result = subprocess.run(command, capture_output=True, text=True, check=False)
    if not report.exists():
        payload = {
            "passed": False,
            "verifier_exit_code": result.returncode,
            "duration_sec": 0,
            "checks": [
                {
                    "check": "verifier_ran",
                    "passed": False,
                    "detail": "the verifier produced no report. stderr: "
                    + result.stderr.strip()[-1500:],
                    "blocking": True,
                }
            ],
        }
        report.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
        return payload
    payload = json.loads(report.read_text(encoding="utf-8"))
    payload["verifier_exit_code"] = result.returncode
    return payload


def summarize(payload: dict) -> str:
    """Returns a compact one line summary of a report."""
    failed = [check["check"] for check in payload["checks"] if not check["passed"]]
    if payload.get("passed"):
        return "PASS"
    return "FAIL: " + ",".join(failed)


def main() -> int:
    """Runs the whole matrix and writes the summary."""
    parser = argparse.ArgumentParser(description="MontMoth candidate matrix")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    parser.add_argument(
        "--workdir",
        default=None,
        help="directory for the candidate workspaces, defaults to root/evidence/matrix",
    )
    arguments = parser.parse_args()
    root = Path(arguments.root).resolve()
    workdir = Path(arguments.workdir).resolve() if arguments.workdir else root / "evidence" / "matrix"
    reports = root / "evidence" / "reports"
    reports.mkdir(parents=True, exist_ok=True)
    workdir.mkdir(parents=True, exist_ok=True)

    groups = [
        ("starter", root / "starter" / "src" / "modpow.rs", None),
        (
            "reference",
            root / "reference" / "reference-modpow.rs",
            root / "reference" / "reference-tests.rs",
        ),
        (
            "alternative",
            root / "alternative" / "alternative-modpow.rs",
            root / "alternative" / "alternative-tests.rs",
        ),
    ]
    variants = sorted((root / "variants").glob("*.rs"))
    for variant in variants:
        groups.append((variant.stem, variant, None))

    results = {}
    for name, source, tests in groups:
        candidate = prepare_candidate(root, source, workdir, name, tests)
        report_path = reports / (name + ".json")
        payload = run_verifier(root, candidate, report_path)
        results[name] = payload
        print("{:<40} {}".format(name, summarize(payload)))
        print("    exit={} duration={}s".format(payload.get("verifier_exit_code"), payload.get("duration_sec")))
        for check in payload["checks"]:
            if not check["passed"]:
                print("    failed check: {} -> {}".format(check["check"], check["detail"][:300]))

    summary = {
        "candidates": {
            name: {
                "passed": payload.get("passed"),
                "verifier_exit_code": payload.get("verifier_exit_code"),
                "duration_sec": payload.get("duration_sec"),
                "failed_checks": [
                    check["check"] for check in payload["checks"] if not check["passed"]
                ],
                "detail": {
                    check["check"]: check["detail"] for check in payload["checks"]
                },
            }
            for name, payload in results.items()
        }
    }
    (reports / "matrix-summary.json").write_text(
        json.dumps(summary, indent=2) + "\n", encoding="utf-8"
    )
    print("\nsummary written to " + str(reports / "matrix-summary.json"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
