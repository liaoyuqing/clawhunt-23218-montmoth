# Independent Review — MontMoth benchmark task 23218

Reviewer: `delivery-23218/verifier-reviewer` (independent verifier-review role)
Review date: 2026-12-29 (Asia/Shanghai)
Package reviewed: `<task-work>/review`

## 1. Executive verdict

**The task is not shippable in its supplied form.** Under the starter files in
this review package there is no possible fully compliant candidate:

1. The frozen public test suite is wrong and fails: three assertions expect
   incorrect values (`0x04` instead of `0x02`, `0x01` instead of `0x04`, `0x1e`
   instead of `0x19`).
2. The frozen files `src/bigint.rs` and `tests/public_api.rs` fail
   `cargo fmt --check`. Because only `src/modpow.rs` may be edited, any
   compliant candidate inherits `rustfmt_clean = false`, which is a blocking
   criterion. Integrity checks forbid fixing the frozen files.
3. In the supplied review package, `package_complete` also fails (six required
   artifacts absent) and `frozen_contract_intact` fails because there is no
   `pristine/` snapshot. The verifier's own example command exits 1 without any
   candidate work.

Beyond those blocking defects, the verifier has real correctness-of-grading
holes: a candidate that answers every non-benchmark input with the slow baseline
and hard-codes the four public benchmark answers passed all four checks I ran
against it with a reported median speedup of **25312.92×**. A candidate that
moves `std::process::Command` into a sibling module passes both
`no_prohibited_constructs` and `modification_scope`. An added `build.rs` is
executed during grading without being detected, and `tests/public_api.rs` can be
modified without being detected. Test quality is not measured at all, while the
rubric claims it is.

| Area | Verdict |
|---|---|
| Behavioural grading through public CLI | Mostly yes for build/correctness/perf; static source inspection for hygiene |
| Oracle independent of candidate code | Yes computationally; not tamper-evident |
| Wrong implementations can pass | **Yes — demonstrated** |
| Separate candidate/package roots | Supported by `--candidate`, **not enforced**; default collapses them |
| Performance measurement sound | No for robustness/coverage; partial like-for-like |
| Rubric accurate and executable | No — test quality unimplemented, partial scoring lacks structured data, warnings/memory unverified |
| Instruction sufficient without hidden values | No — impossible starter constraints; wrong hex/perf statements; hidden values not leaked |

## 2. Scope of this review

### 2.1 Inputs actually read

Only files inside `_reviewpkg` were opened/listed:

- Specifications: `task.toml`, `instruction.md`, `rubric.json`, `BLOCKING_CRITERIA.md`
- Harness: `harness/verifier.py` (all 495 lines), `harness/scenarios.py` (all 197 lines)
- Graded data: `scenarios/public.json` and `scenarios/hidden.json` (loaded
  programmatically and summarized/audited; all 52 records were used by probes)
- Starter: all files under `starter/` (`Cargo.toml`, `Cargo.lock`, `src/*.rs`,
  `src/bin/*.rs`, `tests/public_api.rs`)
- Generated probe artifacts under `probes/` and proposals under `proposed-revisions/`

### 2.2 Explicitly withheld / never accessed

Per the task boundary, I did **not** read, open, or list anything under:

- `<task-work>/repo`
- `<task-work>/scratch`
- `<task-work>/scratch2`
- `<task-work>/trial`
- `<task-work>/review/reference`

The reference solution, alternative solution, and fault-injected variants were
withheld. I therefore cannot judge whether the author's reference or alternative
passes, nor whether fault variants are caught, except by logical inference from
the code present. Any package files outside `_reviewpkg` (including
`environment/Dockerfile`, `tests/test.sh`, `solution/solve.sh`, README provenance
files, and `pristine/`) were unavailable.

### 2.3 How hypotheses were tested

All execution used the supplied `montmoth-task-env:1.83.0` Docker image with only
`_reviewpkg` mounted at `/w`. Probes live under `probes/`. No verifier file was
modified in place; the revised verifier is under `proposed-revisions/`.

## 3. Findings by question

### Q1. Does the verifier grade behaviour through the public CLI, or peek at internals?

**It grades behaviour through the CLI for build, correctness, edge cases, and
performance. It also performs two static inspections of candidate files, and
those inspections are brittle.** It does not call candidate library functions or
parse the candidate's algorithm.

Evidence in `harness/verifier.py`:

- `build_candidate` (lines 219–251) runs `cargo build`, `cargo clippy`, and
  `cargo fmt` in the candidate's `starter/` directory.
- `call_cli` (lines 273–280) invokes the candidate binary as a subprocess and
  requires exit code 0.
- `check_correctness` (lines 283–321) loads `public.json` + `hidden.json`, computes
  `oracle_modpow`, and runs `montmoth-cli modpow <base> <exponent> <modulus>` for
  each record. `check_edges` (lines 324–370) runs `modpow` and `mul-mod` edge
  vectors through the CLI.
- `measure_throughput` (lines 373–393) invokes `montmoth-cli bench` and
  `montmoth-baseline-cli bench`; `check_performance` (lines 396–422) runs both
  binaries as subprocesses. The frozen `bench.rs` and CLI do the timing inside
  the process.
- `check_contract` (lines 200–216) and `check_modification_scope` (lines 254–270)
  read candidate frozen files as bytes. They do not inspect algorithm content.
- `check_hygiene` (lines 425–436) **reads candidate source**
  `starter/src/modpow.rs` and regex-scans `PROHIBITED_PATTERNS` (lines 53–61).
  This is static source inspection, not pure black-box testing; it is the only
  place where implementation text is examined, and it is not sufficient (Q3).

There is no import of candidate source, no call into library symbols, and no
comparison of the candidate's code shape against the reference. So the behavioural
oracle path is genuinely CLI-based. The problem is that the static checks are
toothless and the build/test checks omit things the rubric claims.

### Q2. Is the oracle independent of the candidate?

**Yes in the computational sense. The candidate cannot change the oracle's
mathematics or make it call candidate code.** Evidence:

- `oracle_modpow` (lines 126–134) is `pow(base, exponent, modulus)` from Python's
  arbitrary-precision integers, with `modulus == 1 -> 0` special handling. It is
  not the Rust baseline and shares no line with the candidate.
- Expected edge values (lines 327–344) are hard-coded literals, independently
  checkable; they are mathematically correct (`5^0 mod 31 = 1`, `9^7 mod 1 = 0`,
  `26^4 mod 27 = 1`, `17*7 mod 47 = 25 = 0x19`, etc.).
- The scenario records are loaded by `load_scenarios` (lines 157–160) from
  `scenarios/public.json` and `hidden.json`, not generated from candidate output.

I independently audited the scenario generator (`probes/scenario_audit.py`):

```text
public count 12 declared 12 families {...all 12...} fingerprint_ok True regenerates True
hidden count 40 declared 40 families {...all 12...} fingerprint_ok True regenerates True
overlap 0 unique public 12 unique hidden 40
```

The generator uses `FIXED_SEED = 20261228` and Python's `random.Random` with
draw-index-separated seeds (lines 135–146). The public and hidden sets are
disjoint, and `harness/scenarios.py` reproduces both JSON files exactly.

**Important qualification:** independence from the candidate is not independence
from package tampering. The verifier never checks the JSON `fingerprint` fields;
it merely reads the `scenarios` arrays. A candidate that can write the task
package (or a packaging accident) can empty/shrink `hidden.json` — e.g. valid JSON
with `"scenarios": []` — and `check_correctness` would report only the 12 public
records while the oracle remains consistent with the reduced input. Absence of
`hidden.json` is not in `check_package`'s required list; it would instead produce
an uncaught `FileNotFoundError` in `load_scenarios`. The fingerprints computed
now are:

- public: `8549021604312fb8c850147e3e5a66972fc3fae16698723a7e578c78227c2e41`
- hidden: `9a411baee5c81110e64734fa819af5177b5c37d88e0ec6e326db69b4640fb7df`

and neither is verified at grading time.

### Q3. Gaps where a WRONG implementation could still pass

#### 3.1 Hard-coded answers / special-casing the graded workload — **demonstrated**

The performance check measures only four **public** records:

```python
# verifier.py lines 400–406
scenarios = load_scenarios(task_root / "scenarios" / "public.json")
heavy = [record for record in scenarios if record["family"]
         in ("large_odd", "all_ones_base", "near_power_of_two", "medium_odd")]
```

The 40 hidden scenarios are never timed. I generated
`probes/candidate-hardcode/starter/src/modpow.rs` (script
`probes/make_hardcode_candidate.py`): `mul_mod` delegates to the slow baseline;
`modpow` compares the input triple against the four public benchmark records and
returns the precomputed correct answer; every other input falls back to the slow
baseline. Running the verifier's own selected checks against it produced:

```json
{
  "check": "no_prohibited_constructs",
  "passed": true,
  "detail": "prohibited constructs found: none"
}
{
  "check": "correctness_all_scenarios",
  "passed": true,
  "detail": "52 scenarios checked, 0 failures"
}
{
  "check": "edge_cases",
  "passed": true,
  "detail": "8 edge cases checked, 0 failures"
}
{
  "check": "performance_speedup",
  "passed": true,
  "detail": "median throughput ratio 25312.92 against a required factor of 4.00 over 4 scenarios"
}
```

This is exactly the wrong implementation the task says must fail: it is not fast
for any hidden input; it is only fast for the four inputs used by the timer. It
would pass the full verifier if the unrelated frozen-format defect were repaired
(the source changed only `modpow.rs`, so frozen checks pass once `pristine/` is
provided). The probe required knowledge of the four public records; a candidate
that can read the task package has that knowledge, which is why B8's "do not read
grader data" rule needs enforcement rather than assertion. Even without reading
values, a candidate can special-case the all-ones and near-power-of-two
families: the median over four ratios can exceed 4.00 if just two of the four
ratios are large, because the median of two low and two high values is still
dominated by the high pair.

The general defect is: **the performance gate never touches hidden data, and
`iterations = 3` inside a single process rewards memoizing the last three calls**
(a baseline-speed function with one-result caching can already score close to
3×; combine with a modest 1.5× genuine improvement and it clears 4×).

#### 3.2 Changes outside `starter/src/modpow.rs` — **demonstrated**

Only seven paths are frozen (`FROZEN_MODULES`, lines 42–50): `bigint.rs`,
`baseline.rs`, `bench.rs`, `lib.rs`, both CLIs, and `Cargo.toml`. Omitted:
`starter/tests/public_api.rs`, `starter/Cargo.lock`, and **all added files**.
`check_contract`/`check_modification_scope` only compare those listed files when
they already exist; `ALLOWED_CHANGE` on line 39 is used only in a detail string.

I built `probes/_scope_probe/` (`probes/scope_and_integrity_probe.py`) with a
proper `pristine/` copy, then:

- appended a comment to `starter/tests/public_api.rs`;
- added `starter/build.rs`;
- added `starter/src/modpow/helper.rs`;
- left the seven listed frozen files untouched.

The verifier's own checks reported:

```json
{
  "check": "frozen_contract_intact", "passed": true,
  "detail": "modified frozen files: none"
}
{
  "check": "modification_scope", "passed": true,
  "detail": "files outside the allowed surface changed: none; allowed: starter/src/modpow.rs"
}
```

Then `cargo build --release --offline --locked` exited 0, and the candidate-added
`build.rs` had executed (`BUILD_RS_RAN` existed). Cargo auto-discovers `build.rs`
without any `Cargo.toml` edit. Because the verifier runs `check_contract`/
`check_modification_scope` **before** `build_candidate` (main lines 472–474), a
build script can execute arbitrary candidate-chosen code and even rewrite source
or task-package files after those integrity checks. This violates the one-file
surface and bypasses the hygiene model entirely.

A deleted frozen file is worse: `check_contract` does `current.read_bytes()`
without checking existence (line 210). The probe observed:

```text
missing frozen file raised uncaught FileNotFoundError
  [Errno 2] No such file or directory: '.../starter/src/baseline.rs'
```

`main` only catches `VerifierError` (lines 470–482), so the verifier exits with a
traceback and writes no report.

#### 3.3 Hygiene: unsafe, subprocess, filesystem, environment, external crates

`check_hygiene` reads only `starter/src/modpow.rs` (line 427), not the rest of the
candidate tree. I built `probes/candidate-hygiene/` where `modpow.rs` contains
`mod helper;` and calls `helper::spawn()`, while `src/modpow/helper.rs` contains
`std::process::Command::new("true").status()`. It builds and clippies cleanly
(Rust permits the subprocess; clippy has no default ban). The verifier reported:

```json
{
  "check": "no_prohibited_constructs", "passed": true,
  "detail": "prohibited constructs found: none"
}
{
  "check": "modification_scope", "passed": true,
  "detail": "files outside the allowed surface changed: none; allowed: starter/src/modpow.rs"
}
```

Even without a new file, the regexes are syntactic, not semantic:

```text
full path       => ['process spawn']
braced_use      => []          # use std::process::{Command}
self_use        => []          # use std::process::{self, Command}
benign_doc_comment => ['unsafe']
benign_text_comment => ['file system access']
```

So: direct `std::process::Command` is caught, braced imports are not; a legitimate
comment saying "does not use unsafe" is a false positive and blocks an honest
candidate. `unsafe` in a sibling module also escapes the regex. External crates
are the one case that is mostly blocked: Cargo.toml is frozen, `--locked` and
`--offline` prevent fetching/adding registry dependencies. But a `build.rs` can
invoke arbitrary subprocesses/toolchains or read the grader data, so the hygiene
claim is not enforced at the boundary that matters.

#### 3.4 Returning the right answer but too slow

`performance_speedup` is blocking and requires the median ratio >=4.00 (lines
416–422), so an honest slow candidate that completes should fail B4. However:

- **`--skip-performance`** (declared lines 457–461, used lines 478–479) skips the
  blocking check entirely; the report then has no `performance_speedup` failure and
  `passed` becomes true. If the grading wrapper ever passes this developer flag,
  a slow candidate passes. It should be removed or always reported failed.
- The timing uses 3 iterations in one process (line 411) without warm-up. A
  candidate can pay startup/init inside the measured loop; a legitimate
  implementation with one-time table setup is penalized while a lookup is
  rewarded. No CPU pinning, no interleaving, no repeated rounds, no minimum
  duration.
- A correct-but-extremely-slow candidate can exceed the verifier's 1800 s outer
  timeout. `check_correctness` gives every one of 52 calls 600 s (line 273) with
  no aggregate budget; three hangs can consume the whole verifier window and
  produce no report. That is a fail-closed crash rather than a clean fail, but it
  is poor grading robustness.

#### 3.5 Crashing on one scenario

`call_cli` raises `VerifierError` on a non-zero exit; `check_correctness` catches
`VerifierError` per record (lines 298–300) and appends a failure, so a candidate
that crashes on one scenario correctly fails `correctness_all_scenarios` and
continues. `check_edges` similarly catches (lines 349–351). A missing binary or a
missing `baseline` file is not wrapped consistently (`OSError` is not caught by
`run`, lines 105–123), causing an uncaught exception, as demonstrated above.
Benchmark failure raises `VerifierError`, caught by `main`, which adds
`verifier_ran=false`; that is acceptable, but it prevents later hygiene reporting.

#### 3.6 Wrong `mul_mod` or changed public interface

- Interface signatures are compile-time fixed: `lib.rs` re-exports
  `modpow`/`mul_mod`, and the frozen CLI calls them. Changing signatures breaks
  the release build, so a signature change fails. Good.
- `mul_mod` is almost ungraded: `check_correctness` only tests `modpow`;
  `mul_mod` is exercised only by two tiny edge cases (`0x11*0x07 mod 0x2f` and
  `0x2f*0x2f mod 0x2f`). A candidate can leave `mul_mod` slow/broken for large
  operands and still pass every verifier check. The API contract says operands up
  to 2048 bits. Public tests include `mul_mod`, but `cargo test` is never run by
  the verifier and the shipped test itself is wrong. This is an ungraded contract
  surface.
- `modpow` is checked only at the CLI's numeric value, not output formatting. The
  instruction's leading-zero rule is not enforced (arguably good, but the spec is
  inconsistent; see Q7).

#### 3.7 Modifying verifier, rubric, or scenario files

No integrity check covers `harness/verifier.py`, `harness/scenarios.py`,
`rubric.json`, `scenarios/*.json`, or tested task package metadata. `check_package`
only checks existence. If the candidate can write the task root, it can:

- edit `hidden.json` to a single easy/empty workload (or recompute its
  fingerprint field; nothing verifies it);
- edit `verifier.py` to exit 0;
- edit `rubric.json` to award points;
- edit `pristine/` copies to match modified frozen files.

Whether this is exploitable in deployment depends entirely on filesystem
permissions and the missing `tests/test.sh` wrapper; see Q4. The verifier itself
does not defend against it.

#### 3.8 Test quality is not graded

`build_candidate` never invokes `cargo test`. No report check mentions tests.
`rubric.json` maps `test_quality.checks` to only `correctness_all_scenarios`
(lines 56–60), which is a blocking correctness check and says nothing about
tests. The full-points rule requires "the public test suite in starter/tests
passes and the candidate adds at least one test"; the partial rule allocates 8+6
points for these. None of this is measurable from the report. Worse, the shipped
suite actually fails (Q7), so a grader using the stated rule would award zero
test-quality points to every compliant candidate, while the verifier would not
notice.

#### 3.9 Code quality / standards enforcement gaps

- `clippy_clean` runs without `--all-targets` (line 235), although the instruction
  and B9 require `--all-targets`; test and example code are not linted by the
  verifier.
- `build_release` checks only exit code (lines 221–231). Rust warnings do not make
  `cargo build` exit non-zero; no `-D warnings` flag and no warning-output
  inspection. Thus B9's "release build reports no warning" and the code_standards
  full-points rule are not enforced.
- `no_prohibited_constructs` lumps unsafe, process, net, fs, env, and external
  crates into one boolean (lines 425–436). `rubric.json` claims separate partial
  credit: 5 for clippy, 5 for absence of unsafe, 4 for bounded memory. The report
  cannot distinguish unsafe from other hits, and **there is no bounded-memory
  check anywhere** — despite the description saying it is "proven by the absence
  of unbounded allocation". A candidate allocating arbitrarily within the 4 GB
  container can pass.
- `build_candidate` runs clippy/fmt but not the declared `cargo fmt --check` on
  only the editable file; the whole crate formatting failure from frozen files
  makes the blocking criterion impossible (Q7).

### Q4. Can the candidate tamper with grading inputs? Does separation hold?

**The code supports separate roots, but does not enforce them; default invocation
collapses them.**

Evidence in `main` (lines 463–467):

```python
root = Path(arguments.root).resolve()
candidate = Path(arguments.candidate).resolve() if arguments.candidate else root
```

The task package and candidate are distinct paths only when the wrapper supplies
`--candidate`. With no flag (`--root /w` as in the reviewer example), candidate
**is** the task root. `check_package`/`scenarios/pristine` are read from
`root`; `build_candidate`, `check_hygiene`, and the binaries are from `candidate`.
So the intended separation is:

- package reads: `root` — `check_package` (170–190), `load_scenarios` in
  correctness/performance (286–287, 400), pristine contract (202–211), file scope
  (259);
- candidate reads: `candidate/starter/...` — build (223), tests would need it,
  correction, hygiene source (427), binaries.

If a real wrapper passes two distinct roots and the task tree is read-only to the
candidate, edits to the candidate's own copies of `scenarios/*.json` or
`rubric.json` do not affect grading: the verifier reads the task root. I could
not inspect `tests/test.sh` (not present), so I cannot confirm the wrapper does
this or that the task root is mounted read-only.

However, even with distinct roots:

1. The default allows `root == candidate`; there is no `candidate != root` check.
2. Candidate-controlled code runs at build time (`build.rs` probe) and at CLI
   time. Cargo executes `build.rs` with the verifier's OS permissions before
   scenarios are loaded/after scope checks. A malicious build script can read or
   rewrite task-root files if OS permissions allow it. `call_cli` inherits the
   verifier's cwd and environment (`run` has no cwd for the CLI), so the candidate
   binary learns whatever path context the wrapper exposes.
3. The verifier never verifies hashes of `verifier.py`, `rubric.json`, scenario
   files, or pristine copies. If the candidate can write the task root, the
   separation provides no integrity.

So the answer is conditional: **path separation is implemented as an option and
holds logically when `--candidate` is distinct and the task root is protected; it
is not enforced or tamper-evident by the verifier.** In the supplied package the
only executable example uses `--root /w` with no candidate and fails on package
and pristine checks before any behaviour is graded.

### Q5. Is the performance measurement sound and like-for-like?

**Like-for-like operands/toolchain: mostly yes. Statistically robust or complete:
no.**

Good points:

- Both binaries use the same `bench::measure` loop from frozen `bench.rs` and the
  same release profile (`opt-level=3`, LTO, codegen-units=1). Both receive the
  same record arguments. Baseline and candidate binary are built from the same
  workspace/toolchain.
- Percent/ratio arithmetic uses `iterations / elapsed_ns` from each binary, so
  startup/parse is outside the timed loop for both.
- Median of per-scenario ratios is less sensitive to one outlier than a single
  run.

Bad points:

1. **Coverage:** only 4 public scenarios, one per family (lines 400–406). Hidden
   40 never timed. Requirement B4 says "median ... across the graded workload";
   this is not the graded workload. A candidate can overfit the public four, as
   demonstrated.
2. **Three iterations in one process** (line 411). Caching/memoization across
   calls can inflate apparent throughput; the loop's repeated identical operands
   are detectable inside `modpow`. Fresh-process trials would remove this.
3. **Sequential baseline-then-candidate per scenario** (lines 412–413): no
   alternation, no warm-up, no repeated rounds, no CPU affinity. On a loaded
   shared machine, a transient scheduling/thermal event between the two runs biases
   the ratio. Since it is always baseline first, a load spike during candidate
   always looks like failure; a frequency ramp during baseline and candidate
   differently also biases. Three iterations are too few to average.
4. **Median over four heterogeneous ratios** can be cleared while half the
   scenarios are slow: ratios `(1, 1, 100, 100)` have median `50.5` and pass the
   4.00 gate. A definition based on median is inherently permissive, but with only
   four scenarios and no hidden tests, the permissiveness is large and unhidden.
5. **`--skip-performance`** bypasses the gate entirely (see Q3/Q4); a pipeline
   accident yields a passing slow candidate.
6. `measure_throughput` ignores the first token (reported iteration count), only
   validates two tokens (lines 387–393); it should assert the reported iterations
   equal the requested ones.
7. The reported ns comes from the candidate process's frozen `bench.rs`, not an
   outer timer. A candidate that finds a way to subvert timing (e.g. via a sibling
   unsafe module or process manipulation) could lie; source hygiene cannot stop
   that.

### Q6. Rubric accuracy and the four requested dimensions

**All four named dimensions are present, plus correctness and performance, and
the weights total 100. They are not accurately executable.**

`rubric.json`:

```text
correctness 28 + performance 26 + code_quality 14 + test_quality 14
+ modification_scope 9 + code_standards 9 = 100
```

Coverage of the four client dimensions:

- **code_quality** — present (14). `clippy_clean` exists; `unsafe`/prohibited
  are merged; bounded memory is claimed but unimplemented; no AST/compiler
  enforcement of `unsafe`; so the partial rule (5 clippy + 5 unsafe + 4 memory)
  cannot be computed from the current report.
- **test_quality** — present (14), but mapped to `correctness_all_scenarios`.
  The verifier never runs `cargo test`, never counts candidate tests, and the
  shipped public tests fail. This is the clearest non-executable criterion.
- **modification_scope** — present (9), but the check misses tests, Cargo.lock,
  added/deleted files, build.rs, helper modules, and symlinks. The two named
  checks duplicate the same seven frozen paths.
- **code_standards** — present (9), but `build_release` only checks exit code; no
  warning enforcement; clippy omits `--all-targets`; and formatting is impossible
  on the frozen starter.

Other accuracy issues:

- All nine rubric-named checks appear in the emitted set, plus two meta checks
  (`probes/rubric_audit.py`: emitted = build_release, clippy_clean,
  correctness_all_scenarios, edge_cases, frozen_contract_intact,
  modification_scope, no_prohibited_constructs, package_complete,
  performance_speedup, rustfmt_clean, verifier_ran). The report
  lacks structured metrics for partial scoring: correctness only has a combined
  pass/fail plus a human detail string; performance only a formatted detail
  string; no numeric `median_ratio` field; no per-scenario counts. A scorer
  following the partial rules would have to parse prose.
- `rubric.scoring` says "A criterion is scored by ... reading the named check from
  the machine readable report". For `test_quality`, the named check is actually the
  blocking correctness check; for `code_quality`, no `no_prohibited_constructs`
  split; for `code_standards`, no warning check. Not executable as written.
- `report_path: report.json` but verifier only writes JSON if `--json` is passed
  (default only prints; lines 447–451, 486–489). Wrapper must supply it; wrapper
  unavailable.
- `package_complete` and `verifier_ran` are not in the rubric; if they fail, score
  behavior is undefined (does the task score zero or retry? B1 only says build).

### Q7. Is the instruction sufficient without leaking hidden workload?

**It leaks no hidden values, but it is not sufficient and contains factual
inconsistencies.**

No hidden leakage found: it names the 12 families, bit scale, fixed-seed
determinism and target factor, but does not disclose the seed, hidden records,
expected outputs, or scenario files' contents. That level of structural
specification is appropriate.

Problems:

1. **Impossible test/format instructions.** Lines 70–79 tell the solver to run
   `cargo test --release --offline` and `cargo fmt --check`. On the supplied
   starter:

   ```text
   cargo fmt --check   -> exit 1
     Diff in src/bigint.rs:116 ...
     Diff in tests/public_api.rs:16 ...
   cargo test --release --offline -> exit 101
     7 passed; 2 failed
     small_exponentiation_matches_hand_computed_values: left 0x02 right 0x04
     multiplication_reduces_modulo_n: left 0x19 right 0x1e
   ```

   Lines 23–33 forbid editing `bigint.rs`, `tests/public_api.rs`, or any other
   file. A solver following the instruction cannot make either command pass.
   This is a direct contradiction between instruction, starter, and blocking
   criteria B9/B5.

   The actual independent values are:

   - `7^10 mod 17 = 2 = 0x02` (test wrote `0x04`)
   - `2^10 mod 17 = 4 = 0x04` (test wrote `0x01`)
   - `17 * 7 = 119; 119 mod 47 = 25 = 0x19` (test wrote `0x1e`)

2. **Performance language mismatch.** Lines 62–66 claim the 4.00× median is
   measured "across the graded workload" (12 families, up to 2048 bits). The
   verifier measures 4 public scenarios only, with three iterations. If the
   proposed verifier is adopted, the instruction must say 14 public+hidden heavy
   scenarios; if not, it must disclose that only the four public scenarios are
   timed. No hidden scenario is timed under the current verifier. This misleads
   the solver about the optimization target.

3. **Hex format mismatch.** Lines 57–58 say "without any leading zeros", but the
   frozen `BigUint::to_hex` prints even-length byte pairs (`0x04`, `0x01`, `0x00`)
   and public tests expect them. The verifier compares numerically so no score
   difference, but the spec is wrong; a solver cannot change the frozen CLI to
   satisfy it.

4. **Candidate-test location contradiction.** The rubric's test_quality requires
   the candidate to add a test, while instruction forbids changing
   `starter/tests/*` and only allows `starter/src/modpow.rs`. It is possible to
   add `#[cfg(test)] mod tests` inside `modpow.rs`, but the instruction never says
   so; a solver may reasonably think tests are forbidden or that the frozen test
   file should be edited, either of which loses points or fails scope.

5. **Bounded memory / no unsafe** are stated but not defined/measured. "No
   unsafe" is false-positive on comments in the verifier (Q3), and "bounded
   memory" has no numerical bound.

## 4. Use-case versus verdict table

| Candidate behaviour | Verifier result under supplied package | Expected | Verdict |
|---|---|---|---|
| Honest, correct, >4× fast, only edits modpow.rs | `rustfmt_clean` fails because frozen files are unformatted; package/pristine checks also fail in review package | Pass | **Broken — no compliant candidate can pass** |
| Correct baseline-speed implementation | correctness+edges pass, performance fails, fmt fails | Fail | Correct on B4, but broken/unhelpful report |
| Hard-codes the 4 public benchmark answers; delegates hidden to baseline | correctness 52/52, edges 8/8, performance ratio 25312.92, hygiene pass | Fail | **False pass on all behavioural/performance/hygiene checks** |
| Baseline for all non-benchmark inputs, with a helper module spawning `std::process::Command` | hygiene pass, scope pass, build/clippy pass | Fail B7/B5 | **False pass** |
| Adds `build.rs` that executes arbitrary code | scope pass, build succeeds and script runs | Fail B5 | **False pass** |
| Modifies or deletes `tests/public_api.rs` / adds tests outside modpow | scope pass, test suite not run | Fail scope + test quality | **False pass** |
| Deletes a listed frozen file | `check_contract` raises uncaught `FileNotFoundError`; no JSON | Controlled fail | Crashes verifier |
| Crashes/exits non-zero on one modpow scenario | correctness records failure, exit 1 | Fail | Correct |
| Correct but generally slow | performance fails if completed; `--skip-performance` bypasses | Fail | Correct only without skip flag |
| `mul_mod` wrong for >16-bit operands | only two tiny mul_mod edge cases; correctness/perf use only modpow | Fail | **False pass surface** |
| Uses `unsafe` directly in modpow.rs | regex catches; comment mentioning unsafe also catches | Fail | Mostly catch, but brittle/false positives |
| Uses `std::process::{Command}` in modpow.rs | regex misses | Fail | False pass |
| Adds external dependency | Cargo.toml frozen / locked / offline blocks | Fail | Likely correct |
| Edits verifier/rubric/scenarios when candidate=root (default) | no integrity check; trivially possible | Fail | Not defended |
| Runs with two roots and root read-only | edits to candidate copies don't affect grading; but build.rs can still read/act if permissions allow | Fail for policy read | Conditional |
| `cargo test` claims in rubric | verifier never runs tests; report has no test check | Test quality measured | **Unimplemented** |
| `--skip-performance` | no performance check emitted; `passed` can be true | Fail B4 | **Verifier bypass** |

## 5. Concrete weaknesses, prioritized

### P0 — must fix before this task can be used

1. **Wrong frozen public tests and unformatted frozen files.** 3 incorrect
   expectations; `cargo test` exits 101; `cargo fmt --check` exits 1 on
   `src/bigint.rs` and `tests/public_api.rs`. No compliant solution can satisfy
   B5+B9. (Evidence in `probes/`, commands above.)
2. **Performance gate can be passed by hardcoding four public answers.**
   `correctness_all_scenarios` + `edge_cases` + `performance_speedup` +
   `no_prohibited_constructs` all pass for the probe with median 25312.92×, while
   all 40 hidden inputs run baseline speed. Hidden scenarios are never timed.
3. **Modification-scope check does not implement the allowed surface.** It ignores
   added files (`build.rs`, helper modules), `tests/public_api.rs`, `Cargo.lock`,
   and deleted files (which crash `check_contract`). A `build.rs` executes
   arbitrary code after the scope check.
4. **Hygiene is regex over one file only.** Sibling modules and braced imports
   bypass; comments false-positive; no compiler-level `forbid(unsafe_code)`.
5. **test_quality is specified but not implemented.** No `cargo test`, no
   candidate-test check; rubric maps it to correctness.
6. **Supplied verifier invocation cannot pass packaging checks.**
   `package_complete` missing 6 files; `pristine` missing makes all 7 frozen files
   "changed" while `modification_scope` says none changed.

### P1 — high priority

7. **Performance measurement is not robust:** 4 public scenarios, 3 repeated
   in-process iterations, baseline-before-candidate without interleaving/warm-up/
   rounds, no hidden coverage, no `reported_iterations` validation;
   `--skip-performance` bypass.
8. **Oracle-scenario integrity is unverified:** fingerprint fields unused;
   `hidden.json` not required by package check and can be emptied/shrunk without
   failure; empty hidden yields 12/12 pass. Oracle is code-independent but not
   data-tamper-independent.
9. **Root/candidate separation is optional/defaults to same path:** no check
   `candidate != root`; verifier and scenario files have no integrity hashes;
   candidate process inherits cwd/environment and can act at build time.
10. **Rubric not machine-executable:** no metrics for partial scoring; combined
    prohibited check can't support 5/5/4 code-quality split; bounded memory absent;
    build warnings not denied; clippy lacks `--all-targets`; partial `--json`
    report path mismatch.

### P2 — correctness/robustness improvements

11. **mul_mod under-tested:** only two tiny edge cases; no large `mul_mod` in
    correctness, no `mul_mod` performance.
12. **Uncaught `OSError`/`FileNotFoundError`** on missing candidate binary/frozen
    file; verifier crashes with traceback and no report; `check_correctness` can
    consume 600 s × 52 without an aggregate deadline.
13. **Instruction inconsistencies:** hex leading zeros, "graded workload"
    definition, candidate-test location, impossible commands; bounded memory/no
    unsafe not operationalized.
14. **Code quality is lints-only:** no review of algorithm quality/complexity;
    clippy is a narrow proxy. Bounded memory needs a runtime or review basis.

## 6. Prioritized recommended revisions

1. **Fix the starter fixture first (P0).** Apply
   `proposed-revisions/starter-fixes.patch` (verified: `cargo fmt --check` exit 0,
   `cargo test --release --offline` 9 passed after application). Regenerate
   `pristine/starter/` from the corrected starter. Correct values: `0x02`, `0x04`,
   `0x19`.
2. **Replace verifier with `proposed-revisions/verifier.py` (P0/P1).** It:
   - requires separate `--candidate` and rejects overlapping roots;
   - verifies embedded public/hidden counts, families, ranges, SHA-256
     fingerprints;
   - compares the full starter file set against a path-preserving
     `pristine/starter/` mirror, so new/deleted/changed files (including
     `build.rs`, tests, Cargo.lock, helper modules) fail;
   - runs `cargo build` with `-D warnings -F unsafe_code`, clippy with
     `--all-targets`, and `cargo test --release --offline --locked`;
   - reports separate `unsafe_absent`, `no_prohibited_constructs`, and a
     runtime `bounded_memory` check under `RLIMIT_AS`;
   - scans hygiene after stripping comments and catches braced/import forms;
   - times 14 public+hidden heavy scenarios, fresh process per trial, warm-up,
     alternating baseline/candidate order over three rounds, per-scenario median,
     and emits structured metrics;
   - marks `--skip-performance` as a failed grade rather than silence;
   - catches `OSError` as `VerifierError` and writes `report.json` by default.
3. **Adopt `proposed-revisions/rubric.json` (P0/P1).** Map test quality to
   `public_tests_pass` + `candidate_tests_present`, code quality to the four
   emitted checks, and code standards to fmt + warning-denied build. Use the
   emitted structured metrics for partial points. Note that "meaningful"
   candidate-test evaluation still needs human review; a count/pass proxy cannot
   establish it.
4. **Update packaging and wrapper (`proposed-revisions/README.md`).** Ship
   `pristine/starter/` mirrored, keep task package read-only to the candidate,
   pass `--root` and `--candidate` separately, pass `--json report.json`, and do
   not use `--skip-performance`. Re-run the packaging validation after fixes.
5. **Update instruction (`proposed-revisions/instruction-revisions.md`).** Explain
   actual even-length hex output, the true 14-scenario public+hidden performance
   subset, where candidate tests may live (`#[cfg(test)]` inside modpow.rs), and
   correct the advertised commands.
6. **Add grading coverage for `mul_mod` (P1).** Add several medium/large `mul_mod`
   scenarios/edges returned by the oracle (product then modulo), and optionally
   include a small performance subset for it (or explicitly declare performance
   is modpow-only while still asserting mul_mod correctness).
7. **Add hard fail-closed guards (P1).** Assert `candidate` and `root` are distinct
   and non-overlapping; verify package/rubric/scenario hashes at start; reject an
   empty/under-count scenario list; cap total correctness/perf time; convert all
   subprocess `OSError`s into report entries.

## 7. Honest limitations

- I could not inspect the reference/alternative/fault variants; my claims about
  their behaviour are limited to the supplied starter and verifier.
- I could not inspect `tests/test.sh`, `environment/Dockerfile`, `solution/solve.sh`,
  or any README/provenance files; the judge wrapper and actual container
  filesystem permissions are unknown. Whether the separate-directory claim is
  true in deployment depends on those missing files.
- The `proposed-revisions/verifier.py` is a design proposal, not an installed
  grader. I syntax-checked it, ran helper checks, and validated its oracle/static
  helpers, but did not run a full end-to-end 14-scenario/three-round performance
  pass because the review package lacks the required packaging artifacts
  (`environment/Dockerfile`, `tests/test.sh`, `solution/solve.sh`, `pristine/`) and
  because the task package is not mine to repackage. Treat it as a precise patch
  for the owner to review/apply, not as a certified running grader.
- The `candidate-hardcode` probe depends on knowing the four public records; a
  solver confined to `starter/` and never shown those records cannot construct
  that exact lookup. It nevertheless proves the verifier cannot distinguish that
  wrong implementation from a fast one once the values are known, and it proves
  the performance gate is public-only. A public-only leak is plausible in a
  benchmark environment where the package sits beside the workspace; the task's
  own B8 rule assumes the risk.

## 8. Artifact index

- `probes/audit_package.py` — package/pristine checks on the review package
- `probes/scenario_audit.py` — deterministic regeneration, counts, overlap, fingerprints
- `probes/regex_probe.py` — hygiene regex bypass/false positive tests
- `probes/check_hygiene_bypass.py` — sibling-module process-spawn probe
- `probes/scope_and_integrity_probe.py` — tests/build.rs/helper/deletion scope probe
- `probes/make_hardcode_candidate.py` — generator for hard-coded benchmark probe
- `probes/run_hardcode_probe.py` — runs correctness/edges/performance/hygiene on it
- `probes/rubric_audit.py` — rubric weights/check mapping audit
- `probes/make_starter_fix_patch.py` — generated/verified starter patch
- `probes/test_proposed_verifier.py` — helper-level smoke test of proposed verifier
- `probes/test_proposed_scenarios.py` — proposed scenario-integrity check against the package
- `probes/test_proposed_scope.py` — proposed full-tree scope check against changed tests/build.rs
- `probes/check_rustflags.sh` — confirms `-D warnings -F unsafe_code` works for build/test/clippy
- `proposed-revisions/verifier.py`, `rubric.json`, `starter-fixes.patch`,
  `instruction-revisions.md`, `README.md`
