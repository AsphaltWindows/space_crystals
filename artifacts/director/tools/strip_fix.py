"""After `comments.py strip`: find (and with --fix, mend) what the strip itself broke, line by line against HEAD.
The strip rewrites lines in place, so line k of HEAD's file is line k of the working tree's."""
import re, subprocess, sys
FIX = "--fix" in sys.argv
PATTERNS = [
    ("broken bold", re.compile(r"(^|[\s(\[])\*\* (?=\S)"), r"\1**"),
    ("empty bold", re.compile(r"\s?\*\*\*\*"), ""),
    ("paren space", re.compile(r"\((?: +|(?=[,;] ))[,;]? *"), "("),
    ("empty paren", re.compile(r" ?\(\s*\)"), ""),
    ("space before punct", re.compile(r"(?<=[^\s/*!]) +(?=[,.;:)](?:\s|$))"), ""),
]
files = subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True).stdout.split()
counts, shown = {}, 0
for path in files:
    old = subprocess.run(["git", "show", f"HEAD:{path}"], capture_output=True, text=True).stdout.split("\n")
    new = open(path).read().split("\n")
    if len(old) != len(new):
        print("LINE COUNT CHANGED:", path); continue
    changed = False
    for k, (a, b) in enumerate(zip(old, new)):
        if a == b:
            continue
        for name, pat, rep in PATTERNS:
            if len(pat.findall(b)) > len(pat.findall(a)):
                counts[name] = counts.get(name, 0) + 1
                if shown < 14 and not FIX:
                    print(f"{name}: {path}:{k+1}\n  - {a.strip()[:150]}\n  + {b.strip()[:150]}"); shown += 1
                if FIX:
                    b = pat.sub(rep, b); new[k] = b; changed = True
    if changed:
        open(path, "w").write("\n".join(new))
print(counts)
