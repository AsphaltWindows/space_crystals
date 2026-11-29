#!/usr/bin/env python3
"""The comments in the sim's definitions that restate the design's stats: a worklist, and their deletion.

  def_comments.py list           each comment after code in crates/sim/src/defs/, and each comment-only `//` line
                                 there that reads as a stat line (`// Silhouette - 36x36 space units`), as
                                 `<path>:<line>\t<after|own>\t<code, for after>\t<the comment>`; then the counts
  def_comments.py apply <keeps>  deletes every listed comment except those in <keeps>

Run it from the worktree's root. <keeps> has one line per comment to keep: `<path>:<line>\t<its text>`, the text
without its `//`; the listed text keeps it as it is, another text replaces it. A deleted comment after code goes with
the spaces before it; a deleted comment-only line goes whole. The line numbers are `list`'s: run `apply` once, on the
tree `list` read, then `cargo fmt --all`. It writes nothing if a key of <keeps> isn't a listed comment.
"""
import os
import re
import sys

ROOT = "crates/sim/src/defs"
STRING = re.compile(r'"(?:\\.|[^"\\])*"')
STAT_LINE = re.compile(r"^[A-Z][A-Za-z]*(?: [A-Z][A-Za-z]*){0,2} ?(?:-|:) ?\S")


def files():
    for root, dirs, names in os.walk(ROOT):
        dirs.sort()
        for name in sorted(names):
            if name.endswith(".rs"):
                yield os.path.join(root, name)


def items(lines):
    """(index, 'after' | 'own', the comment's column, the code before it, its text) for each listed comment."""
    out = []
    for i, line in enumerate(lines):
        masked = STRING.sub(lambda m: "S" * len(m.group(0)), line)
        stripped = masked.lstrip()
        if stripped.startswith("//"):
            if stripped.startswith(("///", "//!")):
                continue
            text = line[len(masked) - len(stripped) + 2:].strip()
            if STAT_LINE.match(text) and ".md" not in text:
                out.append((i, "own", len(masked) - len(stripped), "", text))
            continue
        at = masked.find("//")
        if at >= 0:
            out.append((i, "after", at, line[:at].strip(), line[at + 2:].strip()))
    return out


def read(path):
    return open(path, encoding="utf-8").read().split("\n")


if len(sys.argv) < 2 or sys.argv[1] not in ("list", "apply"):
    sys.exit(__doc__)

if sys.argv[1] == "list":
    counts = {"after": 0, "own": 0}
    for path in files():
        for i, kind, _, code, text in items(read(path)):
            counts[kind] += 1
            print(f"{path}:{i + 1}\t{kind}\t{code}\t{text}")
    print(f"== {counts['after']} comments after code, {counts['own']} stat-like comment-only lines")
    sys.exit(0)

keeps = {}
for line in open(sys.argv[2], encoding="utf-8"):
    line = line.rstrip("\n")
    if line.strip():
        where, _, text = line.partition("\t")
        keeps[where.strip()] = text.strip()

plans, listed = {}, set()
for path in files():
    lines = read(path)
    its = items(lines)
    if its:
        plans[path] = (lines, its)
        listed |= {f"{path}:{i + 1}" for i, *_ in its}
unknown = sorted(set(keeps) - listed)
if unknown:
    sys.exit("not listed comments, nothing written:\n" + "\n".join(unknown))

deleted = replaced = kept = 0
for path, (lines, its) in plans.items():
    drop = set()
    for i, kind, at, _, text in its:
        new = keeps.get(f"{path}:{i + 1}")
        if new == text:
            kept += 1
        elif new is not None:
            replaced += 1
            lines[i] = (lines[i][:at].rstrip() + " // " if kind == "after" else lines[i][:at] + "// ") + new
        elif kind == "after":
            deleted += 1
            lines[i] = lines[i][:at].rstrip()
        else:
            deleted += 1
            drop.add(i)
    open(path, "w", encoding="utf-8").write("\n".join(l for k, l in enumerate(lines) if k not in drop))
print(f"{deleted} deleted, {replaced} replaced, {kept} kept, in {len(plans)} files; now run `cargo fmt --all`")
