#!/usr/bin/env python3
"""Checks that a branch changed only comments and whitespace in its .rs files.

  code_unchanged.py [base]   (default master), run from the worktree's root

For each .rs file that differs from <base>, it compares the two versions' tokens with every comment dropped (`//` to
the end of the line, doc comments included, outside string literals), ignoring whitespace and a trailing comma: so
rustfmt's re-wrapping passes, and a changed string literal doesn't. Prints each file whose code differs, with its
first differing tokens, and exits 1 if there is any.
"""
import re
import subprocess
import sys

base = sys.argv[1] if len(sys.argv) > 1 else "master"
TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/|[A-Za-z0-9_.]+|\S', re.S)


def tokens(text):
    found = [t for t in TOKEN.findall(text) if not t.startswith(("//", "/*"))]
    # A trailing comma, which rustfmt drops when it joins a literal's lines, is no code.
    return [t for k, t in enumerate(found) if not (t == "," and k + 1 < len(found) and found[k + 1][:1] in "}])")]


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


changed = git("diff", "--name-only", base, "--", "*.rs").split()
bad = 0
for path in changed:
    try:
        old = git("show", f"{base}:{path}")
    except subprocess.CalledProcessError:
        old = None
    try:
        new = open(path, encoding="utf-8").read()
    except FileNotFoundError:
        new = None
    if old is None or new is None:
        bad += 1
        print(f"{path}: {'added' if old is None else 'deleted'}")
        continue
    a, b = tokens(old), tokens(new)
    if a != b:
        bad += 1
        k = next((k for k, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
        print(f"{path}: code differs at token {k}: {' '.join(a[k:k + 8])!r} -> {' '.join(b[k:k + 8])!r}")
print(f"== {len(changed)} .rs files changed, {bad} with code changes")
sys.exit(1 if bad else 0)
