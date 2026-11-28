#!/usr/bin/env python3
"""List (or, with --fix, re-indent) the doc-comment lines that continue a list item with less indentation than the
item's text, which rustdoc reads as a lazy continuation and clippy's `doc_lazy_continuation` refuses.

  lazy_items.py [--fix] <file>...
"""

import re
import sys

DOC = re.compile(r"^(\s*)(///|//!)( ?)(.*)$")
ITEM = re.compile(r"^(\s*)([-*+]|\d+[.)])(\s+)")


def scan(lines):
    """Yield (index, wanted indent) for each lazy line."""
    stack, prefix, fence, para = [], None, False, False
    for i, line in enumerate(lines):
        m = DOC.match(line)
        if not m or (prefix is not None and m.group(1) + m.group(2) != prefix):
            stack, prefix, fence, para = [], None, False, False
            if not m:
                continue
        prefix = m.group(1) + m.group(2)
        text = m.group(4)
        if text.lstrip().startswith("```"):
            fence = not fence
            continue
        if fence:
            continue
        if not text.strip():
            para = False
            stack = [c for c in stack if c >= 0]
            stack = [-c - 1 for c in stack]  # a blank line: the items stay open only for indented lines
            continue
        indent = len(text) - len(text.lstrip(" "))
        open_items = [c if c >= 0 else -c - 1 for c in stack]
        after_blank = any(c < 0 for c in stack)
        item = ITEM.match(text)
        # Outside a list, paragraph text goes on through a line such as `3. Mobile`: only a bullet or `1.` interrupts a
        # paragraph (CommonMark), and an item with nothing after its marker doesn't.
        if item and para and not open_items and not (item.group(2) in ("-", "*", "+") or item.group(2)[:-1] == "1"):
            item = None
        if item and para and not open_items and not text[item.end():].strip():
            item = None
        para = True
        if item:
            col = len(item.group(1)) + len(item.group(2)) + len(item.group(3))
            stack = [c for c in open_items if c <= indent] + [col]
            continue
        if after_blank:
            stack = [c for c in open_items if c <= indent]
            continue
        if open_items and indent < open_items[-1] and not text.lstrip().startswith(("#", ">", "|")):
            yield i, open_items[-1]
        stack = open_items


def main():
    args = sys.argv[1:]
    fix = args[:1] == ["--fix"]
    files = args[1:] if fix else args
    total = 0
    for path in files:
        lines = open(path).read().split("\n")
        found = list(scan(lines))
        total += len(found)
        for i, want in found:
            m = DOC.match(lines[i])
            if fix:
                lines[i] = m.group(1) + m.group(2) + " " + " " * want + m.group(4).lstrip(" ")
            else:
                print(f"{path}:{i + 1}: {lines[i].strip()[:100]}")
        if fix and found:
            open(path, "w").write("\n".join(lines))
    print(f"== {total} lazy lines" + (" re-indented" if fix else ""))


if __name__ == "__main__":
    main()
