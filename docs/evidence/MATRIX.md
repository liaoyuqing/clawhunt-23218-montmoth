# Candidate matrix, measured

Every row is one real run of `harness/verifier.py` against one candidate
workspace, inside the task environment image `montmoth-task-env:1.83.0`.
The raw reports are the files next to this document, one JSON report per
candidate, and `matrix-summary.json` is the machine readable index.

The exit code is the exit code of the verifier process: 0 when every blocking
check passed and 1 when at least one blocking check failed. The throughput
ratio is the median per-scenario throughput of the candidate divided by that of
the frozen baseline, over the 18 public and hidden performance scenarios, with
three fresh-process rounds per scenario. The performance goal is a ratio of at
least 4.00.

| Candidate | Verdict | Verifier exit | Duration (s) | Throughput ratio | Failed blocking checks |
| --- | --- | --- | --- | --- | --- |
| `starter` | FAIL | 1 | 363.8 | 1.07 | performance_speedup |
| `reference` | PASS | 0 | 187.3 | 279.45 | none |
| `alternative` | PASS | 0 | 224.7 | 85.89 | none |
| `v1_n0inv_low_bits_wrong` | FAIL | 1 | 223.3 | 278.55 | public_tests_pass, correctness_all_scenarios, edge_cases |
| `v2_cios_carry_lost` | FAIL | 1 | 263.9 | 312.28 | public_tests_pass, correctness_all_scenarios |
| `v3_missing_final_subtraction` | FAIL | 1 | 217.0 | 224.48 | clippy_clean, public_tests_pass, correctness_all_scenarios |
| `v4_window_table_missing_odd_powers` | FAIL | 1 | 256.1 | 291.69 | clippy_clean, public_tests_pass, correctness_all_scenarios, edge_cases |
| `v5_leading_zero_exponent_bits` | FAIL | 1 | 3.1 | n/a | build_release |
| `v6_zero_exponent_returns_zero` | FAIL | 1 | 187.1 | 269.97 | public_tests_pass, correctness_all_scenarios, edge_cases |
| `v7_unit_modulus_returns_one` | FAIL | 1 | 224.1 | 257.12 | public_tests_pass, edge_cases |
| `v8_limb_overflow_wraparound` | FAIL | 1 | 224.5 | 376.91 | public_tests_pass, correctness_all_scenarios |

All candidates except `reference` and `alternative` also show the
non-blocking `candidate_tests_present` check as failed, because they ship no
test of their own beyond the nine fixed public tests. That check only affects
the `test_quality` rubric points and never makes the task fail.

## How to read the table

* `reference` and `alternative` are two correct implementations with different
  methods. Both pass every blocking check and the full 14 test points, which
  shows that the verifier accepts any correct implementation and does not bind
  itself to one particular method.
* `starter` is the shipped slow baseline. It is correct, it passes the public
  suite, and it is not fast enough: the performance gate fails at a ratio of
  1.07 against the required 4.00. That is the contract the task asks the solver
  to meet.
* The eight `v*` candidates are the fault injected variants. Each one breaks a
  single property of the reference implementation, and each one is caught.

## The faults and how they were caught

| Variant | Injected fault | Caught by |
| --- | --- | --- |
| `starter` | shipped slow baseline, not rewritten | performance_speedup (ratio 1.07), plus the non-blocking candidate_tests_present |
| `reference` | Montgomery CIOS reference solution with its own tests | none; all 15 checks pass |
| `alternative` | Barrett reduction alternative with its own tests | none; all 15 checks pass |
| `v1_n0inv_low_bits_wrong` | Montgomery constant derived from a corrupted low word | correctness 44/52 fail, edge_cases 4/8 fail, public_tests_pass |
| `v2_cios_carry_lost` | carry out of the last limb of the accumulation dropped | correctness fails, public_tests_pass |
| `v3_missing_final_subtraction` | conditional subtraction of the modulus after reduction skipped | correctness fails, clippy_clean, public_tests_pass |
| `v4_window_table_missing_odd_powers` | window table stops after the second entry | correctness fails, edge_cases, clippy_clean, public_tests_pass |
| `v5_leading_zero_exponent_bits` | exponent treated as fixed 2048 bit width | build_release fails (does not compile) |
| `v6_zero_exponent_returns_zero` | zero exponent returns zero instead of one | correctness 4/52 fail, edge_cases (zero_exponent) |
| `v7_unit_modulus_returns_one` | unit modulus returns one instead of zero | edge_cases (unit_modulus) |
| `v8_limb_overflow_wraparound` | wide accumulator wraps instead of carrying | correctness 39/52 fail, public_tests_pass |

## Reproduction

```
docker build -t montmoth-task-env:1.83.0 -f environment/Dockerfile .
mkdir -p ../candidates
docker run --rm -v "$PWD:/w" -v "$PWD/../candidates:/cand" -w /w montmoth-task-env:1.83.0 \
  python3 harness/run_matrix.py --root /w --workdir /cand
```

Each candidate takes roughly three to six minutes, because the frozen baseline
needs about two and a half seconds for a single 2048 bit exponentiation and the
performance gate measures both binaries over 18 scenarios in three rounds with
a fresh process per trial.
