#!/usr/bin/env bash
# Usage: build_perf_lto.sh <sha> <name>... : builds the sim's perf test binary at each sha with one codegen unit and fat
# LTO, each in its own target dir under one throwaway detached worktree (`.claude/worktrees/perf-lto`, moved to each sha
# in turn), and copies it to target/perf/<name> in the main checkout. Pairs of arguments: sha, then the stored name
# (e.g. `58482c39 58482c39-m10end-lto 254d8bde 254d8bde-m11end-lto`). Run it on a quiet machine: about 2 minutes a
# binary. Then `perfab.sh 2 5 <A> <B> <tests>` (tests: `<B> --list --ignored | sed -n 's/: test$//p'`). Remove the
# worktree after: `git worktree remove --force /home/iv/dev/space_crystals/.claude/worktrees/perf-lto`.
M=/home/iv/dev/space_crystals
WT=$M/.claude/worktrees/perf-lto
[ $(($# % 2)) -eq 0 ] && [ $# -gt 0 ] || { echo "usage: $0 <sha> <name> [<sha> <name>]..."; exit 2; }
[ -d "$WT" ] || git -C "$M" worktree add -q --detach "$WT" "$1" || { echo "worktree add failed"; exit 1; }
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 CARGO_PROFILE_RELEASE_LTO=fat
while [ $# -gt 0 ]; do
  sha=$1 name=$2; shift 2
  git -C "$WT" checkout -q --detach "$sha" || { echo "no $sha"; exit 1; }
  bin=$( (cd "$WT" && CARGO_TARGET_DIR="$WT/target-lto-$sha" cargo test -p sc_sim --release --test perf --no-run \
      --message-format=json 2>/dev/null) | python3 -c '
import json, sys
for line in sys.stdin:
    try:
        d = json.loads(line)
    except ValueError:
        continue
    if d.get("reason") == "compiler-artifact" and d.get("executable") and d["target"]["name"] == "perf":
        print(d["executable"])' | tail -1)
  [ -x "$bin" ] || { echo "build of $sha failed"; exit 1; }
  cp "$bin" "$M/target/perf/$name" && echo "built $name: $(stat -c %s "$M/target/perf/$name") bytes $(date +%H:%M)"
done
