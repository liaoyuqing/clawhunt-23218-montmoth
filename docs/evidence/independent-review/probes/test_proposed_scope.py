#!/usr/bin/env python3
import importlib.util
import shutil
from pathlib import Path
spec = importlib.util.spec_from_file_location('v', '/w/proposed-revisions/verifier.py')
v = importlib.util.module_from_spec(spec)
spec.loader.exec_module(v)
work = Path('/w/probes/_proposed_scope')
if work.exists(): shutil.rmtree(work)
root = work / 'task'
candidate = work / 'candidate'
shutil.copytree('/w/starter', root / 'pristine' / 'starter', ignore=shutil.ignore_patterns('target'))
shutil.copytree('/w/starter', candidate / 'starter', ignore=shutil.ignore_patterns('target'))
(candidate / 'starter' / 'tests' / 'public_api.rs').write_text(
    (candidate / 'starter' / 'tests' / 'public_api.rs').read_text() + '\n// changed\n')
(candidate / 'starter' / 'build.rs').write_text('fn main() {}\n')
r = v.Report()
v.check_contract(root, candidate, r)
print(r.to_dict())
