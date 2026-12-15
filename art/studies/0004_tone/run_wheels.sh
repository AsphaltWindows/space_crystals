#!/usr/bin/env bash
# Study 0004, bigger wheels: repaint earlier rounds' paintings with the wheel size the user chose in round 4.
# Usage: run_wheels.sh OUT_DIR ROUND...    e.g. run_wheels.sh OUT t1 t2 t3
# Each OUT/ROUND/<model>_<variant>_0.jpg is edited by Nano Banana Pro (the faithful editor) with
# prompts/wheels_common.txt + prompts/wheels_1.txt ("bigger") into OUT/ROUNDw/<model>_<variant>_0.jpg,
# keyed by the original painting. Outputs that already exist are kept. Three requests at a time.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
tool="$here/../../tools/nano_banana.py"
out="$1"; shift
prompt="$out/wheels_bigger_prompt.txt"
cat "$here/prompts/wheels_common.txt" "$here/prompts/wheels_1.txt" > "$prompt"
for r in "$@"; do
  mkdir -p "$out/${r}w"
  for f in "$out/$r"/*_0.jpg; do
    b="$(basename "$f" _0.jpg)"
    [ -e "$out/${r}w/${b}_0.jpg" ] && continue
    python3 "$tool" gen gemini-3-pro-image "$out/${r}w/$b" --prompt-file "$prompt" --image "$f" --aspect 1:1 --size 1K &
    while [ "$(jobs -rp | wc -l)" -ge 3 ]; do wait -n; done
  done
done
wait
missing=0
for r in "$@"; do
  for f in "$out/$r"/*_0.jpg; do
    [ -e "$out/${r}w/$(basename "$f")" ] || { echo "MISSING: ${r}w/$(basename "$f")"; missing=$((missing + 1)); }
  done
done
echo "done, $missing missing"
