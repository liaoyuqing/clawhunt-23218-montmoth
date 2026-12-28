#!/usr/bin/env python3
"""Run selected verifier checks against the hard-coded candidate probe."""
import importlib.util
import json
from pathlib import Path

ROOT = Path('/w')
spec = importlib.util.spec_from_file_location('verifier', ROOT / 'harness' / 'verifier.py')
verifier = importlib.util.module_from_spec(spec)
spec.loader.exec_module(verifier)
candidate = ROOT / 'probes' / 'candidate-hardcode'
report = verifier.Report()
verifier.check_hygiene(candidate, report)
verifier.check_correctness(ROOT, candidate, report)
verifier.check_edges(candidate, report)
verifier.check_performance(ROOT, candidate, report)
print(json.dumps(report.to_dict(), indent=2))
