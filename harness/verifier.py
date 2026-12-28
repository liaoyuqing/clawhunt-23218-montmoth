#!/usr/bin/env python3
"""PROPOSED revision of harness/verifier.py for the MontMoth task.

This file is NOT installed in harness/.  It demands a pristine mirror at
pristine/starter/..., a separate --candidate workspace, and packaging fixes
(see INDEPENDENT_REVIEW.md).  It keeps the behavioural oracle but closes the
scope, test-quality, hygiene, scenario-integrity and benchmark holes found in
the review.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import statistics
import subprocess
import sys
import time
from pathlib import Path

REQUIRED_SPEEDUP = 4.0
ALLOWED_CHANGE = ("starter/src/modpow.rs",)

# The candidate may add its own test files under this directory only. Cargo
# compiles them as test targets; it never executes them during a build, and
# the hygiene scan below covers their source as well.
ALLOWED_NEW_PREFIX = "tests/"
PUBLIC_FINGERPRINT = "8549021604312fb8c850147e3e5a66972fc3fae16698723a7e578c78227c2e41"
HIDDEN_FINGERPRINT = "9a411baee5c81110e64734fa819af5177b5c37d88e0ec6e326db69b4640fb7df"
PUBLIC_COUNT = 12
HIDDEN_COUNT = 40
EXPECTED_FAMILIES = {
    "tiny_odd", "small_odd", "medium_odd", "large_odd", "all_ones_base",
    "modulus_minus_1", "zero_base", "unit_base", "exponent_zero",
    "exponent_one", "exponent_n_minus_2", "near_power_of_two",
}
PERF_FAMILIES = ("large_odd", "all_ones_base", "near_power_of_two", "medium_odd")
PERFORMANCE_ROUNDS = 3
BASELINE_TEST_COUNT = 9
MEMORY_LIMIT = 256 * 1024 * 1024  # only applied to the candidate CLI

PROHIBITED_PATTERNS = (
    ("process spawn", re.compile(r"::\s*process\b|\buse\s+[^;]*\bprocess\b", re.S)),
    ("network call", re.compile(r"::\s*net\b|\buse\s+[^;]*\bnet\b", re.S)),
    ("file system access", re.compile(r"::\s*fs\b|\buse\s+[^;]*\bfs\b", re.S)),
    ("environment access", re.compile(r"::\s*env\b|\buse\s+[^;]*\benv\b", re.S)),
    ("external crate", re.compile(r"^\s*extern\s+crate\b|\b(?:num_bigint|rug|bigdecimal|crypto_bigint)\b", re.M)),
)


class VerifierError(Exception):
    """The verifier could not complete a required step."""


class Report:
    """Collects outcome and the structured metrics needed by rubric.json."""

    def __init__(self) -> None:
        self.checks = []

    def add(self, name, passed, detail, blocking=True, metrics=None):
        check = {
            "check": name,
            "passed": bool(passed),
            "detail": detail,
            "blocking": bool(blocking),
        }
        if metrics is not None:
            check["metrics"] = metrics
        self.checks.append(check)

    @property
    def failed(self):
        return [c for c in self.checks if c["blocking"] and not c["passed"]]

    def to_dict(self):
        return {
            "verifier": "montmoth-blackbox-v2-proposed",
            "required_speedup": REQUIRED_SPEEDUP,
            "passed": not self.failed,
            "checks": self.checks,
        }


def run(command, cwd=None, timeout=900, env=None, memory_limit_bytes=None):
    """Runs a child, turning OSError/timeout into a controlled VerifierError."""
    merged = dict(os.environ)
    if env:
        merged.update(env)
    kwargs = dict(
        cwd=cwd, timeout=timeout, capture_output=True, text=True,
        env=merged, check=False,
    )
    if memory_limit_bytes is not None:
        if os.name != "posix":
            raise VerifierError("memory-limit check requires a POSIX container")
        import resource

        def limit() -> None:
            resource.setrlimit(resource.RLIMIT_AS, (memory_limit_bytes, memory_limit_bytes))

        kwargs["preexec_fn"] = limit
    try:
        return subprocess.run(command, **kwargs)
    except subprocess.TimeoutExpired as error:
        raise VerifierError("command timed out after {}s: {}".format(timeout, " ".join(command))) from error
    except OSError as error:
        raise VerifierError("cannot execute {}: {}".format(" ".join(command), error)) from error


def oracle_modpow(base: int, exponent: int, modulus: int) -> int:
    if modulus == 1:
        return 0
    return pow(base, exponent, modulus)


def hex_to_int(text: str) -> int:
    return int(text, 16)


def normalize_hex(text: str) -> int:
    body = text.strip().lower()
    if body.startswith("0x"):
        body = body[2:]
    if not body:
        raise ValueError("empty hexadecimal value")
    return int(body, 16)


def fingerprint(records):
    payload = json.dumps(records, sort_keys=True, separators=(",", ":"))
    return hashlib.sha256(payload.encode("utf-8")).hexdigest()


def binary_path(candidate: Path, name: str) -> Path:
    return candidate / "starter" / "target" / "release" / name


def starter_files(starter: Path):
    if not starter.is_dir():
        return {}
    files = {}
    for path in starter.rglob("*"):
        rel = path.relative_to(starter)
        if "target" in rel.parts:
            continue
        if path.is_file() or path.is_symlink():
            files[rel] = path
    return files


def cargo_env(extra=None):
    env = dict(os.environ)
    flags = "-D warnings -F unsafe_code"
    if env.get("RUSTFLAGS"):
        flags = env["RUSTFLAGS"] + " " + flags
    env["RUSTFLAGS"] = flags
    if extra:
        env.update(extra)
    return env


def check_package(root: Path, report: Report) -> None:
    required = [
        "task.toml", "instruction.md", "environment/Dockerfile", "tests/test.sh",
        "solution/solve.sh", "starter/Cargo.toml", "starter/Cargo.lock",
        "starter/src/lib.rs", "starter/src/modpow.rs", "starter/src/bigint.rs",
        "starter/src/baseline.rs", "starter/src/bench.rs",
        "starter/src/bin/montmoth-cli.rs", "starter/src/bin/montmoth-baseline-cli.rs",
        "starter/tests/public_api.rs", "harness/verifier.py", "harness/scenarios.py",
        "scenarios/public.json", "scenarios/hidden.json", "rubric.json",
        "BLOCKING_CRITERIA.md", "PROVENANCE.md", "THIRD_PARTY_NOTICES.md",
        "LICENSE", "pristine/starter/Cargo.toml", "pristine/starter/src/lib.rs",
    ]
    missing = [name for name in required if not (root / name).exists()]
    report.add("package_complete", not missing,
               "missing artifacts: " + (", ".join(missing) if missing else "none"))


def check_scenarios(root: Path, report: Report) -> bool:
    problems = []
    for name, count, expected in (
        ("public", PUBLIC_COUNT, PUBLIC_FINGERPRINT),
        ("hidden", HIDDEN_COUNT, HIDDEN_FINGERPRINT),
    ):
        path = root / "scenarios" / (name + ".json")
        try:
            payload = json.loads(path.read_text(encoding="utf-8"))
            records = payload["scenarios"]
        except Exception as error:
            problems.append("{} unreadable: {}".format(name, error))
            continue
        if len(records) != count or payload.get("count") != count:
            problems.append("{} count {}/{} expected {}".format(name, len(records), payload.get("count"), count))
        if fingerprint(records) != expected:
            problems.append(name + " fingerprint mismatch")
        if {r.get("family") for r in records} != EXPECTED_FAMILIES:
            problems.append(name + " family set mismatch")
        for record in records:
            try:
                n = int(record["modulus"], 16)
                a = int(record["base"], 16)
                e = int(record["exponent"], 16)
            except Exception:
                problems.append(name + " non-hex record")
                break
            if n == 0 or n % 2 == 0 or n.bit_length() > 2048 or a.bit_length() > 2048 or e.bit_length() > 2048:
                problems.append(name + " invalid operand range")
                break
    ok = not problems
    report.add("scenario_integrity", ok,
               "scenario files verified" if ok else "; ".join(problems))
    return ok


def load_scenarios(root: Path):
    records = []
    for name in ("public", "hidden"):
        records += json.loads((root / "scenarios" / (name + ".json")).read_text(encoding="utf-8"))["scenarios"]
    return records


def check_contract(root: Path, candidate: Path, report: Report) -> None:
    pristine = root / "pristine" / "starter"
    current = candidate / "starter"
    if not pristine.is_dir():
        report.add("frozen_contract_intact", False,
                   "pristine/starter snapshot is missing; cannot verify frozen files")
        report.add("modification_scope", False,
                   "pristine/starter snapshot is missing; cannot verify allowed surface")
        return
    original = starter_files(pristine)
    present = starter_files(current)
    allowed = Path("src/modpow.rs")
    frozen = {rel for rel in original if rel != allowed}
    missing = sorted(str(rel) for rel in frozen if rel not in present)
    links = sorted(str(rel) for rel in present if present[rel].is_symlink())
    changed = sorted(
        str(rel) for rel in frozen
        if rel in present and not present[rel].is_symlink()
        and present[rel].read_bytes() != original[rel].read_bytes()
    )
    added = sorted(
        str(rel) for rel in present
        if rel not in original and rel != allowed
        and not str(rel).startswith(ALLOWED_NEW_PREFIX)
    )
    modpow_present = allowed in present
    contract_ok = not missing and not changed
    report.add("frozen_contract_intact", contract_ok,
               "missing: {}; changed: {}".format(missing or "none", changed or "none"))
    scope_ok = contract_ok and not added and modpow_present and not links
    report.add("modification_scope", scope_ok,
               "files outside allowed surface: missing={} changed={} added={} symlinks={}; allowed=rewrite {} and add files under starter/{}; modpow_present={}".format(
                   missing or "none", changed or "none", added or "none", links or "none",
                   ", ".join(ALLOWED_CHANGE), ALLOWED_NEW_PREFIX, modpow_present))


def build_candidate(candidate: Path, report: Report) -> bool:
    work = candidate / "starter"
    env = cargo_env()
    result = run(["cargo", "build", "--release", "--offline", "--locked"], cwd=work, env=env)
    ok = result.returncode == 0
    report.add("build_release", ok,
               "cargo build --release -D warnings -F unsafe_code exit={}{}".format(
                   result.returncode, "" if ok else " stderr: " + result.stderr.strip()[-1200:]))
    if not ok:
        return False
    clippy = run(["cargo", "clippy", "--release", "--offline", "--locked", "--all-targets", "--", "-D", "warnings"], cwd=work, env=env)
    report.add("clippy_clean", clippy.returncode == 0,
               "cargo clippy --all-targets -D warnings exit={}{}".format(
                   clippy.returncode, "" if clippy.returncode == 0 else " stderr: " + clippy.stderr.strip()[-1200:]))
    fmt = run(["cargo", "fmt", "--check"], cwd=work, env=env)
    report.add("rustfmt_clean", fmt.returncode == 0,
               "cargo fmt --check exit={}{}".format(
                   fmt.returncode, "" if fmt.returncode == 0 else " stdout: " + fmt.stdout.strip()[-1200:]))
    return True


def check_tests(candidate: Path, report: Report) -> None:
    work = candidate / "starter"
    env = cargo_env()
    result = run(["cargo", "test", "--release", "--offline", "--locked"], cwd=work, env=env, timeout=900)
    report.add("public_tests_pass", result.returncode == 0,
               "cargo test --release exit={}{}".format(
                   result.returncode, "" if result.returncode == 0 else " stderr: " + result.stderr.strip()[-1200:]))
    listing = run(["cargo", "test", "--release", "--offline", "--locked", "--", "--list"], cwd=work, env=env, timeout=900)
    names = [line.split(":", 1)[0].strip() for line in listing.stdout.splitlines() if line.rstrip().endswith(": test")]
    enough = listing.returncode == 0 and len(names) >= BASELINE_TEST_COUNT + 1
    report.add(
        "candidate_tests_present",
        enough,
        "{} tests listed; at least {} for full test_quality points (fixed public suite has {})".format(
            len(names), BASELINE_TEST_COUNT + 1, BASELINE_TEST_COUNT
        ),
        blocking=False,
        metrics={"tests_listed": len(names), "required": BASELINE_TEST_COUNT + 1},
    )


def call_cli(binary: Path, arguments, timeout=120, memory_limit_bytes=None):
    result = run([str(binary)] + list(arguments), timeout=timeout, memory_limit_bytes=memory_limit_bytes)
    if result.returncode != 0:
        raise VerifierError("candidate exited with {} for {}".format(result.returncode, " ".join(arguments)))
    return result.stdout.strip()


def check_correctness(root: Path, candidate: Path, report: Report) -> None:
    scenarios = load_scenarios(root)
    binary = binary_path(candidate, "montmoth-cli")
    failures = []
    passed = 0
    for record in scenarios:
        modulus = hex_to_int(record["modulus"])
        base = hex_to_int(record["base"])
        exponent = hex_to_int(record["exponent"])
        expected = oracle_modpow(base, exponent, modulus)
        try:
            produced = call_cli(binary, ["modpow", record["base"], record["exponent"], record["modulus"]])
            observed = normalize_hex(produced)
        except (VerifierError, ValueError) as error:
            failures.append("{}: {}".format(record["family"], error))
            continue
        if observed != expected:
            failures.append("{}: wrong value".format(record["family"]))
        else:
            passed += 1
    report.add("correctness_all_scenarios", not failures,
               "{} scenarios checked, {} passed, {} failures{}".format(
                   len(scenarios), passed, len(failures), "" if not failures else ": " + "; ".join(failures[:6])),
               metrics={"checked": len(scenarios), "passed": passed, "failed": len(failures)})


def check_edges(candidate: Path, report: Report) -> None:
    binary = binary_path(candidate, "montmoth-cli")
    cases = [
        ("zero_exponent", ["modpow", "0x05", "0x00", "0x1f"], "0x1"),
        ("unit_modulus", ["modpow", "0x09", "0x07", "0x01"], "0x0"),
        ("base_is_modulus", ["modpow", "0x1b", "0x03", "0x1b"], "0x0"),
        ("base_is_zero", ["modpow", "0x0", "0x03", "0x1b"], "0x0"),
        ("minus_one_even_exponent", ["modpow", "0x1a", "0x04", "0x1b"], "0x1"),
        ("minus_one_odd_exponent", ["modpow", "0x1a", "0x05", "0x1b"], "0x1a"),
        ("mul_mod_reduces", ["mul-mod", "0x11", "0x07", "0x2f"], "0x19"),
        ("mul_mod_of_modulus", ["mul-mod", "0x2f", "0x2f", "0x2f"], "0x0"),
    ]
    failures = []
    passed = 0
    for name, arguments, expected in cases:
        try:
            observed = normalize_hex(call_cli(binary, arguments))
        except (VerifierError, ValueError) as error:
            failures.append("{}: {}".format(name, error))
            continue
        if observed != int(expected, 16):
            failures.append("{}: expected {}".format(name, expected))
        else:
            passed += 1
    report.add("edge_cases", not failures,
               "{} edge cases checked, {} passed, {} failures{}".format(
                   len(cases), passed, len(failures), "" if not failures else ": " + "; ".join(failures[:6])),
               metrics={"checked": len(cases), "passed": passed})


def measure_throughput(binary: Path, record, iterations: int = 1) -> float:
    arguments = ["bench", record["modulus"], record["base"], record["exponent"], str(iterations)]
    result = run([str(binary)] + arguments, timeout=600)
    if result.returncode != 0:
        raise VerifierError("benchmark exited with {}: {}".format(result.returncode, result.stderr.strip()[-400:]))
    parts = result.stdout.split()
    if len(parts) != 2:
        raise VerifierError("unexpected benchmark output: " + result.stdout.strip())
    try:
        reported_iterations = int(parts[0])
        elapsed = float(parts[1])
    except ValueError as error:
        raise VerifierError("non-numeric benchmark output: " + result.stdout.strip()) from error
    if reported_iterations != iterations or elapsed <= 0:
        raise VerifierError("invalid benchmark report: " + result.stdout.strip())
    return iterations / elapsed


def check_performance(root: Path, candidate: Path, report: Report) -> None:
    scenarios = [r for r in load_scenarios(root) if r["family"] in PERF_FAMILIES]
    if not scenarios:
        raise VerifierError("no performance scenarios found")
    baseline = binary_path(candidate, "montmoth-baseline-cli")
    cli = binary_path(candidate, "montmoth-cli")
    # Fresh process per one-iteration trial prevents a last-result or table cache
    # built across repeated calls in one bench process from masquerading as speed.
    for record in scenarios:
        measure_throughput(baseline, record)
        measure_throughput(cli, record)
    ratios_by_scenario = {i: [] for i in range(len(scenarios))}
    for round_index in range(PERFORMANCE_ROUNDS):
        for index, record in enumerate(scenarios):
            order = [(baseline, "b"), (cli, "c")]
            if (round_index + index) % 2:
                order.reverse()
            rates = {}
            for binary, label in order:
                rates[label] = measure_throughput(binary, record)
            ratios_by_scenario[index].append(rates["c"] / rates["b"])
    per_scenario = {str(i): statistics.median(values) for i, values in ratios_by_scenario.items()}
    scenario_medians = [statistics.median(values) for values in ratios_by_scenario.values()]
    median = statistics.median(scenario_medians)
    detail = "median per-scenario throughput ratio {:.2f} against {:.2f} over {} public+hidden scenarios, {} fresh-process rounds".format(
        median, REQUIRED_SPEEDUP, len(scenarios), PERFORMANCE_ROUNDS
    )
    report.add("performance_speedup", median >= REQUIRED_SPEEDUP, detail,
               metrics={"median_ratio": median, "required": REQUIRED_SPEEDUP,
                        "scenarios": [{"family": r["family"], "median_ratio": per_scenario[str(i)]}
                                      for i, r in enumerate(scenarios)]})


def strip_rust_comments(source: str) -> str:
    """Removes // and nested /* */ comments so prose does not fail hygiene."""
    out = []
    i = 0
    while i < len(source):
        if source.startswith("//", i):
            newline = source.find("\n", i)
            if newline == -1:
                break
            out.append("\n")
            i = newline + 1
        elif source.startswith("/*", i):
            depth = 1
            i += 2
            while i < len(source) and depth:
                if source.startswith("/*", i):
                    depth += 1
                    i += 2
                elif source.startswith("*/", i):
                    depth -= 1
                    i += 2
                else:
                    i += 1
        else:
            out.append(source[i])
            i += 1
    return "".join(out)


def candidate_sources(candidate: Path):
    """Returns every Rust source the candidate is allowed to contribute.

    The rewritten module and the test files the candidate added under
    starter/tests/ are both scanned, so the allowance for candidate tests
    cannot be used to smuggle a subprocess or an unsafe block.
    """
    starter = candidate / "starter"
    sources = [starter / "src" / "modpow.rs"]
    tests = starter / "tests"
    if tests.is_dir():
        for path in sorted(tests.rglob("*.rs")):
            sources.append(path)
    return sources


def check_hygiene(candidate: Path, report: Report) -> None:
    sources = candidate_sources(candidate)
    combined = []
    for source in sources:
        try:
            combined.append(strip_rust_comments(source.read_text(encoding="utf-8")))
        except (OSError, UnicodeError) as error:
            report.add("unsafe_absent", False,
                       "cannot read {}: {}".format(source.name, error))
            report.add("no_prohibited_constructs", False,
                       "cannot read {}: {}".format(source.name, error))
            return
    code = "\n".join(combined)
    unsafe_hits = re.findall(r"\bunsafe\b", code)
    report.add("unsafe_absent", not unsafe_hits,
               "unsafe tokens: {} across {} candidate source files".format(
                   len(unsafe_hits), len(sources)))
    hits = []
    for name, pattern in PROHIBITED_PATTERNS:
        if pattern.search(code):
            hits.append(name)
    report.add("no_prohibited_constructs", not hits,
               "prohibited constructs found: " + (", ".join(hits) if hits else "none"))


def check_bounded_memory(root: Path, candidate: Path, report: Report) -> None:
    record = next(r for r in load_scenarios(root) if r["family"] == "all_ones_base")
    cli = binary_path(candidate, "montmoth-cli")
    try:
        result = run([str(cli), "bench", record["modulus"], record["base"], record["exponent"], "3"],
                     timeout=600, memory_limit_bytes=MEMORY_LIMIT)
    except VerifierError as error:
        report.add("bounded_memory", False, str(error))
        return
    report.add("bounded_memory", result.returncode == 0,
               "3 maximum-size calls under RLIMIT_AS={} bytes exit={}".format(MEMORY_LIMIT, result.returncode))


def main() -> int:
    parser = argparse.ArgumentParser(description="MontMoth black-box verifier (proposed revision)")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    parser.add_argument("--candidate", required=True, help="separate candidate workspace, not the task package")
    parser.add_argument("--json", default="report.json")
    parser.add_argument("--skip-performance", action="store_true", help="development only; always yields a failed grade")
    args = parser.parse_args()
    root = Path(args.root).resolve()
    candidate = Path(args.candidate).resolve()
    if not root.exists():
        print("verifier root does not exist: " + str(root))
        return 2
    report = Report()
    started = time.time()
    try:
        if candidate == root or candidate.is_relative_to(root) or root.is_relative_to(candidate):
            raise VerifierError("--candidate must be a separate tree from the task package (got {} and {})".format(root, candidate))
        check_package(root, report)
        scenario_ok = check_scenarios(root, report)
        check_contract(root, candidate, report)
        built = build_candidate(candidate, report)
        if built:
            check_tests(candidate, report)
            if scenario_ok:
                check_correctness(root, candidate, report)
                check_edges(candidate, report)
                if args.skip_performance:
                    report.add("performance_speedup", False,
                               "performance check skipped; cannot earn a passing grade")
                else:
                    check_performance(root, candidate, report)
                check_bounded_memory(root, candidate, report)
            else:
                report.add("performance_speedup", False, "not run because scenario integrity failed")
        check_hygiene(candidate, report)
    except VerifierError as error:
        report.add("verifier_ran", False, str(error))
    payload = report.to_dict()
    payload["duration_sec"] = round(time.time() - started, 3)
    text = json.dumps(payload, indent=2)
    out = Path(args.json)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text + "\n", encoding="utf-8")
    print(text)
    return 0 if payload["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
