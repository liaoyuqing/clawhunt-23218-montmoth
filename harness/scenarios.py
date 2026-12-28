#!/usr/bin/env python3
"""Deterministic scenario generator for the MontMoth task.

The generator is the single source of truth for the fixed seed scenario
families. Both the verifier and the benchmark read the same scenario file, so
the measured workload and the graded workload cannot drift apart.

Twelve scenario families are produced from one fixed seed. Every family covers
a distinct edge condition of the modular arithmetic contract:

  1. tiny_odd          three bit modulus
  2. small_odd         sixty four bit modulus
  3. medium_odd        five hundred twelve bit modulus
  4. large_odd         two thousand forty eight bit modulus
  5. all_ones_base     base is all one bits, the maximum operand
  6. modulus_minus_1   base is n minus one
  7. zero_base         base is zero
  8. unit_base         base is one
  9. exponent_zero     exponent is zero
  10. exponent_one     exponent is one
  11. exponent_n_minus_2  exponent is n minus two
  12. near_power_of_two  modulus is close to a power of two

Each family yields one record with the hexadecimal modulus, base and exponent.
The public scenario file contains the twelve records and the hidden scenario
file contains forty additional records drawn from the same families with
different draw indices.

The generator uses only the Python standard library.
"""

from __future__ import annotations

import hashlib
import json
import random
from pathlib import Path

# The fixed seed of the task. Every generated scenario derives from it.
FIXED_SEED = 20261228

FAMILIES = (
    "tiny_odd",
    "small_odd",
    "medium_odd",
    "large_odd",
    "all_ones_base",
    "modulus_minus_1",
    "zero_base",
    "unit_base",
    "exponent_zero",
    "exponent_one",
    "exponent_n_minus_2",
    "near_power_of_two",
)


def _odd_random_bits(rng: random.Random, bits: int) -> int:
    """Returns an odd random integer of the requested bit length."""
    while True:
        value = rng.getrandbits(bits)
        value |= 1 << (bits - 1)
        value |= 1
        if value.bit_length() == bits:
            return value


def _hex(value: int) -> str:
    """Returns the canonical hexadecimal rendering of a value."""
    return "0x" + format(value, "x")


def _family_case(family: str, rng: random.Random) -> dict:
    """Builds one scenario record for the given family."""
    if family == "tiny_odd":
        modulus = rng.choice((3, 5, 7, 9, 11, 13))
        base = rng.randrange(0, modulus)
        exponent = rng.randrange(0, 64)
    elif family == "small_odd":
        modulus = _odd_random_bits(rng, 64)
        base = rng.randrange(0, modulus)
        exponent = rng.randrange(0, 1 << 64)
    elif family == "medium_odd":
        modulus = _odd_random_bits(rng, 512)
        base = rng.randrange(0, modulus)
        exponent = rng.randrange(0, 1 << 512)
    elif family == "large_odd":
        modulus = _odd_random_bits(rng, 2048)
        base = rng.randrange(0, modulus)
        exponent = rng.randrange(0, 1 << 2048)
    elif family == "all_ones_base":
        modulus = _odd_random_bits(rng, 2048)
        base = (1 << 2048) - 1
        exponent = _odd_random_bits(rng, 2047)
    elif family == "modulus_minus_1":
        modulus = _odd_random_bits(rng, 1024)
        base = modulus - 1
        exponent = rng.randrange(2, 1 << 1024)
    elif family == "zero_base":
        modulus = _odd_random_bits(rng, 1024)
        base = 0
        exponent = rng.randrange(0, 1 << 1024)
    elif family == "unit_base":
        modulus = _odd_random_bits(rng, 1024)
        base = 1
        exponent = rng.randrange(0, 1 << 1024)
    elif family == "exponent_zero":
        modulus = _odd_random_bits(rng, 1024)
        base = rng.randrange(0, modulus)
        exponent = 0
    elif family == "exponent_one":
        modulus = _odd_random_bits(rng, 1024)
        base = rng.randrange(0, modulus)
        exponent = 1
    elif family == "exponent_n_minus_2":
        modulus = _odd_random_bits(rng, 1024)
        base = rng.randrange(0, modulus)
        exponent = modulus - 2
    elif family == "near_power_of_two":
        bits = 2048
        modulus = (1 << bits) - rng.randrange(1, 1 << 20)
        modulus |= 1
        base = rng.randrange(0, modulus)
        exponent = rng.randrange(0, 1 << 2048)
    else:
        raise ValueError("unknown family: " + family)
    return {
        "family": family,
        "modulus": _hex(modulus),
        "base": _hex(base),
        "exponent": _hex(exponent),
    }


def generate(draw_index: int, count: int) -> list:
    """Generates count scenarios for one draw index.

    The draw index selects which random draws are used, so the public set and
    the hidden set share the generator but never share a record.
    """
    rng = random.Random(FIXED_SEED * 1000003 + draw_index)
    records = []
    for position in range(count):
        family = FAMILIES[position % len(FAMILIES)]
        records.append(_family_case(family, rng))
    return records


def fingerprint(records: list) -> str:
    """Returns the stable digest of a scenario list."""
    payload = json.dumps(records, sort_keys=True, separators=(",", ":"))
    return hashlib.sha256(payload.encode("utf-8")).hexdigest()


def main() -> None:
    """Writes the public and hidden scenario files."""
    root = Path(__file__).resolve().parent.parent
    public = generate(draw_index=0, count=12)
    hidden = generate(draw_index=1, count=40)
    public_path = root / "scenarios" / "public.json"
    hidden_path = root / "scenarios" / "hidden.json"
    public_path.parent.mkdir(parents=True, exist_ok=True)
    public_path.write_text(
        json.dumps(
            {
                "seed": FIXED_SEED,
                "draw_index": 0,
                "count": len(public),
                "fingerprint": fingerprint(public),
                "scenarios": public,
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    hidden_path.write_text(
        json.dumps(
            {
                "seed": FIXED_SEED,
                "draw_index": 1,
                "count": len(hidden),
                "fingerprint": fingerprint(hidden),
                "scenarios": hidden,
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    print("public scenarios:", len(public), fingerprint(public))
    print("hidden scenarios:", len(hidden), fingerprint(hidden))


if __name__ == "__main__":
    main()
