#!/usr/bin/env python3
"""Audit scenario counts, determinism, fingerprints, and overlap."""
import collections
import importlib.util
import json
from pathlib import Path
ROOT = Path('/w')
spec = importlib.util.spec_from_file_location('scenarios', ROOT / 'harness' / 'scenarios.py')
s = importlib.util.module_from_spec(spec)
spec.loader.exec_module(s)
for name, draw, count in [('public', 0, 12), ('hidden', 1, 40)]:
    payload = json.loads((ROOT / 'scenarios' / (name + '.json')).read_text())
    records = payload['scenarios']
    regenerated = s.generate(draw, count)
    print(name, 'count', len(records), 'declared', payload['count'],
          'families', dict(collections.Counter(r['family'] for r in records)),
          'fingerprint_ok', s.fingerprint(records) == payload['fingerprint'],
          'regenerates', records == regenerated)
pub = json.loads((ROOT / 'scenarios' / 'public.json').read_text())['scenarios']
hid = json.loads((ROOT / 'scenarios' / 'hidden.json').read_text())['scenarios']
pub_set = {(r['modulus'], r['base'], r['exponent']) for r in pub}
hid_set = {(r['modulus'], r['base'], r['exponent']) for r in hid}
print('overlap', len(pub_set & hid_set), 'unique public', len(pub_set), 'unique hidden', len(hid_set))
print('hidden.json required by check_package?', 'scenarios/hidden.json' in open('/w/harness/verifier.py').read())
