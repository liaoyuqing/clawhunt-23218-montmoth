# Evidence

Every number in this package comes from a run that is reproducible from this
repository. This document lists what is here and how to regenerate it.

## Contents

| Path | What it is |
| --- | --- |
| `MATRIX.md` | the candidate matrix, one measured verifier run per candidate, with the throughput ratio and the failing checks of every fault injected variant |
| `reports/` | the raw JSON verifier report of every matrix candidate, one file each, plus `matrix-summary.json` |
| `model-trial/MODEL-TRIAL.md` | the model trial: the model identity, what it produced, and the independent scoring of its submission |
| `model-trial/TRIAL_REPORT.md` | the raw report the model wrote itself, with its verbatim build and test output |
| `model-trial/independent-scoring.json` | the raw verifier report of the model trial solution, scored by the reviewing agent |
| `model-trial/candidate/` | the two files the model wrote, kept verbatim |
| `model-trial/bench_out2.txt`, `model-trial/bench_cmd2.sh` | the model own benchmark measurements and the script that produced them |
| `independent-review/INDEPENDENT_REVIEW.md` | the independent review of the verifier, written by a reviewer who did not see the reference solution, the alternative solution or the fault variants |
| `independent-review/probes/` | the scripts the reviewer used to test its hypotheses, including the proof that a hard-coding candidate could previously pass |
| `SHA256SUMS.txt` | the SHA-256 digest of every shipped file |

## Regenerating the matrix

```
docker build -t montmoth-task-env:1.83.0 -f environment/Dockerfile .
docker run --rm -v "$PWD:/w" -v "$PWD/../candidates:/cand" -w /w montmoth-task-env:1.83.0 \
  python3 harness/run_matrix.py --root /w --workdir /cand
```

The candidate workspaces must live outside the task package tree. The verifier
refuses to run when the candidate workspace and the task package are the same
tree or when one contains the other, so the two are always mounted from
different directories.

Each candidate takes roughly four minutes, because the frozen baseline needs
about two and a half seconds for a single 2048 bit exponentiation and the
performance check measures both binaries over 18 scenarios in three rounds
with a fresh process per trial.

## Regenerating the scenario files

```
python3 harness/scenarios.py
```

The digests of the two scenario files are pinned in `SHA256SUMS.txt` and are
checked by the verifier at the start of every run.
