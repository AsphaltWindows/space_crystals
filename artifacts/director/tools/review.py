#!/usr/bin/env python3
"""Review a comment cleanup: each change since a base commit, old lines and new, under a header `comments.py apply` takes.

  review.py <base> <path>...          the hunks of the files under these paths that changed since <base>
  review.py --risky <base> <path>...  only the hunks a script can't be trusted with (see `risks`), each with its risks

For each hunk:
  @@ <path>:<start>-<end> #<hash>    the new lines' range in the working tree and their hash, as `comments.py scan` prints
  - <old line>                       the line at <base>
  + <new line>                       the line now
  > <the next line of code>          in a .rs file, what the comment documents
A hunk that only deleted lines has no range of its own: its header names the line before it (`=`), and a spec that
restores something writes that line again, then the restored lines. `comments.py apply` refuses that range when the
line before is code; then, in a .rs file, restore the lines through a hunk next to it, or leave the deletion as it is.
"""

import difflib
import re
import hashlib
import os
import subprocess
import sys


def digest(lines):
    return hashlib.sha1("\n".join(lines).encode()).hexdigest()[:6]


QUOTE = re.compile(r'"[^"]*?\b\w+\W+\w+\W+\w+[^"]*?"')
CODE = re.compile(r"`[^`]*`")
HISTORY = re.compile(r"\bM\d+-[A-Za-z0-9]+|\b[Ss]lices? [A-Z]|\b[Pp]hases? [A-Z]{1,2}[a-z]?\d|[Dd]esign changes? \d|\b0\d{3}\b|\bQ\d{4}\b|plan decision")
CITE = re.compile(r"[\w/.-]+\.md(?: > [^`;)]+)?")
GARBLE = re.compile(r"[a-z]\. [a-z]|\bWhat added\b|, ,|\( |\s[,.;:)]\s|\b(\w+) \1\b|`, (?:however|which|so|and) |\b(?:and|or|the|a|of|to)[.;:]\s*$|^\s*[,.;:)]")
WORDS = re.compile(r"[A-Za-z]{3,}")


def bare(text):
    """Text without code spans and quotes, for counting what a hunk said besides them."""
    return QUOTE.sub("", CODE.sub("", text))


def outside_parens(text):
    depth, out = 0, []
    for ch in text:
        depth += ch == "("
        if depth == 0:
            out.append(ch)
        depth -= ch == ")" and depth > 0
    return "".join(out)


def woven(text, m):
    """Whether a quote is part of its sentence, so that deleting it breaks the sentence: not one right after a
    citation's colon or an opening parenthesis, and not one that starts the comment or a sentence."""
    before = text[: m.start()].rstrip()
    after = text[m.end():].lstrip()
    if in_code(text, m.start()):
        return False
    if not before or before.endswith(("(", ":", ".", ";", "—", "-")) or before.endswith("`:"):
        return not (not after or after[0] in ").;,")
    return True


def in_code(text, i):
    return text[:i].count("`") % 2 == 1


def risks(old, new):
    """Why a hunk needs a reader: what a regex rewrite gets wrong."""
    o, n = " ".join(x.strip() for x in old), " ".join(x.strip() for x in new)
    found = []
    quotes = [m for m in QUOTE.finditer(o) if not in_code(o, m.start())]
    prose = CODE.sub("", n)
    if any(m.group(0)[1:-1].strip() in prose for m in quotes if len(m.group(0)) > 30):
        found.append("quote kept as prose")
    elif n.strip() and any(m.group(0) not in n and woven(o, m) for m in quotes):
        found.append("quote removed")
    if HISTORY.search(outside_parens(CODE.sub("", o))):
        found.append("history in a sentence")
    lost = set(CITE.findall(o)) - set(CITE.findall(n))
    if lost:
        found.append("citation dropped")
    if not n.strip() and len(WORDS.findall(HISTORY.sub("", bare(o)))) > 12:
        found.append("block deleted")
    if any(GARBLE.search(x.strip().lstrip("/!").strip()) for x in new):
        found.append("garbled")
    return found


def changed(base, paths):
    out = subprocess.run(["git", "diff", "--name-only", base, "--", *paths], capture_output=True, text=True, check=True)
    return [p for p in out.stdout.split() if p.endswith((".rs", ".md")) and os.path.exists(p)]


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    risky = sys.argv[1] == "--risky"
    base, paths = (sys.argv[2], sys.argv[3:]) if risky else (sys.argv[1], sys.argv[2:])
    nh = nall = 0
    tally = {}
    for path in changed(base, paths):
        old = subprocess.run(["git", "show", f"{base}:{path}"], capture_output=True, text=True).stdout.split("\n")
        new = open(path).read().split("\n")
        rs = path.endswith(".rs")
        for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(None, old, new, autojunk=False).get_opcodes():
            if tag == "equal":
                continue
            nall += 1
            why = risks(old[i1:i2], new[j1:j2])
            for w in why:
                tally[w] = tally.get(w, 0) + 1
            if risky and not [w for w in why if w != "citation dropped"]:
                continue
            nh += 1
            if j2 > j1:
                print(f"@@ {path}:{j1 + 1}-{j2} #{digest(new[j1:j2])}" + (f" ({', '.join(why)})" if why else ""))
            else:
                k = max(j1 - 1, 0)
                print(f"@@ {path}:{k + 1}-{k + 1} #{digest(new[k:k + 1])} = only deleted; the line before:")
                print("= " + (new[k].strip() if rs else new[k]))
            for line in old[i1:i2]:
                print("- " + (line.strip() if rs else line))
            for line in new[j1:j2]:
                print("+ " + (line.strip() if rs else line))
            if rs:
                nxt = next((x.strip() for x in new[j2:j2 + 40] if x.strip() and not x.lstrip().startswith("//")), "")
                print("> " + nxt[:100])
    print(f"== {nh} hunks" + (f" of {nall}; risks: {tally}" if risky else ""))


if __name__ == "__main__":
    main()
