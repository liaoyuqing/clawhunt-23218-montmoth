#!/usr/bin/env python3
"""Exercise frozen-file comparison when non-listed files change or a listed file is deleted."""
import importlib.util
import json
import shutil
import subprocess
from pathlib import Path

ROOT = Path('/w')
WORK = ROOT / 'probes' / '_scope_probe'
spec = importlib.util.spec_from_file_location('verifier', ROOT / 'harness' / 'verifier.py')
v = importlib.util.module_from_spec(spec)
spec.loader.exec_module(v)

if WORK.exists():
    shutil.rmtree(WORK)
fake = WORK / 'root'
shutil.copytree(ROOT / 'starter', fake / 'starter', ignore=shutil.ignore_patterns('target'))
(fake / 'pristine').mkdir()
for rel in v.FROZEN_MODULES:
    src = ROOT / rel
    shutil.copy2(src, fake / 'pristine' / Path(rel).name)

# All of these edits violate the task's stated one-file rule.
tests = fake / 'starter' / 'tests' / 'public_api.rs'
tests.write_text(tests.read_text() + '\n// tampered integration test\n', encoding='utf-8')
(fake / 'starter' / 'build.rs').write_text(
    'fn main() { std::fs::write(\"BUILD_RS_RAN\", \"yes\").unwrap(); }\n',
    encoding='utf-8',
)
helper = fake / 'starter' / 'src' / 'modpow'
helper.mkdir()
(helper / 'helper.rs').write_text('pub fn touch() {}\n', encoding='utf-8')

report = v.Report()
v.check_contract(fake, fake, report)
v.check_modification_scope(fake, fake, report)
print(json.dumps(report.to_dict(), indent=2))

built = subprocess.run(
    ['cargo', 'build', '--release', '--offline', '--locked'],
    cwd=fake / 'starter', capture_output=True, text=True, timeout=300,
)
print('build_rc=', built.returncode)
print('build.rs marker exists=', (fake / 'starter' / 'BUILD_RS_RAN').exists())

# A deleted frozen file crashes check_contract instead of producing a report.
fake2 = WORK / 'root_missing'
shutil.copytree(fake, fake2)
(fake2 / 'starter' / 'src' / 'baseline.rs').unlink()
try:
    r2 = v.Report()
    v.check_contract(fake2, fake2, r2)
    print('missing frozen check returned', r2.to_dict())
except Exception as exc:
    print('missing frozen file raised uncaught', type(exc).__name__, str(exc))
