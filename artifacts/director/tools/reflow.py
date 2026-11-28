#!/usr/bin/env python3
"""Re-wrap the comment paragraphs that the cleanup's scripts left with a broken wrap.

  reflow.py [--fix] <base> <file>...    lists each such paragraph (or, with --fix, re-wraps it at 120 columns)

A paragraph is re-wrapped when one of its lines but the last holds under 40% of its room, or one of its lines is over
120 columns, and that line is new since <base> (a hand-written line was there before the cleanup, and stays). Words
never change: a re-wrapped paragraph has the same words in the same order, or the script stops. No line it writes
opens a list, a heading or a quote (a word such as `-` or `1.` moves down with the word before it). Fences, headings,
tables, quotes, indented code and aligned text are left alone. In a .rs file only comment-only lines count; a .md
file is read as markdown.
"""

import re
import subprocess
import sys

WIDTH = 120
SHORT = 0.4
COMMENT = re.compile(r"^(\s*)(///|//!|//)(.*)$")
LIST = re.compile(r"^([-*+]|\d+[.)])\s+")
VERBATIM = re.compile(r"^(```|#|\||>|<|=)")
OPENS = re.compile(r"^([-*+]|\d+[.)]|#+|>.*|\|.*)$")


def split(line, rs):
    """(prefix, lead, text): the line's indent and marker, the spaces after them, and its text."""
    if rs:
        m = COMMENT.match(line)
        if not m:
            return None
        prefix, body = m.group(1) + m.group(2), m.group(3)
    else:
        prefix, body = "", line
    text = body.lstrip(" ")
    return prefix, len(body) - len(text), text.rstrip()


def paragraphs(lines, rs):
    """Each paragraph as (first, last, prefix, lead, hang): its line range, its indent and marker, and the first
    line's and the others' leading spaces."""
    out, cur, fence = [], None, False

    def close():
        nonlocal cur
        if cur:
            out.append(tuple(cur))
        cur = None

    for i, line in enumerate(lines):
        parts = split(line, rs)
        if parts is None:
            close()
            continue
        prefix, lead, text = parts
        if text.startswith("```"):
            fence = not fence
            close()
            continue
        if fence or not text or VERBATIM.match(text) or "  " in text or line.endswith("  ") or line.endswith("\\"):
            close()
            continue
        item = LIST.match(text)
        if item:
            close()
            cur = [i, i, prefix, lead, lead + len(item.group(0))]
        elif cur and prefix == cur[2] and lead == cur[4]:
            cur[1] = i
        else:
            close()
            if lead >= 4 and not rs:
                continue
            cur = [i, i, prefix, lead, lead]
    close()
    return out


def broken(lines, para, old, rs):
    first, last = para[0], para[1]
    if any(len(lines[k]) > WIDTH and lines[k].strip() not in old for k in range(first, last + 1)):
        return True
    for k in range(first, last):
        p, lead, text = split(lines[k], rs)
        room = WIDTH - len(p) - lead
        nxt = split(lines[k + 1], rs)[2]
        if re.search(r"[.!?]$", text) and nxt[:1].isupper():
            continue
        if len(text) < SHORT * room and lines[k].strip() not in old:
            return True
    return False


def wrap(words, first_prefix, rest_prefix):
    """Greedy, at WIDTH; a line never starts with a word that would open a block."""
    out, cur, pre = [], [], first_prefix
    for w in words:
        if cur and len(pre) + len(" ".join(cur + [w])) > WIDTH:
            carry = [w]
            while OPENS.match(carry[0]) and len(cur) > 1:
                carry.insert(0, cur.pop())
            out.append(pre + " ".join(cur))
            pre, cur = rest_prefix, carry
        else:
            cur.append(w)
    out.append(pre + " ".join(cur))
    return out


def main():
    args = sys.argv[1:]
    fix = args[:1] == ["--fix"]
    if fix:
        args = args[1:]
    if len(args) < 2:
        sys.exit(__doc__)
    base, files = args[0], args[1:]
    total = 0
    for path in files:
        rs = path.endswith(".rs")
        if not (rs or path.endswith(".md")):
            continue
        shown = subprocess.run(["git", "show", f"{base}:{path}"], capture_output=True, text=True)
        old = {x.strip() for x in shown.stdout.split("\n")}
        lines = open(path).read().split("\n")
        found = [p for p in paragraphs(lines, rs) if broken(lines, p, old, rs)]
        total += len(found)
        for first, last, prefix, lead, hang in reversed(found):
            words = " ".join(split(x, rs)[2] for x in lines[first:last + 1]).split()
            new = wrap(words, prefix + " " * lead, prefix + " " * hang)
            if " ".join(split(x, rs)[2] for x in new).split() != words:
                sys.exit(f"{path}:{first + 1}: the words would change")
            if any(OPENS.match(split(x, rs)[2].split()[0]) for x in new[1:]):
                print(f"{path}:{first + 1}: a line would open a block; left as it is")
                continue
            if not fix:
                print(f"@@ {path}:{first + 1}-{last + 1}")
                print("\n".join("- " + x for x in lines[first:last + 1]))
                print("\n".join("+ " + x for x in new))
            lines[first:last + 1] = new
        if fix and found:
            open(path, "w").write("\n".join(lines))
    print(f"== {total} paragraphs" + (" re-wrapped" if fix else " to re-wrap"))


if __name__ == "__main__":
    main()
