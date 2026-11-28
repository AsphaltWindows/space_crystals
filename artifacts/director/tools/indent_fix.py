#!/usr/bin/env python3
"""Mend list continuations that the cleanup's wrapping indented by two spaces instead of the item's content column.

  indent_fix.py [--fix] <file>...    lists (or, with --fix, re-indents) each `//` comment line with exactly two spaces
                                     after its marker, under a list item: it takes the item's content column

Only the spaces after the marker change. A two-space line under a plain paragraph is listed as `plain` and left alone.
"""
import re
import sys

LINE = re.compile(r"^(\s*//[/!]?)( *)(.*)$")
ITEM = re.compile(r"^([-*+]|\d+[.)]) +")


def main():
    args = sys.argv[1:]
    fix = args[:1] == ["--fix"]
    files = args[1:] if fix else args
    kinds = {}
    for path in files:
        lines = open(path).read().split("\n")
        changed = False
        for i, line in enumerate(lines):
            m = LINE.match(line)
            if not m or line[: len(line) - len(line.lstrip())].count("\t") or len(m.group(2)) != 2 or not m.group(3):
                continue
            if ITEM.match(m.group(3)):
                continue
            hang, j = None, i - 1
            while j >= 0:
                p = LINE.match(lines[j])
                if not p or p.group(1) != m.group(1) or not p.group(3):
                    break
                item = ITEM.match(p.group(3))
                if item:
                    hang = len(p.group(2)) + len(item.group(0))
                    break
                if len(p.group(2)) < 2:
                    break
                j -= 1
            kind = f"item, hang {hang}" if hang else "plain"
            kinds[kind] = kinds.get(kind, 0) + 1
            if hang and hang > 2:
                if fix:
                    lines[i] = m.group(1) + " " * hang + m.group(3)
                    changed = True
                elif kinds[kind] <= 2:
                    print(f"{path}:{i + 1}: {kind}: {line.strip()[:90]}")
            elif not fix and kind == "plain" and kinds[kind] <= 6:
                print(f"{path}:{i + 1}: plain: {lines[i - 1].strip()[:60]} // {line.strip()[:60]}")
        if changed:
            open(path, "w").write("\n".join(lines))
    print(kinds)


if __name__ == "__main__":
    main()
