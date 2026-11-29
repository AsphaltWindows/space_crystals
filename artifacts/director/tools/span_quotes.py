#!/usr/bin/env python3
"""Lists double-quoted passages of three words or more inside code spans (`"..."`) in comments and docs.

Usage: span_quotes.py [--rev REV] [--repo DIR]

Reads crates/**/*.rs (comments, trailing ones too), docs/**/*.md (outside fences, not docs/playtest/) and
ARCHITECTURE.md, at REV (default: the working tree of DIR, default the cwd). Each hit is marked `lit` when its words
are a string literal in the code (text the game shows), else `---`. Output: `[lit|---] file:line: quote`.
"""
import re
import subprocess
import sys

args = sys.argv[1:]
rev = None
repo = "."
while args:
    a = args.pop(0)
    if a == "--rev":
        rev = args.pop(0)
    elif a == "--repo":
        repo = args.pop(0)


def git(*cmd, inp=None):
    return subprocess.run(["git", "-C", repo, *cmd], input=inp, capture_output=True, text=True, check=True).stdout


if rev:
    names = git("ls-tree", "-r", "--name-only", rev).split("\n")
else:
    names = git("ls-files").split("\n")


def wanted(f):
    if f.startswith("docs/playtest/"):
        return False
    return (f.startswith("crates/") and f.endswith(".rs")) or (f.startswith("docs/") and f.endswith(".md")) or f == "ARCHITECTURE.md"


names = [f for f in names if f and wanted(f)]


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


texts = contents(names)
STRING = re.compile(r'"((?:\\.|[^"\\])*)"')
WS = re.compile(r"\s+")


def norm(s):
    return WS.sub(" ", s.replace("**", "").replace("\\n", " ")).strip().lower()


literals = set()
for f, t in texts.items():
    if f.endswith(".rs"):
        for line in t.split("\n"):
            code = line.split("//")[0] if not line.lstrip().startswith("//") else ""
            for m in STRING.finditer(code):
                if " " in m.group(1):
                    literals.add(norm(m.group(1)))
literal_blob = "\n".join(literals)

COMMENT_ONLY = re.compile(r"^\s*//[/!]?\s?(.*)$")
ITEM = re.compile(r"^\s*([-*+]|\d+[.)])\s")
SPAN = re.compile(r"`([^`]+)`")
THREE = re.compile(r"\b\w+\W+\w+\W+\w+")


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
        if ITEM.match(line) and cur:
            blocks.append(cur)
            cur = []
        if line.strip():
            cur.append((i, line))
        elif cur:
            blocks.append(cur)
            cur = []
    if cur:
        blocks.append(cur)
    return blocks


hits = []
for f in names:
    t = texts[f]
    for b in blocks_rs(t) if f.endswith(".rs") else blocks_md(t):
        joined, starts = "", []
        for i, part in b:
            starts.append((len(joined), i))
            joined += part + " "
        for span in SPAN.finditer(joined):
            for q in STRING.finditer(span.group(1)):
                if not THREE.search(q.group(1)):
                    continue
                pos = span.start(1) + q.start()
                line = max(i for at, i in starts if at <= pos) + 1
                text = WS.sub(" ", q.group(1)).strip()
                key = norm(text)
                lit = key in literals or (len(key) > 8 and key in literal_blob)
                hits.append((f, line, "lit" if lit else "---", text))

for f, line, mark, text in hits:
    print(f"[{mark}] {f}:{line}: {text[:150]}")
