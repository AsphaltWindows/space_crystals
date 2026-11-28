#!/usr/bin/env python3
"""Split the cleanup's risky hunks into review shares: run from the checkout that holds every CL commit.

  clr_shares.py <base> <target KB> <out dir>    writes <out dir>/share_NN.txt (one file per line) and prints each share

Each file's weight is the size of `review.py --risky <base> <file>` plus `comments.py scan <file>`. Files keep their
path order, so a share holds neighbours, and a share closes once it reaches the target.
"""

import os
import subprocess
import sys

TOOLS = os.path.dirname(os.path.abspath(__file__))


def weight(base, path):
    risky = subprocess.run(["python3", f"{TOOLS}/review.py", "--risky", base, path], capture_output=True, text=True)
    scan = subprocess.run(["python3", f"{TOOLS}/comments.py", "scan", path], capture_output=True, text=True)
    lines = risky.stdout.split("\n")
    hunks = sum(1 for x in lines if x.startswith("@@ "))
    blocks = sum(1 for x in scan.stdout.split("\n") if x.startswith("@@ "))
    size = (len(risky.stdout) if hunks else 0) + (len(scan.stdout) if blocks else 0)
    return size, hunks, blocks


def main():
    base, target, out = sys.argv[1], int(sys.argv[2]) * 1024, sys.argv[3]
    os.makedirs(out, exist_ok=True)
    names = subprocess.run(["git", "diff", "--name-only", base, "--", "crates", "docs", "ARCHITECTURE.md"],
                           capture_output=True, text=True, check=True).stdout.split()
    names = sorted(p for p in names if p.endswith((".rs", ".md")) and not p.startswith("docs/playtest/"))
    shares, cur, size = [], [], 0
    for p in names:
        w, h, b = weight(base, p)
        if not w:
            continue
        cur.append((p, w, h, b))
        size += w
        if size >= target:
            shares.append(cur)
            cur, size = [], 0
    if cur:
        shares.append(cur)
    for i, share in enumerate(shares, 1):
        with open(f"{out}/share_{i:02}.txt", "w") as f:
            f.write("\n".join(p for p, *_ in share) + "\n")
        kb = sum(w for _, w, _, _ in share) // 1024
        hunks = sum(h for _, _, h, _ in share)
        blocks = sum(b for *_, b in share)
        print(f"share_{i:02}: {len(share)} files, {kb} KB, {hunks} risky hunks, {blocks} blocks left; "
              f"{share[0][0]} .. {share[-1][0]}")


if __name__ == "__main__":
    main()
