#!/usr/bin/env python3
"""Count what the comment rule would flag, matching each comment block (or markdown paragraph) as one text.

  blockscan.py [-v <kind>] <root>    tallies by kind; with -v, lists that kind's hits as file:line: text
"""
import os
import re
import sys

WORDS3 = re.compile(r"\b\w+\W+\w+\W+\w+")
COMMENT = re.compile(r"^\s*(///|//!|//)(.*)$")
PLACEHOLDER = re.compile(r"Placeholder \(Q\d{4}[^)]*\)")
KINDS = {
    "slice": re.compile(r"\bM\d+-[A-Za-z0-9]+|\b[Ss]lices? [A-Z]{1,2}\d?\b(?! [a-z]+\b(?<=\bof))|\*\*\([A-Z]\)\*\*"),
    "phase": re.compile(r"\b[Pp]hases? (?:[A-Z]{1,2}[a-z]?\d+[a-z]?\d?|[A-Z]{2}\d?)\b"),
    "change": re.compile(r"\b0\d{3}\b"),
    "question": re.compile(r"\bQ\d{4}\b"),
    "plan": re.compile(r"\bplan decisions?\b|\b[Pp]lan(?:'s)? (?:acceptance|§|risk)|\b[Tt]he plan's\b|\b[Pp]lan §|artifacts/director/"),
    "quote": re.compile(r'"[^"]*?\b\w+\W+\w+\W+\w+[^"]*?"'),
}


def blocks(path):
    lines = open(path, errors="replace").read().split("\n")
    rs = path.endswith(".rs")
    cur, start, marker, fence = [], 0, None, False
    for i, line in enumerate(lines + [""]):
        if rs:
            m = COMMENT.match(line)
            mk, text = (m.group(1), m.group(2)) if m else (None, None)
        else:
            if line.lstrip().startswith("```"):
                fence = not fence
                mk, text = None, None
            else:
                mk, text = ("md", line) if line.strip() and not fence else (None, None)
        if mk and mk == marker:
            cur.append(text)
            continue
        if cur:
            yield start + 1, " ".join(x.strip() for x in cur)
        cur, start, marker = ([text], i, mk) if mk else ([], i, None)


def main():
    args = sys.argv[1:]
    verbose = None
    if args[:1] == ["-v"]:
        verbose, args = args[1], args[2:]
    root = args[0]
    tally, files = {}, {}
    for d, dirs, names in os.walk(root):
        dirs[:] = sorted(x for x in dirs if x not in ("target", ".git", "artifacts", "playtest", ".claude"))
        for n in sorted(names):
            p = os.path.join(d, n)
            rel = os.path.relpath(p, root)
            if not (n.endswith(".rs") or n.endswith(".md")) or not (rel.startswith(("crates/", "docs/")) or rel == "ARCHITECTURE.md"):
                continue
            for line, text in blocks(p):
                t = PLACEHOLDER.sub("", re.sub(r"`[^`]*`", "", text))
                for kind, rx in KINDS.items():
                    if kind == "quote":
                        # Quote marks pair in order, first with second: a closing mark never opens the next quote.
                        hits = [m for m in re.finditer(r'"[^"]*"', t) if WORDS3.search(m.group(0))]
                    else:
                        hits = list(rx.finditer(t))
                    if hits:
                        tally[kind] = tally.get(kind, 0) + 1
                        files.setdefault(kind, set()).add(rel)
                        if verbose == kind:
                            m = hits[0]
                            print(f"{rel}:{line}: {t[max(0, m.start() - 40):m.end() + 20][:150]}")
    for kind in KINDS:
        print(f"{kind}: {tally.get(kind, 0)} blocks in {len(files.get(kind, ()))} files")


if __name__ == "__main__":
    main()
