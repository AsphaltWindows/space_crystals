#!/usr/bin/env bash
# Study 0005: paint over the infantry block-outs with both Gemini image models, three requests at a time.
# Usage: run.sh OUT_DIR ROUND UNIT...    e.g. run.sh OUT r1 peacekeeper rocketman militant guard legionnaire
# Prompt = prompts/common.txt + prompts/UNIT.txt; input = OUT/inputs/UNIT.png; results in OUT/ROUND/<model>_<unit>_0.*
# Outputs that already exist are kept.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
tool="$here/../../tools/nano_banana.py"
out="$1"; round="$2"; shift 2
mkdir -p "$out/$round"
for m in gemini-3-pro-image gemini-3.1-flash-image; do
  for u in "$@"; do
    if ls "$out/$round/${m}_${u}_0."* >/dev/null 2>&1; then continue; fi
    cat "$here/prompts/common.txt" "$here/prompts/$u.txt" > "$out/$round/prompt_$u.txt"
    python3 "$tool" gen "$m" "$out/$round/${m}_$u" --prompt-file "$out/$round/prompt_$u.txt" \
      --image "$out/inputs/$u.png" --aspect 1:1 --size 1K &
    while [ "$(jobs -rp | wc -l)" -ge 3 ]; do wait -n; done
  done
done
wait
n=$(ls "$out/$round"/*_0.* 2>/dev/null | wc -l)
echo "done: $n images in $out/$round"
