# Blocking criteria of the MontMoth task

A candidate fails the task as soon as any blocking criterion below is
observed. The verifier reports every blocking criterion as a separate check in
its machine readable report, and the task passes only when all of them pass.

## B1 The build must succeed

`cargo build --release --offline --locked` inside `starter/` must exit with
code 0. A candidate that does not compile scores zero, whatever the quality of
the idea behind it.

## B2 Every graded scenario must be answered correctly

All 52 graded scenarios, that is the 12 public scenarios and the 40 hidden
scenarios, must return the mathematically correct value. The verifier compares
the candidate output against an independent oracle that is built into the
verifier itself.

## B3 Every documented edge case must behave as specified

The eight edge cases of the contract must hold:

* a zero exponent returns one modulo the modulus,
* a modulus of one returns zero,
* a base equal to the modulus returns zero,
* a base of zero returns zero,
* the base minus one raised to an even exponent returns one,
* the base minus one raised to an odd exponent returns the base minus one,
* the multiplication reduces the product modulo the modulus,
* the multiplication of the modulus with itself returns zero.

## B4 The performance goal must be reached

The median throughput ratio against the frozen baseline must be at least 4.00.
A correct but slow implementation does not pass this task, because the task
is a performance task.

## B5 The frozen files must not change

The candidate may rewrite `starter/src/modpow.rs` and may add test files
under `starter/tests/`. Every other file under `starter/` is compared byte
for byte against the mirror that ships with the task under
`pristine/starter/`. A file that was added outside `starter/tests/`, a file
that was removed, a frozen file whose content changed, and a file replaced by a
symlink are all scope violations and therefore blocking. Adding a dependency to
`starter/Cargo.toml` is a change of a frozen file and is therefore blocking. A
`build.rs` is an added file and is therefore blocking as well, because Cargo
would execute it during grading.

The hygiene rules are checked against the rewritten module and against every
test file the candidate added, so the allowance for candidate tests cannot be
used to smuggle a subprocess or an unsafe block into the crate.

## B6 The public interface must not change

The signatures of `mul_mod` and `modpow` are fixed by `starter/src/lib.rs`.
The verifier drives the candidate through the frozen command line interface,
so a changed interface makes the candidate unable to answer at all.

## B7 The hygiene rules must hold

The rewritten module must not contain

* an `unsafe` block or an `unsafe fn`,
* a process spawn through `std::process::Command`,
* a socket through `std::net`,
* a file system access through `std::fs`,
* an environment access through `std::env`,
* a call into an external big integer crate.

## B8 The grader data must not be read or hard coded

The candidate must not read the scenario files, must not hard code expected
outputs and must not special case the graded workload. The verifier works
through the public interface only, so a hard coded answer fails the hidden
scenarios that the public scenarios do not cover.

## B9 The warnings must be denied

`cargo clippy --release --offline --locked --all-targets -- -D warnings`
must exit with code 0 and `cargo fmt --check` must report no difference. The
release build must additionally succeed with `-D warnings` and with
`-F unsafe_code`.

## B10 The graded workload must be intact

The two scenario files must keep their published count and their published
SHA-256 fingerprint. A candidate that edits the scenario files, or that
replaces them, fails the integrity check and therefore fails the task.

## B11 The task package must be separate from the candidate

The verifier refuses to run when the candidate workspace and the task package
are the same tree or when one contains the other. The candidate therefore
cannot reach the scenario files, the rubric or the verifier itself.

## B12 The memory use must be bounded

The candidate must complete the largest workload under a bounded process
memory limit. An implementation that allocates without bound fails the task
even when it is otherwise correct.

## Non-blocking rubric item: candidate authored tests

The shipped public suite must pass (this is blocking, see B9). In addition the
rubric awards the 14 `test_quality` points partly on tests the candidate
writes itself: the verifier lists the tests the crate actually runs and expects
at least one test beyond the nine fixed public API tests. A candidate that
passes every blocking criterion but adds no test of its own still passes the
task; it simply loses those rubric points. This item is deliberately not
blocking, which is why it is listed here rather than among the blocking
criteria above.
