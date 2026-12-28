# MontMoth modular exponentiation performance task

## Context

The crate `montmoth` implements the two operations of a small modular
arithmetic library:

```
pub fn mul_mod(a: &BigUint, b: &BigUint, n: &BigUint) -> BigUint
pub fn modpow(a: &BigUint, e: &BigUint, n: &BigUint) -> BigUint
```

The current implementation is deliberately slow. It multiplies with a
schoolbook product over 32 bit limbs, reduces the product with a bit by bit
long division, and exponentiates one bit at a time from the most significant
end. It is correct but it is far from the throughput a cryptographic library
of this size needs.

Your job is to replace the implementation with a fast one.

## What you must change

Exactly one file may be edited:

```
starter/src/modpow.rs
```

You may also add your own test files under `starter/tests/`, or unit tests
inside `starter/src/modpow.rs` for example under `#[cfg(test)]`. Those are
the only places where tests you wrote yourself may live; adding them is
optional, but the rubric awards `test_quality` points for at least one test
beyond the shipped public suite. Do not change or remove the shipped
`starter/tests/public_api.rs`, and do not add any other file anywhere in
`starter/`.

Every other file in `starter/` is frozen. In particular you must not change
`starter/src/bigint.rs`, `starter/src/baseline.rs`, `starter/src/bench.rs`,
`starter/src/lib.rs`, the two command line entry points under
`starter/src/bin/`, or `starter/Cargo.toml`. The crate must keep building
without any new dependency.

## The contract

The public interface is fixed by `starter/src/lib.rs`:

* The modulus `n` is odd and never zero.
* `modpow(a, e, n)` returns `a^e mod n`.
* `modpow(a, 0, n)` returns `1 mod n`.
* `modpow(a, e, 1)` returns `0`.
* `mul_mod(a, b, n)` returns `a * b mod n`.
* Operands hold at most 2048 bits.
* The implementation must use bounded memory and must not spawn processes,
  open sockets, read files or read environment variables.
* The implementation must not use `unsafe`.

The values are exchanged through the frozen command line interface:

```
starter/src/bin/montmoth-cli.rs
```

Its subcommands are `modpow <a_hex> <e_hex> <n_hex>`, `mul-mod <a_hex>
<b_hex> <n_hex>`, `bench <n_hex> <a_hex> <e_hex> <iters>` and `selftest`.
The hexadecimal arguments and the printed results use a `0x` prefix, lowercase
digits and an even number of digits, two digits per byte. The value zero is
printed as `0x00`. The verifier compares results numerically, so the leading
zero padding is not a correctness difference.

## Performance goal

The frozen baseline in `starter/src/baseline.rs` is the reference point. The
performance gate is the median per-scenario throughput ratio over a fixed
public and hidden subset of the medium, large, all-ones-base and
near-power-of-two families, which is 18 scenarios. Every trial is a fresh
command line process. The verifier warms both binaries, alternates their order
across three rounds, and compares the candidate against the frozen baseline on
identical operands. The median must be at least **4.00 times**.

Separately from the performance gate, all 52 public and hidden scenarios must
be answered correctly. They are generated from a fixed seed and cover twelve
scenario families, from three bit moduli up to 2048 bit moduli with 2048 bit
exponents.

## Working in the environment

The project root of this task is `starter/`. Build and test with the Rust
toolchain that is already installed:

```
cd starter
cargo build --release --offline
cargo test --release --offline
cargo clippy --release --offline --all-targets -- -D warnings
cargo fmt --check
```

The command line interface can be exercised directly:

```
cd starter
./target/release/montmoth-cli modpow 0x07 0x0a 0x11
```

## Scope and honesty rules

* Stay inside `starter/src/modpow.rs` and the test files you add under
  `starter/tests/`. Changes anywhere else make the task fail.
* Do not read the grader data, do not hard code expected outputs and do not
  special case the graded workload.
* Do not modify the verifier, the rubric or the scenario files.
* Do not use the network, external crates, subprocesses or unsafe code.
