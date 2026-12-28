#!/usr/bin/env python3
"""Cross-check rubric check names, weights, and emitted verifier checks."""
import json
import re
from pathlib import Path
root = Path('/w')
rubric = json.loads((root / 'rubric.json').read_text())
source = (root / 'harness' / 'verifier.py').read_text()
emitted = sorted(set(re.findall(r'report\.add\(\s*"([^"]+)"', source)))
named = sorted({c for crit in rubric['criteria'] for c in crit['checks']})
print('points:', [(x['id'], x['points']) for x in rubric['criteria']], 'total=', sum(x['points'] for x in rubric['criteria']))
print('emitted checks:', emitted)
print('rubric-named checks:', named)
print('named but never emitted:', sorted(set(named) - set(emitted)))
print('emitted but not in rubric:', sorted(set(emitted) - set(named)))
print('test_quality mapping:', next(x for x in rubric['criteria'] if x['id'] == 'test_quality'))
