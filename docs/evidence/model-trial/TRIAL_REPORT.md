# TRIAL_REPORT — MontMoth modular exponentiation trial

Task: delivery-23218 / trial-solver (subagent of agent delivery-23218).
Workspace: `<task-work>/trial`.

## Model identity

- Provider: `caa-minimax`
- Model name: `DeepSeek-Flash`
- Version string: none exposed. The DSH session log has only the two strings above; no separate version field exists in the `model/selection` / `request/header` records I could read.

The task prompt did not itself state a model name. I read the identity from my own DSH session record file:
`<agent-home>/sessions\--E-AI~63A5~5355--\4deddfcb-06c5-480e-8e7e-4c2055c10c22\session.v4.jsonl.zstd`
(event `model/selection` seq 6 `{"provider":"caa-minimax","model":"DeepSeek-Flash"}`, and the `request/header` config for every step). The log also contains an earlier `model/selection` seq 1 record naming `MiniMax-M3.1-Flash` 65 ms before the seq 6 record; the request header actually used for the first request is `{"provider":"caa-minimax","model":"DeepSeek-Flash","maxTokens":128000,"reasoningEffort":"max"}`. I report the header model as the identity in effect.

## UTC date and time of the attempt

- Session record created: 2026-12-28T16:41:21Z (epoch 1798476081613).
- First model-visible step: 2026-12-28T16:41:45Z (sampled `Time sampled while preparing turn 1, step 1: 2026-12-29T00:41:45+08:00[Asia/Shanghai]` = 16:41:45Z).
- Report written: 2026-12-28T17:47Z (Asia/Shanghai 2026-12-29 01:47).
- Work therefore spans 2026-12-28 16:41 UTC to 17:47 UTC (about 66 minutes).

## Session / request identifier

- DSH session id for this subagent: `4deddfcb-06c5-480e-8e7e-4c2055c10c22` (from the session record `id`, `origin: subagent`, label `Model trial: solve MontMoth task`).
- Parent session id: `d687b075-2b1c-4f34-9a9d-ecd1a5f84ce4` (session record `parentSession`; identical to `the parent session id file`, which is the parent-written file).
- A separate HTTP request id: none exposed to me. The harness shows no request id field in model-visible context.

## Algorithm implemented and why

`starter/src/modpow.rs` was replaced with a Montgomery-arithmetic implementation (no `unsafe`, no external crates, no I/O):

- **Montgomery multiplication, CIOS, on u64 limbs.** The modulus is odd by contract. I convert its little-endian u32 `BigUint` limbs to u64 limbs pairs and run the coarsely-integrated operand scanning loop over `t[0..l+2]`: multiply-add `a[j]*b[i]`, then reduce by `m = t[0]*n' mod 2^64` with `n' = -n^{-1} mod 2^64`, obtained by Newton iteration `x *= 2 - n0*x` (6 rounds). The final conditional subtraction uses the top word. Handles up to 2048 bits (32 u64 limbs).
- **R^2 mod n** is computed by repeated modular doubling (128·L doublings starting from 1); no division is used. `1` in Montgomery form is `mont_mul(1, R^2)`.
- **Fixed-window exponentiation, window = 4 bits.** Precompute a 16-entry table of Montgomery-form powers; scan the exponent from the top nibble down doing 4 squarings and one multiply per nibble (skipped when nibble 0); convert back by multiplying by plain 1. This replaces the baseline square-and-multiply bit loop and cuts the multiply count to ~1/4.5 for random exponents.
- **Small-modulus scalar fast paths.** For a one-limb (<=32 bit) modulus use a 32-bit Montgomery multiply in u64 (`mont_mul32`, R = 2^32, `mont_inv32`); for a two-limb (<=64 bit) modulus use a 64-bit Montgomery multiply in u128 (`mont_mul64`, R = 2^64, `mont_inv64`). Both use the same 4-bit window and a `reduce_limbs_u128` base reduction. These avoid heap-heavy big-int work on the tiny graded scenarios.
- **`mul_mod`** also has 1-limb / 2-limb / general Montgomery paths (input is reduced with a simple bitwise `rem_u64` helper instead of the frozen `divmod`, whose bit-by-bit long division is the baseline bottleneck).
- **Why chosen**: avoiding division (Montgomery reduction is multiply+shift only) is the classic way to make modular exponentiation fast; 64-bit limbs with u128 intermediates let the compiler emit native wide multiply; a window saves 4x of multiplications versus bit-by-bit square-and-multiply; the scalar paths keep small moduli cheap. All memory is bounded, allocations are per-call Vecs from the same public `BigUint` representation.

## Raw build and test output (verbatim)

Command (`starter` mounted at `/w`):

```
docker run --rm -v <task-work>/trial\starter:/w -w /w montmoth-task-env:1.83.0 sh -c "cargo build --release --offline 2>&1 | tail -20"
```

Output after a fresh compile (a later incremental rebuild printed only the `Finished` line):

```
   Compiling montmoth v0.1.0 (/w)
    Finished `release` profile [optimized] target(s) in 19.13s
```

Command:

```
docker run --rm -v <task-work>/trial\starter:/w -w /w montmoth-task-env:1.83.0 sh -c "cargo test --release --offline 2>&1"
```

Output (exit status 101 — FULL VERBATIM, including the two failures of the shipped `tests/public_api.rs` described under Difficulties):

```
    Finished `release` profile [optimized] target(s) in 0.60s
     Running unittests src/lib.rs (target/release/deps/montmoth-9f7e8b99ddcc77e2)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/bin/montmoth-baseline-cli.rs (target/release/deps/montmoth_baseline_cli-2f50b8593da7cde7)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/bin/montmoth-cli.rs (target/release/deps/montmoth_cli-19426ab4d470ed10)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/fast_path.rs (target/release/deps/fast_path-d502e532e4aa383f)

running 7 tests
test one_limb_modulus_fast_path_matches_known_value ... ok
test four_limb_modulus_general_path_matches_known_value ... ok
test fixed_window_block_boundaries_are_handled ... ok
test small_modulus_paths_handle_zero_exponent ... ok
test three_limb_modulus_uses_general_montgomery_path ... ok
test two_limb_modulus_fast_path_matches_known_value ... ok
test twenty_four_limb_modulus_path_matches_baseline ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/public_api.rs (target/release/deps/public_api-71fafc25c1ce0643)

running 9 tests
test base_equal_to_modulus_minus_one_alternates ... ok
test base_equal_to_modulus_yields_zero ... ok
test fermat_little_theorem_holds_for_a_prime_modulus ... ok
test exponent_with_high_bit_only_is_handled ... ok
test zero_exponent_yields_one_modulo_n ... ok
test unit_modulus_yields_zero ... ok
test small_exponentiation_matches_hand_computed_values ... FAILED
test multiplication_reduces_modulo_n ... FAILED
test large_operands_are_reduced_correctly ... ok

failures:

---- small_exponentiation_matches_hand_computed_values stdout ----
thread 'small_exponentiation_matches_hand_computed_values' panicked at tests/public_api.rs:18:5:
assertion `left == right` failed
  left: "0x02"
 right: "0x04"

---- multiplication_reduces_modulo_n stdout ----
thread 'multiplication_reduces_modulo_n' panicked at tests/public_api.rs:55:5:
assertion `left == right` failed
  left: "0x19"
 right: "0x1e"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    multiplication_reduces_modulo_n
    small_exponentiation_matches_hand_computed_values

test result: FAILED. 7 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test public_api`
```

Command:

```
docker run --rm -v <task-work>/trial\starter:/w -w /w montmoth-task-env:1.83.0 sh -c "cargo clippy --release --offline --all-targets -- -D warnings 2>&1 | tail -30"
```

Output (exit 0):

```
    Checking montmoth v0.1.0 (/w)
    Finished `release` profile [optimized] target(s) in 1.00s
```

`cargo fmt --check` is not clean globally in the shipped tree: it reports diffs in frozen `src/bigint.rs` and in shipped `tests/public_api.rs` (pre-existing formatting, untouched by me). Both files I wrote/changed (`src/modpow.rs`, `tests/fast_path.rs`) pass `rustfmt --edition 2021 --check` (I ran rustfmt on them only). I did not reformat frozen files.

`./target/release/montmoth-cli selftest` prints:

```
selftest 3^5 mod 7 = 0x05
SELFTEST OK
```

## Measured speedup versus baseline

I could not see the grader's fixed-seed workload, so I measured my own probe set through the frozen CLI (`bench` subcommand uses the frozen `bench::measure`). The inputs: for each size I generated one pseudo-random odd n with top bit set (xorshift32 seed `0xABCDEF + i*104729`), a random a < n, and a random 2048-bit exponent e. The exact script did, per size, `echo SIZE <bits>; ./target/release/montmoth-cli bench 0x<n> 0x<a> 0x<e> <iters>; ./target/release/montmoth-baseline-cli bench 0x<n> 0x<a> 0x<e> <iters>` where the candidate iters are 20000 (3,8,16,32), 10000 (64), 5000 (128), 2000 (256), 500 (512), 100 (1024), 20 (2048) and baseline iters were 100,100,100,100,50,25,10,3,1,1 (smaller counts because baseline is slow). The exact script is saved at `_trial\_scratch-solver\bench_cmd2.sh`; the invocation was:

```
docker run --rm -v <task-work>/trial\starter:/w -v <task-work>/trial\_scratch-solver:/s -w /w montmoth-task-env:1.83.0 sh -c "$(cat /s/bench_cmd2.sh)"
```

(i.e. the saved script was passed as the `sh -c` argument; its full text contains the 10 `echo SIZE ...; ./target/release/montmoth-cli bench ...; ./target/release/montmoth-baseline-cli bench ...` lines quoted above). The raw output is saved at `_trial\_scratch-solver\bench_out2.txt`.

Raw `iters ns` pairs (candidate row first, baseline second), as printed:

```
SIZE 3
20000 440260702
100 30432143
SIZE 8
20000 417799009
100 221687975
SIZE 16
20000 406555375
100 454580378
SIZE 32
20000 394576563
100 991155611
SIZE 64
10000 238986947
50 1246015456
SIZE 128
5000 1096515106
25 1095922260
SIZE 256
2000 467490744
10 770227541
SIZE 512
500 291262188
3 710502238
SIZE 1024
100 270540065
1 767830006
SIZE 2048
20 231750255
1 2682924302
```

Derived per-op table (ns/op = total_ns / iters; speedup = baseline ns/op / candidate ns/op):

| modulus bits | candidate ns/op | baseline ns/op | speedup |
|---:|---:|---:|---:|
| 3 | 22013 | 304321 | 13.82 |
| 8 | 20890 | 2216880 | 106.12 |
| 16 | 20328 | 4545804 | 223.63 |
| 32 | 19729 | 9911556 | 502.39 |
| 64 | 23899 | 24920309 | 1042.75 |
| 128 | 219303 | 43836890 | 199.89 |
| 256 | 233745 | 77022754 | 329.52 |
| 512 | 582524 | 236834079 | 406.57 |
| 1024 | 2705401 | 767830006 | 283.81 |
| 2048 | 11587513 | 2682924302 | 231.54 |

Across these 10 probe families: median speedup 257.67x, minimum 13.82x, maximum 1042.75x (raw, unrounded: median 257.67480544036187).

A second probe set (same construction but with exponents of the same bit size as the modulus, and baseline iters 1/50 of candidate) gave median 223.34x, min 7.80x, max 1465.64x — same qualitative picture. These are exploratory numbers from single, non-repeated runs on a busy machine (other tasks were running), not grader numbers. The grader's fixed-seed 12-family workload was not accessible to me, so I cannot claim its exact median; this probe shows every measured family is well above 4x.

## Difficulties, corner cases, bugs hit and fixed

- **Shipped `tests/public_api.rs` has wrong hand-computed expectations** (observed, not fixed by me because it is a shipped frozen file): `small_exponentiation_matches_hand_computed_values` expects `7^10 mod 17 = 0x04` but the true value is `0x02`; it also expects `2^10 mod 17 = 0x01` where the true value is `0x04`; `multiplication_reduces_modulo_n` expects `17*7 mod 47 = 0x1e` where the true value is `0x19`. The shipped baseline fails the same two tests on a pristine copy (I copied the starter before editing to a temp dir and got the same 7 passed / 2 failed), and `montmoth-baseline-cli modpow 0x07 0x0a 0x11` prints `0x02`. So `cargo test --release --offline` exits 101 on ANY correct implementation and on the baseline; my fast-path tests pass. `the parent progress note` (parent file) says the repo copy of these three values was corrected by the parent but the `_trial` copy still contains the old values (its mtime is 16:40:47). I tried to tell the parent agent about it but my `send_message` call timed out after 120 s (no confirmation it was delivered); I did not edit public_api.rs (frozen). All other 7 public_api tests pass (7 passed, 2 failed).
- **Bug I hit and fixed: 64-bit scalar path had wrong R^2.** In `modpow_small64` I first set `r2 = (1u128 << 64) % n` instead of `(2^64)^2 mod n`. Differential testing (281 `modpow` + 200 `mul_mod` random cases against JS BigInt) showed mismatches at sizes 4..64 bits; fixed by `let r = (1u128 << 64) % n as u128; let r2 = (r * r % n as u128) as u64;`. After the fix all 281+200 cases match.
- **Other fixes**: clippy `needless_range_loop` (`for &bword in b.iter().take(l)`), `manual_div_ceil` (`bits.div_ceil(W)`), `unnecessary_cast`; two test-literal mistakes in my own `tests/fast_path.rs` (a 513-digit typo in a 2048-bit `a` literal and an 865-digit expected literal) were regenerated from the correct value — all 7 fast_path tests pass afterwards.
- **Corner cases handled**: `n == 1` → 0; `e == 0` → `1 mod n` (before `1 % n`); base ≥ n reduced; `a == 0`; `n-1` base alternation; modulus exactly 2 limbs (64-bit edge, uses u128 overflow semantics of `overflowing_add`); e high-bit only; exponents one below/above a window block boundary; 2048-bit (24 u64 limb) case; bit lengths not multiple of 32 (odd limb top bits).
- **Unclear points**: the phrase "shipped tests passing" conflicts with the shipped fixtures being wrong (above); I could not modify them. The grader workload is unseen so speedup is a probe, not its official median. `cargo fmt --check` is not clean in the shipped tree (pre-existing diffs in bigint.rs / public_api.rs) — cannot be fixed without touching frozen files.

Files changed: `starter/src/modpow.rs` (rewritten), `starter/tests/fast_path.rs` (new, 7 tests). No other file under `starter/` was modified (sha256 checked against a pre-edit copy: all other files identical; only modpow.rs differs, and fast_path.rs is the added test file). Helper scratch data lives at `_trial/_scratch-solver/`.
