# Candidate matrix, measured

Every row is one real run of `harness/verifier.py` against one candidate
workspace, inside the task environment image `montmoth-task-env:1.83.0`.
The raw reports are the files next to this document, one JSON report per
candidate, and `matrix-summary.json` is the machine readable index.

The exit code is the exit code of the verifier process, 0 when every blocking
check passed and 1 when at least one blocking check failed. The throughput
ratio is the median throughput of the candidate divided by the median
throughput of the frozen baseline, over the four heavy scenarios of the
public workload. The performance goal is a ratio of at least 4.00.

| Candidate | Verdict | Verifier exit | Duration | Throughput ratio | Failed checks |
| --- | --- | --- | --- | --- | --- |
| `starter` | FAIL | 1 | 104.109 s | 1.01 | modification_scope, performance_speedup |
| `reference` | PASS | 0 | 58.107 s | 285.09 | none |
| `alternative` | PASS | 0 | 61.288 s | 109.76 | none |
| `v1_n0inv_low_bits_wrong` | FAIL | 1 | 52.919 s | 348.41 | correctness_all_scenarios, edge_cases |
| `v2_cios_carry_lost` | FAIL | 1 | 57.674 s | 378.15 | correctness_all_scenarios |
| `v3_missing_final_subtraction` | FAIL | 1 | 60.718 s | 327.41 | clippy_clean, correctness_all_scenarios |
| `v4_window_table_missing_odd_powers` | FAIL | 1 | 61.166 s | 269.94 | clippy_clean, correctness_all_scenarios, edge_cases |
| `v5_leading_zero_exponent_bits` | FAIL | 1 | 3.055 s | n/a | build_release |
| `v6_zero_exponent_returns_zero` | FAIL | 1 | 57.825 s | 295.88 | correctness_all_scenarios, edge_cases |
| `v7_unit_modulus_returns_one` | FAIL | 1 | 61.011 s | 286.74 | edge_cases |
| `v8_limb_overflow_wraparound` | FAIL | 1 | 44.435 s | 347.74 | correctness_all_scenarios |

## How to read the table

* `reference` and `alternative` are two correct implementations. They pass
  every blocking check, which shows that the verifier accepts any correct
  implementation and does not bind itself to one particular method.
* `starter` is the shipped slow baseline. It is correct, so it passes the
  correctness checks, but it is not rewritten and it is not fast enough, so it
  fails the scope check and the performance check. That is the contract the
  task asks the solver to satisfy.
* The eight `v*` candidates are the fault injected variants. Each one
  breaks a single property of the reference implementation, and each one is
  caught. The report shows which check caught it.

## The faults and how they were caught

| Variant | Injected fault | Caught by |
| --- | --- | --- |
| `v1_n0inv_low_bits_wrong` | the Montgomery constant is derived from a corrupted low word, so the inverse is wrong | `correctness_all_scenarios`, `edge_cases` |
| `v2_cios_carry_lost` | the carry out of the last limb of the accumulation is dropped | `correctness_all_scenarios` |
| `v3_missing_final_subtraction` | the conditional subtraction of the modulus after the reduction is skipped | `clippy_clean`, `correctness_all_scenarios` |
| `v4_window_table_missing_odd_powers` | the window table stops after the second entry, so odd window digits have no precomputed power | `clippy_clean`, `correctness_all_scenarios`, `edge_cases` |
| `v5_leading_zero_exponent_bits` | the exponent is treated as having a fixed 2048 bit width | `build_release` |
| `v6_zero_exponent_returns_zero` | a zero exponent returns zero instead of one modulo the modulus | `correctness_all_scenarios`, `edge_cases` |
| `v7_unit_modulus_returns_one` | a modulus of one returns one instead of zero | `edge_cases` |
| `v8_limb_overflow_wraparound` | the wide accumulator wraps around instead of carrying | `correctness_all_scenarios` |

## Reproduction

```
docker build -t montmoth-task-env:1.83.0 -f environment/Dockerfile .
docker run --rm -v "$PWD:/w" -w /w montmoth-task-env:1.83.0 \
  python3 harness/run_matrix.py --root /w --workdir /w/evidence/matrix
```
