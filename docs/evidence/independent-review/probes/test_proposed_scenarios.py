#!/usr/bin/env python3
import importlib.util
import json
from pathlib import Path
spec = importlib.util.spec_from_file_location('v', '/w/proposed-revisions/verifier.py')
v = importlib.util.module_from_spec(spec)
spec.loader.exec_module(v)
r = v.Report()
ok = v.check_scenarios(Path('/w'), r)
print('scenario_ok', ok)
print(json.dumps(r.to_dict(), indent=2))
