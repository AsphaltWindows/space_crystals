#!/usr/bin/env python3
"""Lists runs of N words or more (default 8) in comments and docs that repeat the design docs word for word.

Usage: design_overlap.py [--n N] [--repo DIR] [--rev REV]

Reads the design (artifacts/designer/design/**/*.md) and, like span_quotes.py, the comments of crates/**/*.rs
(trailing ones too) and docs/**/*.md outside fences (not docs/playtest/) and ARCHITECTURE.md, at REV or in the working
tree. A run is marked `lit` when its words are inside a string literal of the code (text the game shows), else `---`.
Output: `[lit|---] <words> file:line: <the run's words>`, then a count per file.
"""
import re
import subprocess
import sys
from collections import Counter

args = sys.argv[1:]
n, repo, rev = 8, ".", None
while args:
    a = args.pop(0)
    if a == "--n":
        n = int(args.pop(0))
    elif a == "--repo":
        repo = args.pop(0)
    elif a == "--rev":
        rev = args.pop(0)


def git(*cmd):
    return subprocess.run(["git", "-C", repo, *cmd], capture_output=True, text=True, check=True).stdout


names = (git("ls-tree", "-r", "--name-only", rev) if rev else git("ls-files")).split("\n")


def contents(paths):
    if not rev:
        out = {}
        for p in paths:
            with open(f"{repo}/{p}", encoding="utf-8") as fh:
                out[p] = fh.read()
        return out
    proc = subprocess.run(["git", "-C", repo, "cat-file", "--batch"], input="".join(f"{rev}:{p}\n" for p in paths).encode(),
                          capture_output=True, check=True)
    data, out, i = proc.stdout, {}, 0
    for p in paths:
        nl = data.index(b"\n", i)
        size = int(data[i:nl].split()[2])
        out[p] = data[nl + 1:nl + 1 + size].decode("utf-8")
        i = nl + 1 + size + 1
    return out


def scanned(f):
    if f.startswith("docs/playtest/"):
        return False
    return (f.startswith("crates/") and f.endswith(".rs")) or (f.startswith("docs/") and f.endswith(".md")) or f == "ARCHITECTURE.md"


design_names = [f for f in names if f.startswith("artifacts/designer/design/") and f.endswith(".md")]
code_names = [f for f in names if f and scanned(f)]
texts = contents(design_names + code_names)

WORD = re.compile(r"[a-z0-9]+(?:['’][a-z]+)?")
STRING = re.compile(r'"((?:\\.|[^"\\])*)"')


def words(text):
    return WORD.findall(text.lower())


design = set()
for f in design_names:
    w = words(texts[f])
    for i in range(len(w) - n + 1):
        design.add(hash(" ".join(w[i:i + n])))

literals = []
for f in code_names:
    if f.endswith(".rs"):
        for line in texts[f].split("\n"):
            if line.lstrip().startswith("//"):
                continue
            for m in STRING.finditer(line):
                lw = words(m.group(1))
                if len(lw) >= n:
                    literals.append(" ".join(lw))
literal_blob = "\n".join(literals)

COMMENT_ONLY = re.compile(r"^\s*//[/!]?\s?(.*)$")


def blocks_rs(t):
    blocks, cur = [], []
    for i, line in enumerate(t.split("\n")):
        m = COMMENT_ONLY.match(line)
        if m:
            cur.append((i, m.group(1)))
            continue
        if cur:
            blocks.append(cur)
            cur = []
        stripped = STRING.sub('""', line)
        at = stripped.find("//")
        if at >= 0 and not stripped[:at].rstrip().endswith(":"):
            blocks.append([(i, stripped[at + 2:])])
    if cur:
        blocks.append(cur)
    return blocks


def blocks_md(t):
    blocks, cur, fence = [], [], False
    for i, line in enumerate(t.split("\n")):
        if line.lstrip().startswith("```"):
            fence = not fence
            if cur:
                blocks.append(cur)
                cur = []
            continue
        if fence:
            continue
        if line.strip():
            cur.append((i, line))
        elif cur:
            blocks.append(cur)
            cur = []
    if cur:
        blocks.append(cur)
    return blocks


runs = []
for f in code_names:
    t = texts[f]
    for b in blocks_rs(t) if f.endswith(".rs") else blocks_md(t):
        toks = []
        for i, part in b:
            # A citation (`path/file.md > Section`) names the design, it doesn't quote it.
            part = re.sub(r"`[^`]*\.md(?: > [^`]*)?`", " ", part)
            part = re.sub(r"[\w./-]+\.md(?:\s*>\s*[^`,;:()\n—]*)?", " ", part)
            toks += [(w, i) for w in words(part)]
        covered = [False] * len(toks)
        for j in range(len(toks) - n + 1):
            if hash(" ".join(w for w, _ in toks[j:j + n])) in design:
                for k in range(j, j + n):
                    covered[k] = True
        j = 0
        while j < len(toks):
            if not covered[j]:
                j += 1
                continue
            k = j
            while k < len(toks) and covered[k]:
                k += 1
            text = " ".join(w for w, _ in toks[j:k])
            runs.append((f, toks[j][1] + 1, k - j, "lit" if text in literal_blob else "---", text))
            j = k

for f, line, count, mark, text in runs:
    print(f"[{mark}] {count:3d} {f}:{line}: {text[:160]}")
per = Counter(f for f, _, _, mark, _ in runs if mark == "---")
print(f"== {sum(per.values())} runs of {n}+ words in {len(per)} files (not literals); literals: "
      f"{sum(1 for r in runs if r[3] == 'lit')}")
for f, c in per.most_common(15):
    print(f"   {c:4d} {f}")
