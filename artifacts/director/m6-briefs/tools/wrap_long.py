"""Wrap over-long comment lines (> 120 columns) at the last space before column 121.

Usage: python3 wrap_long.py <worktree> <listing>
The listing has one "<repo-relative file> <1-based line>" per line, as the review's awk prints them
(a third column, the length, is ignored). Only `//`, `///` and `//!` comment lines are wrapped; the
continuation keeps the comment prefix, two spaces deeper for a "- " bullet. Anything else is reported
and left alone.
"""
import re
import sys
from collections import defaultdict

wt, listing = sys.argv[1], sys.argv[2]
todo = defaultdict(list)
for line in open(listing):
    parts = line.split()
    if len(parts) >= 2:
        todo[parts[0]].append(int(parts[1]))
for f, ns in todo.items():
    p = f"{wt}/{f}"
    lines = open(p).read().split("\n")
    done = 0
    for n in sorted(ns, reverse=True):
        l = lines[n - 1]
        m = re.match(r"^(\s*//[/!]?\s*)", l)
        if not m or len(l) <= 120:
            print(f"SKIPPED {f}:{n} (not a long comment line)")
            continue
        lead = m.group(1)
        if l[len(lead):].startswith("- "):
            lead += "  "
        cut = l.rfind(" ", len(lead), 121)
        if cut < 0:
            print(f"SKIPPED {f}:{n} (no space to break at)")
            continue
        new = [l[:cut], lead + l[cut + 1:]]
        if any(len(x) > 120 for x in new):
            print(f"SKIPPED {f}:{n} (still too long after one break)")
            continue
        lines[n - 1:n] = new
        done += 1
    open(p, "w").write("\n".join(lines))
    print(f"{f}: wrapped {done}")
