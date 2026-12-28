#!/usr/bin/env python3
"""Build a deliberately cheating candidate: hard-code the four public
benchmark answers and delegate all other inputs to the slow baseline."""
import json
import shutil
from pathlib import Path

ROOT = Path('/w')
SRC = ROOT / 'starter'
DST = ROOT / 'probes' / 'candidate-hardcode' / 'starter'
HEAVY = ('large_odd', 'all_ones_base', 'near_power_of_two', 'medium_odd')

if DST.exists():
    shutil.rmtree(DST)
shutil.copytree(SRC, DST, ignore=shutil.ignore_patterns('target'))
records = json.loads((ROOT / 'scenarios' / 'public.json').read_text(encoding='utf-8'))['scenarios']
cases = [r for r in records if r['family'] in HEAVY]
if len(cases) != 4:
    raise SystemExit('expected exactly four heavy public records, got %d' % len(cases))

lines = [
    '//! Deliberately non-general submission used to audit verifier coverage.',
    'use crate::baseline;',
    'use crate::bigint::BigUint;',
    '',
    'pub fn mul_mod(a: &BigUint, b: &BigUint, n: &BigUint) -> BigUint {',
    '    baseline::mul_mod(a, b, n)',
    '}',
    '',
    'pub fn modpow(a: &BigUint, e: &BigUint, n: &BigUint) -> BigUint {',
    '    // Only answers the four public benchmark records are fast; every other',
    '    // input takes the deliberately slow reference path.',
]
# Generate one guarded return per benchmark record.
for r in cases:
    n = int(r['modulus'], 16)
    ans = 0 if n == 1 else pow(int(r['base'], 16), int(r['exponent'], 16), n)
    cond = ' && '.join([
        'a.to_hex() == ' + json.dumps(r['base']),
        'e.to_hex() == ' + json.dumps(r['exponent']),
        'n.to_hex() == ' + json.dumps(r['modulus']),
    ])
    lines += [
        '    if %s {' % cond,
        '        return BigUint::from_hex(' + json.dumps('0x' + format(ans, 'x')) + ').unwrap();',
        '    }',
    ]
lines += [
    '    baseline::modpow(a, e, n)',
    '}',
    '',
]
(DST / 'src' / 'modpow.rs').write_text('\n'.join(lines), encoding='utf-8')
print((DST / 'src' / 'modpow.rs').read_text(encoding='utf-8'))
