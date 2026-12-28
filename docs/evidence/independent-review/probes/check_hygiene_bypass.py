#!/usr/bin/env python3
"""Show that hygiene scans only modpow.rs and misses a sibling module."""
import importlib.util
import json
from pathlib import Path

ROOT = Path('/w')
spec = importlib.util.spec_from_file_location('verifier', ROOT / 'harness' / 'verifier.py')
verifier = importlib.util.module_from_spec(spec)
spec.loader.exec_module(verifier)
candidate = ROOT / 'probes' / 'candidate-hygiene'
report = verifier.Report()
verifier.check_hygiene(candidate, report)
verifier.check_modification_scope(ROOT, candidate, report)
print(json.dumps(report.to_dict(), indent=2))
print('full modpow.rs:')
print((candidate / 'src' / 'modpow.rs').read_text())
print('sibling helper.rs:')
print((candidate / 'src' / 'helper.rs').read_text())
