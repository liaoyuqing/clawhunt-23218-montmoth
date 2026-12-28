#!/usr/bin/env python3
"""Characterize the prohibited-construct regular expressions."""
import importlib.util
from pathlib import Path
spec = importlib.util.spec_from_file_location('v', '/w/harness/verifier.py')
v = importlib.util.module_from_spec(spec)
spec.loader.exec_module(v)
samples = {
    'full_path': 'std::process::Command::new("true");',
    'braced_use': 'use std::process::{Command}; Command::new("true");',
    'self_use': 'use std::process::{self, Command}; process::Command::new("true");',
    'benign_doc_comment': '/// This code does not use unsafe anywhere.',
    'benign_text_comment': '// no file access via std::fs in this implementation',
}
for name, source in samples.items():
    hits = [label for label, pattern in v.PROHIBITED_PATTERNS if pattern.search(source)]
    print(name, '=>', hits)
