#!/bin/bash
# Reference solution for the MontMoth task.
#
# The script installs the reference implementation of the fast modular
# exponentiation into the single file the solver is allowed to edit, and the
# behaviour tests that the reference solution ships with.
set -euo pipefail

TASK_ROOT="${TASK_ROOT:-/tests}"
CANDIDATE_ROOT="${CANDIDATE_ROOT:-/workspace}"

cp "${TASK_ROOT}/reference/reference-modpow.rs" \
   "${CANDIDATE_ROOT}/starter/src/modpow.rs"
cp "${TASK_ROOT}/reference/reference-tests.rs" \
   "${CANDIDATE_ROOT}/starter/tests/reference-tests.rs"

cd "${CANDIDATE_ROOT}/starter"
cargo build --release --offline
cargo test --release --offline
