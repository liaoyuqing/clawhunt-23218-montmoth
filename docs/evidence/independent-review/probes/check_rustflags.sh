#!/bin/sh
set -u
cd /w/probes/starter-baseline || exit 1
export RUSTFLAGS='-D warnings -F unsafe_code'
echo BUILD
cargo build --release --offline --locked 2>&1 | tail -8
echo BUILD_RC=$?
echo TEST_BUILD
cargo test --release --offline --locked --no-run 2>&1 | tail -10
echo TEST_BUILD_RC=$?
echo CLIPPY
cargo clippy --release --offline --locked --all-targets -- -D warnings 2>&1 | tail -8
echo CLIPPY_RC=$?
