#!/usr/bin/env python3
import importlib.util
spec = importlib.util.spec_from_file_location('v', '/w/proposed-revisions/verifier.py')
v = importlib.util.module_from_spec(spec)
spec.loader.exec_module(v)
print('oracle 7^10 mod 17 =', v.oracle_modpow(7, 10, 17))
print('oracle 2^10 mod 17 =', v.oracle_modpow(2, 10, 17))
print('oracle 17*7 mod 47 via pow =', v.oracle_modpow(17, 1, 47))
print('strip comment:', repr(v.strip_rust_comments('// unsafe\nfn x(){}')))
samples = {
    'braced import': 'use std::process::{Command};',
    'full path': 'std::fs::read("x");',
    'benign prose': '// does not use unsafe or std::fs',
}
for name, source in samples.items():
    code = v.strip_rust_comments(source)
    hits = [label for label, pattern in v.PROHIBITED_PATTERNS if pattern.search(code)]
    print(name, hits)
