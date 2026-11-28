#!/usr/bin/env python3
"""Mend comment lines that open with `>` because a citation's code span was wrapped before its `>`.

  quote_wraps.py [--fix] <file>...

Markdown reads such a line as a block quote, which breaks the code span (and clippy's doc_lazy_continuation fires on
the lines after it). The `>` moves up to the end of the line before, or, when that line is full, the line before's
last word moves down. Only whitespace and line breaks change. A line counts only when the line before has an
unclosed code span.
"""
import re
import sys

WIDTH = 120
COMMENT = re.compile(r"^(\s*//[/!]?)( *)(.*)$")


def main():
    args = sys.argv[1:]
    fix = args[:1] == ["--fix"]
    files = args[1:] if fix else args
    total = 0
    for path in files:
        lines = open(path).read().split("\n")
        i, changed = 1, False
        while i < len(lines):
            m, p = COMMENT.match(lines[i]), COMMENT.match(lines[i - 1])
            if not (m and p and m.group(1) == p.group(1) and m.group(3).startswith(">")):
                i += 1
                continue
            if p.group(3).count("`") % 2 == 0:
                i += 1
                continue
            total += 1
            prev, rest = lines[i - 1].rstrip(), m.group(3)[1:].lstrip()
            lead = m.group(1) + m.group(2)
            if len(prev) + 2 <= WIDTH:
                new_prev, new_cur = prev + " >", (lead + rest if rest else None)
            else:
                head, _, last = prev.rpartition(" ")
                if len(head) <= len(p.group(1)) + len(p.group(2)):
                    print(f"{path}:{i + 1}: can't move a word down; left")
                    i += 1
                    continue
                new_prev, new_cur = head, lead + last + " " + m.group(3)
            if not fix:
                print(f"{path}:{i + 1}:\n- {lines[i - 1].strip()}\n- {lines[i].strip()}\n+ {new_prev.strip()}\n+ {(new_cur or '').strip()}")
            lines[i - 1] = new_prev
            if new_cur is None:
                del lines[i]
            else:
                lines[i] = new_cur
            changed = True
            i += 1
        if fix and changed:
            open(path, "w").write("\n".join(lines))
    print(f"== {total} lines" + (" mended" if fix else " to mend"))


if __name__ == "__main__":
    main()
