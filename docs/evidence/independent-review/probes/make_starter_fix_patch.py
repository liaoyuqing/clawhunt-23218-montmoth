#!/usr/bin/env python3
"""Generate a patch fixing the shipped tests and formatting for frozen starter files."""
import shutil
import subprocess
from pathlib import Path
ROOT = Path('/w')
OUT = ROOT / 'proposed-revisions'
OUT.mkdir(exist_ok=True)
base = Path('/tmp/starter_orig')
fixed = Path('/tmp/starter_fixed')
for p in (base, fixed):
    if p.exists():
        shutil.rmtree(p)
shutil.copytree(ROOT / 'starter', base, ignore=shutil.ignore_patterns('target'))
shutil.copytree(ROOT / 'starter', fixed, ignore=shutil.ignore_patterns('target'))
t = fixed / 'tests' / 'public_api.rs'
text = t.read_text()
replacements = [
    ('assert_eq!(montmoth::modpow(&a, &e, &n).to_hex(), "0x04");',
     'assert_eq!(montmoth::modpow(&a, &e, &n).to_hex(), "0x02");'),
    ('assert_eq!(montmoth::modpow(&hex("0x02"), &hex("0x0a"), &n).to_hex(), "0x01");',
     'assert_eq!(montmoth::modpow(&hex("0x02"), &hex("0x0a"), &n).to_hex(), "0x04");'),
    ('assert_eq!(montmoth::mul_mod(&hex("0x11"), &hex("0x07"), &n).to_hex(), "0x1e");',
     'assert_eq!(montmoth::mul_mod(&hex("0x11"), &hex("0x07"), &n).to_hex(), "0x19");'),
]
for old, new in replacements:
    if old not in text:
        raise SystemExit('fixture line not found: ' + old)
    text = text.replace(old, new, 1)
t.write_text(text)
fmt = subprocess.run(['cargo', 'fmt'], cwd=fixed, capture_output=True, text=True)
if fmt.returncode != 0:
    raise SystemExit(fmt.stderr)
diff = subprocess.run(
    ['diff', '-ruN', '--exclude=target', str(base), str(fixed)],
    capture_output=True, text=True,
)
if diff.returncode not in (0, 1):
    raise SystemExit(diff.stderr)
patch = diff.stdout.replace(str(base) + '/', '').replace(str(fixed) + '/', '')
# Make the old side explicit and strip an accidentally leading slash.
patch = patch.replace('--- /', '--- ').replace('+++ /', '+++ ')
out = OUT / 'starter-fixes.patch'
out.write_text(patch)
print(patch)
print('--- verify fixed starter ---')
for cmd in (['cargo', 'fmt', '--check'], ['cargo', 'test', '--release', '--offline']):
    res = subprocess.run(cmd, cwd=fixed, capture_output=True, text=True)
    print(' '.join(cmd), 'exit=', res.returncode)
    print((res.stdout + res.stderr)[-800:])
