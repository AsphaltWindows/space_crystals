#!/usr/bin/env python3
"""The comment blocks that repeat the design word for word, as a worklist for `comments.py apply`.

  overlap_scan.py [--n N] <path>...          each block with a run of N words or more (default 8) copied from the design
  overlap_scan.py [--n N] --count <path>...  the runs left per file, and the totals

Run it from the repository's root (a worktree's too): the design is read from artifacts/designer/design/. A path is a
file or a folder (its .rs and .md files), as for comments.py, whose blocks and hashes this uses: a .rs file's runs of
comment-only lines, a .md file's paragraphs outside fences. `docs/playtest/` is skipped, as the rule test skips it.

For each block: its header `@@ <path>:<start>-<end> #<hash>`, its lines, then `! <k> words: <the copied words>` for
each run, and in a .rs file `> <the next line of code>`. A comment after code on its line is listed as
`@@ <path>:<line> trailing`, for the Edit tool: `comments.py apply` refuses a line of code. A citation
(`path/file.md > Section`) and a string literal of the code (text the game shows) don't count as copies.
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import comments  # noqa: E402

args = sys.argv[1:]
n, count = 8, False
paths = []
while args:
    a = args.pop(0)
    if a == "--n":
        n = int(args.pop(0))
    elif a == "--count":
        count = True
    else:
        paths.append(a)
if not paths:
    sys.exit(__doc__)

WORD = re.compile(r"[a-z0-9]+(?:['’][a-z]+)?")
STRING = re.compile(r'"((?:\\.|[^"\\])*)"')
CITE_SPAN = re.compile(r"`[^`]*\.md(?: > [^`]*)?`")
CITE = re.compile(r"[\w./-]+\.md(?:\s*>\s*[^`,;:()\n—]*)?")


def words(text):
    return WORD.findall(text.lower())


design = set()
for root, _, names in os.walk("artifacts/designer/design"):
    for name in names:
        if name.endswith(".md"):
            w = words(open(os.path.join(root, name), encoding="utf-8").read())
            for i in range(len(w) - n + 1):
                design.add(hash(" ".join(w[i:i + n])))
if not design:
    sys.exit("no design read: run from the repository's root")

literals = []
for root, dirs, names in os.walk("crates"):
    dirs[:] = [d for d in dirs if d != "target"]
    for name in names:
        if name.endswith(".rs"):
            for line in open(os.path.join(root, name), encoding="utf-8"):
                if not line.lstrip().startswith("//"):
                    literals += [" ".join(words(m.group(1))) for m in STRING.finditer(line) if len(words(m.group(1))) >= n]
literal_blob = "\n".join(literals)


def runs(texts):
    """The copied runs in a block's texts, each as its words."""
    toks = []
    for t in texts:
        toks += words(CITE.sub(" ", CITE_SPAN.sub(" ", t)))
    covered = [False] * len(toks)
    for j in range(len(toks) - n + 1):
        if hash(" ".join(toks[j:j + n])) in design:
            for k in range(j, j + n):
                covered[k] = True
    out, j = [], 0
    while j < len(toks):
        if covered[j]:
            k = j
            while k < len(toks) and covered[k]:
                k += 1
            text = " ".join(toks[j:k])
            if text not in literal_blob:
                out.append(text)
            j = k
        else:
            j += 1
    return out


per_file, total_runs, total_words, long_runs = {}, 0, 0, 0
for path in comments.files(paths):
    if "docs/playtest/" in path.replace(os.sep, "/"):
        continue  # the playtest docs are the user's, outside the rule
    lines = comments.read(path)
    code = comments.fenced(path, lines)
    found = []
    for i, j in comments.blocks(path, lines):
        texts = [comments.text_of(path, lines[k]) for k in range(i, j + 1) if not code[k]]
        r = runs(texts)
        if r:
            found.append((i, j, r))
    trailing = []
    if path.endswith(".rs"):
        for i, line in enumerate(lines):
            if comments.COMMENT.match(line):
                continue
            stripped = STRING.sub('""', line)
            at = stripped.find("//")
            if at >= 0 and not stripped[:at].rstrip().endswith(":"):
                r = runs([stripped[at + 2:]])
                if r:
                    trailing.append((i, r))
    if not found and not trailing:
        continue
    all_runs = [x for _, _, r in found for x in r] + [x for _, r in trailing for x in r]
    per_file[path] = all_runs
    total_runs += len(all_runs)
    total_words += sum(len(x.split()) for x in all_runs)
    long_runs += sum(1 for x in all_runs if len(x.split()) >= 10)
    if count:
        continue
    for i, j, r in found:
        print(f"@@ {path}:{i + 1}-{j + 1} #{comments.digest(lines[i:j + 1])}")
        for k in range(i, j + 1):
            print(lines[k].strip() if path.endswith(".rs") else lines[k])
        for x in r:
            print(f"! {len(x.split())} words: {x}")
        if path.endswith(".rs"):
            nxt = next((x.strip() for x in lines[j + 1:j + 4] if x.strip()), "")
            print("> " + nxt[:100])
    for i, r in trailing:
        print(f"@@ {path}:{i + 1} trailing")
        print(lines[i].strip())
        for x in r:
            print(f"! {len(x.split())} words: {x}")

if count:
    for path, r in sorted(per_file.items(), key=lambda kv: -len(kv[1])):
        print(f"{len(r):5} {path}")
print(f"== {total_runs} runs of {n} words or more ({long_runs} of 10 or more), {total_words} words, in {len(per_file)} files")
