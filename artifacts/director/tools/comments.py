#!/usr/bin/env python3
"""Comment cleanup: find, strip and replace the comments that quote the design or record history.

  comments.py count <path>...    flagged lines per file, most first
  comments.py scan <path>...     the blocks to clean, each with its line range and a hash
  comments.py strip <path>...    delete bare history tags, like `(slice M5-T)` or `(0499)`, from comment lines
  comments.py apply <spec>...    replace or delete blocks, as a spec lists them

A path is a file or a folder (its .rs and .md files). In a .rs file only comment lines (`//`, `///` or `//!` first on
their line) are read or changed, so code can't change. In a .md file, any line.

A spec lists blocks, each as its header line from `scan`, `@@ <path>:<start>-<end> #<hash>`, followed by its new lines:
none deletes the block. In a .rs file each new line starts with its marker (`//`, `///` or `//!`), and the block's
indentation is added. A line over 120 columns is wrapped at a space, its continuation lined up under its text (under
a list item's text, past its bullet). Line numbers are the scan's: apply works on each file from the bottom up, and
refuses a block whose lines changed since the scan (the hash), or, in a .rs file, a range with a line of code.
"""

import hashlib
import os
import re
import sys

WIDTH = 120
COMMENT = re.compile(r"^(\s*)(//[/!]?)(.*)$")

# A history tag: a slice name, a design change or question number, as `strip` deletes them inside parentheses.
TAG = r"(?:(?:[Ss]lice|[Pp]hase) )?M\d+-[A-Za-z0-9]+|(?:[Dd]esign )?[Cc]hanges? 0\d{3}|0\d{3}|Q\d{4}"
GROUP = re.compile(rf"\s*\((?:{TAG})(?:(?:,|;|, and| and) (?:{TAG}))*\)")
PREFIX = re.compile(r"^(\s*)(?:[Ss]lice|[Pp]hase) M\d+-[A-Za-z0-9]+(?:'s)?[:,] +([a-z])?")
PLACEHOLDER = re.compile(r"Placeholder \(Q\d{4}[^)]*\)")

FLAGS = [
    re.compile(r"\bM\d+-[A-Za-z0-9]+"),  # a slice: M5-T
    re.compile(r"\b[Ss]lices? [A-Z]{1,2}\d?\b"),  # a slice by its letter: slice Q, slices A1
    re.compile(r"\*\*\([A-Z]\)\*\*"),  # a slice's change mark: **(D)**
    re.compile(r"\b[Pp]hases? (?:[A-Z]{1,2}[a-z]?\d+[a-z]?\d?|[A-Z]{2}\d?)\b"),  # a phase: A5, R3c, AQe2, CP (not 5d)
    re.compile(r"\b0\d{3}\b"),  # a design change number
    re.compile(r"\bQ\d{4}\b"),  # a question number (outside a Placeholder mark)
    re.compile(r"\b[Pp]lan decisions?\b"),
    re.compile(r"\b[DT]\d{2}\b|\b[Rr]isk R\d+\b|\bthe M\d+ plan\b"),  # a plan decision or risk by its id: T78, D39, risk R11
    re.compile(r"\b[Pp]lan(?:'s)? (?:acceptance|§|risk)|\b[Tt]he plan's\b|artifacts/director/"),  # the Director's plan
]
OPENS = re.compile(r">|(?:[-*+]|\d+[.)]|#+)(?:\s|$)")
QUOTED = re.compile(r'"[^"]*"')  # quote marks pair in order: a closing mark never opens the next quote
THREE = re.compile(r"\b\w+\W+\w+\W+\w+")  # a quoted passage of three words or more


def files(paths):
    for p in paths:
        if os.path.isdir(p):
            for root, dirs, names in os.walk(p):
                dirs[:] = sorted(d for d in dirs if d not in ("target", ".git"))
                for n in sorted(names):
                    if n.endswith((".rs", ".md")):
                        yield os.path.join(root, n)
        elif p.endswith((".rs", ".md")):
            yield p


def text_of(path, line):
    """The part of a line the tool may read: a .rs line's comment text, or None for code; a .md line whole."""
    if path.endswith(".md"):
        return line
    m = COMMENT.match(line)
    return m.group(3) if m else None


def flagged(text):
    t = PLACEHOLDER.sub("", re.sub(r"`[^`]*`", "", text))
    if any(f.search(t) for f in FLAGS) or t.count('"') % 2 == 1:
        return True
    return any(THREE.search(m.group(0)) for m in QUOTED.finditer(t))


def fenced(path, lines):
    """For each line, whether it is in a fenced code block (fences included), in a .md file or a doc comment."""
    out, inside = [], False
    for line in lines:
        t = text_of(path, line)
        fence = t is not None and t.strip().startswith("```")
        out.append(inside or fence)
        inside ^= fence
    return out


def read(path):
    with open(path) as f:
        return f.read().split("\n")


def blocks(path, lines):
    """Runs of readable lines: a .rs file's comment lines, a .md file's paragraphs."""
    i = 0
    while i < len(lines):
        t = text_of(path, lines[i])
        if t is None or (path.endswith(".md") and not lines[i].strip()):
            i += 1
            continue
        j = i
        while j + 1 < len(lines):
            u = text_of(path, lines[j + 1])
            if u is None or (path.endswith(".md") and not lines[j + 1].strip()):
                break
            j += 1
        yield i, j
        i = j + 1


def digest(lines):
    return hashlib.sha1("\n".join(lines).encode()).hexdigest()[:6]


def count(paths):
    rows, total = [], 0
    for path in files(paths):
        n = sum(1 for line in read(path) if (t := text_of(path, line)) is not None and flagged(t))
        if n:
            rows.append((n, path))
            total += n
    for n, path in sorted(rows, reverse=True):
        print(f"{n:6} {path}")
    print(f"{total} flagged lines in {len(rows)} files")


def scan(paths):
    nb = nl = 0
    for path in files(paths):
        lines = read(path)
        code = fenced(path, lines)
        for i, j in blocks(path, lines):
            # The block is read as one text, so a quote or a code span wrapped across lines pairs up.
            if not flagged(" ".join(text_of(path, lines[k]).strip() for k in range(i, j + 1) if not code[k])):
                continue
            nb += 1
            nl += j - i + 1
            print(f"@@ {path}:{i + 1}-{j + 1} #{digest(lines[i:j + 1])}")
            for k in range(i, j + 1):
                print(lines[k].strip() if path.endswith(".rs") else lines[k])
            if path.endswith(".rs"):
                nxt = next((x.strip() for x in lines[j + 1:j + 4] if x.strip()), "")
                print("> " + nxt[:100])
    print(f"== {nb} blocks, {nl} lines")


def strip_text(text):
    """A comment's text without its bare history tags."""
    out = PREFIX.sub(lambda m: m.group(1) + (m.group(2).upper() if m.group(2) else ""), text)

    def drop(m):
        before = out[: m.start()].rstrip("*_ ")
        return m.group(0) if before.endswith("Placeholder") else ""

    new = GROUP.sub(drop, out)
    if text.startswith(" ") and new and not new.startswith(" "):
        new = " " + new
    return new


def strip(paths):
    total = 0
    for path in files(paths):
        lines, n = read(path), 0
        for k, line in enumerate(lines):
            if path.endswith(".md"):
                new = strip_text(line)
            else:
                m = COMMENT.match(line)
                if not m:
                    continue
                new = m.group(1) + m.group(2) + strip_text(m.group(3))
            if new != line:
                lines[k] = new
                n += 1
        if n:
            with open(path, "w") as f:
                f.write("\n".join(lines))
            print(f"{n:5} {path}")
            total += n
    print(f"{total} lines changed")


def wrap(line, md):
    if len(line) <= WIDTH or (md and line.lstrip().startswith("|")):
        return [line]
    if md:
        m = re.match(r"^(\s*)((?:[-*]|\d+\.) )?", line)
        lead, cont = "", m.group(1) + " " * len(m.group(2) or "")
    else:
        m = re.match(r"^(\s*//[/!]?)( *)((?:[-*]|\d+\.) )?", line)
        lead, cont = "", m.group(1) + m.group(2) + " " * len(m.group(3) or "")
        if not m.group(2):
            cont = m.group(1) + " "
    out, cur = [], line
    while len(cur) > WIDTH:
        cut = cur.rfind(" ", len(cont) + 1, WIDTH + 1)
        # Never cut before a `>`, a list marker or a heading: the new line would open a block quote, a list or a heading.
        while cut > len(cont) and OPENS.match(cur[cut + 1:]):
            cut = cur.rfind(" ", len(cont) + 1, cut)
        if cut <= len(cont):
            break
        out.append(cur[:cut].rstrip())
        cur = cont + cur[cut + 1:].lstrip()
    out.append(cur)
    return out


def apply(specs):
    sections = []
    for spec in specs:
        cur = None
        for raw in read(spec):
            m = re.match(r"^@@ (\S+):(\d+)-(\d+) #([0-9a-f]{6})(?:\s+\(.*\)|\s+=.*)?\s*$", raw)
            if m:
                cur = [m.group(1), int(m.group(2)), int(m.group(3)), m.group(4), []]
                sections.append(cur)
            elif cur is not None and raw.strip():
                cur[4].append(raw)
    by_file = {}
    for s in sections:
        by_file.setdefault(s[0], []).append(s)
    done = refused = 0
    for path, secs in sorted(by_file.items()):
        md = path.endswith(".md")
        lines = read(path)
        secs.sort(key=lambda s: s[1], reverse=True)
        floor = len(lines) + 1
        for _, a, b, h, new in secs:
            old = lines[a - 1:b]
            why = None
            if b >= floor or a > b:
                why = "overlaps another block"
            elif digest(old) != h:
                why = "changed since the scan"
            elif not md and not all(COMMENT.match(x) for x in old):
                why = "a line of code in the range"
            elif not md and not all(x.lstrip().startswith("//") for x in new):
                why = "a new line without a comment marker"
            if why:
                print(f"REFUSED {path}:{a}-{b}: {why}")
                refused += 1
                continue
            floor = a
            indent = "" if md else COMMENT.match(old[0]).group(1)
            out = [w for x in new for w in wrap(x if md else indent + x.lstrip(), md)]
            lines[a - 1:b] = out
            if not out and 1 < a <= len(lines) and not lines[a - 2].strip() and not lines[a - 1].strip():
                del lines[a - 1]
            done += 1
        while len(lines) > 1 and not lines[0].strip():
            del lines[0]
        with open(path, "w") as f:
            f.write("\n".join(lines))
    print(f"applied {done} blocks, refused {refused}")
    return 1 if refused else 0


def main():
    if len(sys.argv) < 3 or sys.argv[1] not in ("count", "scan", "strip", "apply"):
        sys.exit(__doc__)
    cmd, args = sys.argv[1], sys.argv[2:]
    sys.exit({"count": count, "scan": scan, "strip": strip, "apply": apply}[cmd](args) or 0)


if __name__ == "__main__":
    main()
