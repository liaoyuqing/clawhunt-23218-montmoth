# MontMoth: a cryptography library performance optimization task

MontMoth is a complete, self contained evaluation task in the Harbor format.
The solver receives a small Rust modular arithmetic library whose
exponentiation is deliberately slow and must replace it with a fast
implementation that keeps the public behaviour and raises the median
throughput by at least a factor of four.

The package ships the task, the environment, the starter project, the reference
solution, a second correct solution with a different method, a black box
verifier, a complete rubric, the blocking criteria, the provenance and licence
records, and the measured evidence of a model trial and of an independent
review of the verifier.

## Layout

```
task.toml                 task configuration, metadata, timeouts, resources
instruction.md            the prompt the solver receives
environment/Dockerfile    the environment the solver works in
tests/test.sh             the verifier entry point, writes the reward file
solution/solve.sh         installs the reference solution, its tests, and builds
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
pristine/starter/         byte for byte mirror of the starter tree, the reference
                          used for the frozen file comparison
reference/reference-modpow.rs       the reference solution, Montgomery CIOS
reference/reference-tests.rs        the behaviour tests of the reference solution
alternative/alternative-modpow.rs   a second correct solution, Barrett based
alternative/alternative-tests.rs    the behaviour tests of the alternative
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

## What the solver may change

The solver rewrites `starter/src/modpow.rs`. It may also add test files under
`starter/tests/` or unit tests inside `starter/src/modpow.rs`. Every other
file of `starter/` is frozen and compared byte for byte against
`pristine/starter/`.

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

The solver works in the `starter/` directory. Copy it somewhere writable,
outside the task package tree:

```
mkdir -p ../candidate && cp -r starter ../candidate/starter
```

### 2. Run the verifier

The verifier never reads the candidate implementation. It drives the candidate
through the frozen command line interface and compares the answers against an
independent oracle that lives inside the verifier. The candidate workspace and
the task package must be two separate trees; the verifier refuses to run when
they overlap.

```
docker run --rm \\
  -v "$PWD:/tests" \\
  -v "$PWD/../candidate:/candidate" \\
  -w /tests \\
  montmoth-task-env:1.83.0 \\
  python3 harness/verifier.py --root /tests --candidate /candidate --json report.json
```

Exit code 0 means every blocking check passed, exit code 1 means at least one
blocking check failed, exit code 2 means the verifier itself could not run.
The machine readable report lists every check with its verdict and its
metrics.

The Harbor entry point wraps the same call and writes the reward file:

```
TASK_ROOT=/tests CANDIDATE_ROOT=/workspace bash tests/test.sh
```

### 3. The reference solution

```
TASK_ROOT=/tests CANDIDATE_ROOT=/workspace bash solution/solve.sh
```

## The individual checks

| Check | Blocking | What it proves |
| --- | --- | --- |
| `package_complete` | yes | every artifact of the task package is present |
| `scenario_integrity` | yes | the two scenario files keep their count, families and SHA-256 fingerprint |
| `frozen_contract_intact` | yes | no frozen file changed or was removed |
| `modification_scope` | yes | only `starter/src/modpow.rs` was rewritten and only `starter/tests/` files were added |
| `build_release` | yes | the candidate builds in release mode with `-D warnings -F unsafe_code` |
| `clippy_clean` | yes | clippy reports no warning over all targets with warnings denied |
| `rustfmt_clean` | yes | rustfmt reports no formatting difference |
| `public_tests_pass` | yes | the shipped public test suite still passes |
| `candidate_tests_present` | no | the candidate added at least one test of its own; earns `test_quality` points |
| `correctness_all_scenarios` | yes | 52 graded scenarios match the oracle |
| `edge_cases` | yes | the 8 documented edge cases behave as specified |
| `performance_speedup` | yes | the median per-scenario throughput ratio reaches 4.00 over 18 public and hidden scenarios |
| `bounded_memory` | yes | three maximum-size calls complete under an address space limit |
| `unsafe_absent` | yes | the candidate sources contain no `unsafe` |
| `no_prohibited_constructs` | yes | no subprocess, socket, file or environment access and no external crate |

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
and is checked by the verifier at the start of every run, so a reviewer can
confirm that the workload did not change.

The performance gate uses the eighteen scenarios of the medium, large,
all-ones-base and near-power-of-two families from both the public and the
hidden set. Each trial is a fresh command line process, the verifier warms
both binaries, alternates their order across three rounds and compares the
candidate against the frozen baseline on identical operands.

## The candidate matrix

`harness/run_matrix.py` runs the verifier against every shipped candidate and
writes one report per candidate. The candidate workspaces are created outside
the task package, so the two trees stay separate:

```
docker run --rm -v "$PWD:/w" -v "$PWD/../candidates:/cand" -w /w \\
  montmoth-task-env:1.83.0 \\
  python3 harness/run_matrix.py --root /w --workdir /cand
```

The expected outcome is that the reference solution and the alternative
solution pass, that the shipped starter fails the performance gate, and that
each of the eight fault injected variants is caught. The measured outcome is
recorded in `docs/evidence/MATRIX.md` and in the raw reports next to it.

## Rubric

`rubric.json` carries six criteria worth 100 points in total: correctness 28,
performance 26, code quality 14, test quality 14, modification scope 9 and
code standards 9. Every criterion names the verifier check it is scored by,
so the rubric is executable rather than descriptive. Five criteria are
blocking. `test_quality` is scoring only: a candidate that passes every
blocking criterion but adds no test of its own still passes the task and simply
loses those points. The blocking criteria are listed in
`BLOCKING_CRITERIA.md`.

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
