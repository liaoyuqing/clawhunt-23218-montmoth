# MontMoth: a cryptography library performance optimization task

MontMoth is a complete, self contained evaluation task in the Harbor format.
The solver receives a small Rust modular arithmetic library whose
exponentiation is deliberately slow and must replace it with a fast
implementation that keeps the public behaviour and raises the median
throughput by at least a factor of four.

The package ships the task, the environment, the starter project, the
reference solution, a second correct solution with a different method, a black
box verifier, a complete rubric, the blocking criteria, the provenance and
licence records, and the measured evidence of a model trial and of an
independent review of the verifier.

## Layout

```
task.toml                 task configuration, metadata, timeouts, resources
instruction.md            the prompt the solver receives
environment/Dockerfile    the environment the solver works in
tests/test.sh             the verifier entry point, writes the reward file
solution/solve.sh         installs the reference solution and builds it
starter/                  the project the solver receives
  Cargo.toml              crate manifest, no dependency, edition 2021
  Cargo.lock              locked dependency graph
  src/lib.rs              the frozen public interface
  src/bigint.rs           the frozen big integer container
  src/baseline.rs         the frozen slow baseline, the performance reference
  src/bench.rs            the frozen benchmark harness
  src/modpow.rs           the only file the solver may edit
  src/bin/montmoth-cli.rs         the frozen solver facing command line tool
  src/bin/montmoth-baseline-cli.rs the frozen baseline command line tool
  tests/public_api.rs     the frozen public behaviour tests
reference/reference-modpow.rs       the reference solution, Montgomery CIOS
alternative/alternative-modpow.rs   a second correct solution, Barrett based
variants/                          eight deliberately broken implementations
harness/verifier.py       the black box verifier
harness/scenarios.py      the deterministic scenario generator
harness/run_matrix.py     runs the verifier against every shipped candidate
scenarios/public.json     twelve public scenarios
scenarios/hidden.json     forty hidden scenarios
rubric.json               the scoring rubric
BLOCKING_CRITERIA.md      the blocking criteria
PROVENANCE.md             origin, licence and authorisation of every artifact
THIRD_PARTY_NOTICES.md    notices for the tools the task uses
LICENSE                   the MIT licence of this package
docs/evidence/            the measured evidence of this package
```

## Requirements

* Docker, for the environment build and for every measurement.
* The environment image is built from `environment/Dockerfile`. It is based
  on the official Rust 1.83.0 distribution image and adds Clippy, rustfmt and
  the Python 3 standard library.

Build the image:

```
docker build -t montmoth-task-env:1.83.0 -f environment/Dockerfile .
```

The crate itself needs nothing but the Rust standard library. There is no
network access at run time and no dependency to fetch.

## Running the task

### 1. Give the solver the workspace

The solver works in the `starter/` directory. Copy it somewhere writable:

```
cp -r starter /workspace/starter
```

### 2. Run the verifier

The verifier never reads the candidate implementation. It drives the candidate
through the frozen command line interface and compares the answers against an
independent oracle that lives inside the verifier.

```
docker run --rm \
  -v "$PWD:/tests" \
  -v "/workspace:/workspace" \
  -w /tests \
  montmoth-task-env:1.83.0 \
  python3 harness/verifier.py --root /tests --candidate /workspace --json report.json
```

Exit code 0 means every blocking check passed, exit code 1 means at least one
blocking check failed, exit code 2 means the verifier itself could not run.
The machine readable report lists every check with its verdict.

The Harbor entry point wraps the same call and writes the reward file:

```
TASK_ROOT=/tests CANDIDATE_ROOT=/workspace bash tests/test.sh
```

### 3. The reference solution

```
TASK_ROOT=/tests CANDIDATE_ROOT=/workspace bash solution/solve.sh
```

## The individual checks

| Check | What it proves |
| --- | --- |
| `package_complete` | every artifact of the task package is present |
| `frozen_contract_intact` | every file outside the allowed surface is byte for byte unchanged |
| `modification_scope` | only `starter/src/modpow.rs` was rewritten and only `starter/tests/` files were added |
| `build_release` | the candidate builds in release mode |
| `clippy_clean` | clippy reports no warning with warnings denied |
| `rustfmt_clean` | rustfmt reports no formatting difference |
| `correctness_all_scenarios` | 52 graded scenarios match the oracle |
| `edge_cases` | the 8 documented edge cases behave as specified |
| `performance_speedup` | the median throughput ratio reaches 4.00 |
| `no_prohibited_constructs` | no unsafe, no subprocess, no external crate |

## The graded workload

`harness/scenarios.py` generates the workload from the fixed seed 20261228.
Twelve scenario families cover the three bit modulus, the sixty four bit
modulus, the five hundred twelve bit modulus, the two thousand forty eight bit
modulus, the all ones base, the base equal to the modulus minus one, the zero
base, the unit base, the zero exponent, the unit exponent, the exponent equal
to the modulus minus two, and the modulus close to a power of two.

Regenerate and compare:

```
python3 harness/scenarios.py
```

The digest of each scenario file is recorded in `docs/evidence/SHA256SUMS.txt`
so a reviewer can confirm that the workload did not change.

## The candidate matrix

`harness/run_matrix.py` runs the verifier against every shipped candidate and
writes one report per candidate:

```
docker run --rm -v "$PWD:/w" -w /w montmoth-task-env:1.83.0 \
  python3 harness/run_matrix.py --root /w --workdir /w/evidence/matrix
```

The expected outcome is that the reference solution and the alternative
solution pass, that the shipped starter fails, and that each of the eight
fault injected variants is caught. The measured outcome is recorded in
`docs/evidence/matrix-summary.json`.

## Rubric

`rubric.json` carries six criteria worth 100 points in total: correctness 28,
performance 26, code quality 14, test quality 14, modification scope 9 and
code standards 9. Every criterion names the verifier check it is scored by,
so the rubric is executable rather than descriptive. The blocking criteria are
listed in `BLOCKING_CRITERIA.md`.

## Evidence

`docs/evidence/` holds the measured logs of this package:

* the verifier report of the reference solution,
* the verifier report of the alternative solution,
* the verifier report of the shipped starter,
* the verifier report of every fault injected variant,
* the summary of the whole matrix,
* the model trial with the raw solver output and the independent scoring,
* the independent review of the verifier with the findings and the revisions,
* the digest of every shipped file.

## Licence and provenance

The package is MIT licensed, see `LICENSE`. Every artifact was written from
scratch for this task, the scenario files are generated from a fixed seed and
contain only random integers, and no production data, personal data, key or
credential appears anywhere. `PROVENANCE.md` records the origin and the
authorisation of every file, `THIRD_PARTY_NOTICES.md` covers the tools that
the task uses.
