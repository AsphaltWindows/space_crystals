"""After `comments.py strip`: give back the indentation a tag at the start of a comment's text took with it.
The strip rewrites lines in place, so line k of HEAD's file is line k of the working tree's."""
import re, subprocess, sys
COMMENT = re.compile(r"^(\s*//[/!]?)(.*)$")
FIX = "--fix" in sys.argv
n = 0
for path in subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True).stdout.split():
    old = subprocess.run(["git", "show", f"HEAD:{path}"], capture_output=True, text=True).stdout.split("\n")
    new = open(path).read().split("\n")
    changed = False
    for k, (a, b) in enumerate(zip(old, new)):
        if a == b:
            continue
        if path.endswith(".rs"):
            ma, mb = COMMENT.match(a), COMMENT.match(b)
            if not (ma and mb):
                continue
            pa, ta, pb, tb = ma.group(1), ma.group(2), mb.group(1), mb.group(2)
        else:
            pa, ta, pb, tb = "", a, "", b
        la, lb = len(ta) - len(ta.lstrip(" ")), len(tb) - len(tb.lstrip(" "))
        if lb < la and tb.strip():
            n += 1
            if n <= 6:
                print(f"{path}:{k+1}\n  - {a.rstrip()[:120]}\n  + {b.rstrip()[:120]}")
            new[k] = pb + " " * la + tb.lstrip(" ")
            changed = True
    if changed and FIX:
        open(path, "w").write("\n".join(new))
print(n, "lines lost indentation", "(fixed)" if FIX else "")
