# Model trial, measured

A strong model was given the task and asked to solve it. The model worked
without any access to the reference solution, to the alternative solution and
to the fault injected variants.

## Identity of the model

* Provider: `caa-minimax`
* Model: `DeepSeek-Flash`
* Version string: none is exposed by the harness
* Attempt window: 2026-12-28 16:41 UTC to 17:47 UTC, about 66 minutes
* Subagent session id: `4deddfcb-06c5-480e-8e7e-4c2055c10c22`

The model read its own identity out of its session record rather than being
told, so the values above are the ones the harness actually used for the
request. The full raw report of the attempt is `TRIAL_REPORT.md` in this
directory, including the verbatim build and test output and the model own
benchmark measurements.

## What the model produced

* `candidate/modpow.rs`, a Montgomery implementation: coarsely integrated
  operand scanning multiplication over 64 bit limbs, a four bit fixed window
  exponentiation, and scalar fast paths for one and two limb moduli.
* `candidate/fast_path.rs`, seven behaviour tests of its own.
* `TRIAL_REPORT.md`, its own report with the measured numbers.

The model reported that it hit and fixed a wrong radix square in the 64 bit
scalar path, and that it used differential testing against an independent
JavaScript big integer reference over 481 random cases to find it.

## Independent scoring

The submitted solution was then scored by the task verifier, run by the
reviewing agent, not by the model. The verdict is in
`independent-scoring.json`, the raw verifier report.

| Check | Verdict | Detail |
| --- | --- | --- |
| `package_complete` | pass | missing artifacts: none |
| `scenario_integrity` | pass | scenario files verified |
| `frozen_contract_intact` | pass | missing: none; changed: none |
| `modification_scope` | pass | files outside allowed surface: missing=none changed=none added=none symlinks=none; allowed=rewrite starter/src/modpow.rs and add files under starter/tests/; modpow_present=True |
| `build_release` | pass | cargo build --release -D warnings -F unsafe_code exit=0 |
| `clippy_clean` | pass | cargo clippy --all-targets -D warnings exit=0 |
| `rustfmt_clean` | pass | cargo fmt --check exit=0 |
| `public_tests_pass` | pass | cargo test --release exit=0 |
| `candidate_tests_present` | pass | 16 tests listed; at least 10 required (fixed public suite has 9) |
| `correctness_all_scenarios` | pass | 52 scenarios checked, 52 passed, 0 failures |
| `edge_cases` | pass | 8 edge cases checked, 8 passed, 0 failures |
| `performance_speedup` | pass | median per-scenario throughput ratio 269.87 against 4.00 over 18 public+hidden scenarios, 3 fresh-process rounds |
| `bounded_memory` | pass | 3 maximum-size calls under RLIMIT_AS=268435456 bytes exit=0 |
| `unsafe_absent` | pass | unsafe tokens: 0 across 3 candidate source files |
| `no_prohibited_constructs` | pass | prohibited constructs found: none |

The performance gate reports a median per-scenario throughput ratio of
**269.87** against the required factor of
4.00, measured over 18 public and hidden
scenarios with three fresh process rounds each.

## Honest limits of this trial

* The model never saw the graded workload, so its own speedup numbers are
  exploratory probes. The number quoted above is the verifier measurement, not
  the model own number.
* The model found the three wrong hand-computed expectations in the shipped
  public test suite and reported them, but could not repair them because the
  file is frozen. The task package in this repository already carries the
  corrected values, which is why `public_tests_pass` is green here.
* The trial is a single attempt by one model on one machine. It is evidence
  that the task is solvable by a strong model and that the verifier accepts a
  solution the model wrote itself, not a statistical claim about model
  performance.
