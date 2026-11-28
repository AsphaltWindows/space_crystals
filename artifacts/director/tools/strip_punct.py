"""After `comments.py strip`: a continuation line that now begins with the punctuation that followed a deleted tag
(`; the Recruits'`) gives it to the line before. Only lines the strip changed, in .rs comments and .md files."""
import re, subprocess, sys
COMMENT = re.compile(r"^(\s*//[/!]?)(\s*)([;:,.])\s+(\S.*)$")
MD = re.compile(r"^(\s*)([;:,.])\s+(\S.*)$")
FIX = "--fix" in sys.argv
n = long = 0
for path in subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True).stdout.split():
    old = subprocess.run(["git", "show", f"HEAD:{path}"], capture_output=True, text=True).stdout.split("\n")
    new = open(path).read().split("\n")
    changed = False
    for k in range(1, min(len(old), len(new))):
        if old[k] == new[k]:
            continue
        m = (COMMENT if path.endswith(".rs") else MD).match(new[k])
        prev = new[k - 1]
        if not m or not prev.strip() or (path.endswith(".rs") and not prev.lstrip().startswith("//")):
            continue
        if path.endswith(".rs"):
            mark, ind, p, rest = m.groups()
            new[k] = mark + ind + rest
        else:
            ind, p, rest = m.groups()
            new[k] = ind + rest
        new[k - 1] = prev.rstrip() + p
        long += len(new[k - 1]) > 120
        n += 1
        if n <= 4:
            print(f"{path}:{k}\n  {new[k-1].strip()[-70:]}\n  {new[k].strip()[:70]}")
        changed = True
    if changed and FIX:
        open(path, "w").write("\n".join(new))
print(n, "lines", "fixed" if FIX else "found", f"({long} now over 120 columns)")
