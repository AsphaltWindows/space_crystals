#!/usr/bin/env python3
"""List each hit of the comment rule in markdown files, with the line it starts on: file:line: kind: context.

  mdhits.py <file>...

A paragraph (lines up to a blank line, a fence, a heading or a list item) is matched as one text, so a quote wrapped
across lines pairs up; code spans and Placeholder marks don't count.
"""
import re
import sys

sys.path.insert(0, __import__("os").path.dirname(__file__))
from comments import FLAGS, PLACEHOLDER, QUOTED, THREE  # noqa: E402

ITEM = re.compile(r"^\s*([-*+]|\d+[.)]) ")


def paragraphs(lines):
    cur, fence = [], False
    for i, line in enumerate(lines):
        s = line.strip()
        if s.startswith("```"):
            fence = not fence
            if cur:
                yield cur
            cur = []
            continue
        if fence or not s or s.startswith("#") or s.startswith("|"):
            if cur:
                yield cur
            cur = []
            continue
        if ITEM.match(line) and cur:
            yield cur
            cur = []
        cur.append(i)
    if cur:
        yield cur


def blank(text, rx):
    return rx.sub(lambda m: " " * len(m.group(0)), text)


def main():
    total = 0
    for path in sys.argv[1:]:
        lines = open(path).read().split("\n")
        for para in paragraphs(lines):
            starts, text = [], ""
            for i in para:
                starts.append((len(text), i))
                text += lines[i].strip() + " "
            t = blank(blank(text, re.compile(r"`[^`]*`")), PLACEHOLDER)
            found = [(m.start(), "history") for f in FLAGS for m in f.finditer(t)]
            found += [(m.start(), "quote") for m in QUOTED.finditer(t) if THREE.search(m.group(0))]
            for at, kind in sorted(found):
                line = max(i for off, i in starts if off <= at)
                print(f"{path}:{line + 1}: {kind}: {t[max(0, at - 30):at + 70].strip()}")
                total += 1
    print(f"== {total} hits")


if __name__ == "__main__":
    main()
