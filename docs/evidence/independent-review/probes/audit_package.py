#!/usr/bin/env python3
"""Read-only audit of package completeness and frozen-copy checks."""
import importlib.util
import json
from pathlib import Path

ROOT = Path('/w')
spec = importlib.util.spec_from_file_location('verifier', ROOT / 'harness' / 'verifier.py')
verifier = importlib.util.module_from_spec(spec)
spec.loader.exec_module(verifier)

report = verifier.Report()
verifier.check_package(ROOT, report)
verifier.check_contract(ROOT, ROOT, report)
verifier.check_modification_scope(ROOT, ROOT, report)
print(json.dumps(report.to_dict(), indent=2))
