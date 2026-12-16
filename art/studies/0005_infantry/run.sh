#!/usr/bin/env bash
# Study 0005: paint over the infantry block-outs with the Gemini image models, three requests at a time.
# Usage: [MODELS="..."] [PROMPTS=prompts_r2] [INPUTS=inputs_r2] [REF=image[:image...]] run.sh OUT_DIR ROUND UNIT...
#   e.g. run.sh OUT r1 peacekeeper rocketman militant guard legionnaire
# Prompt = PROMPTS/common.txt + PROMPTS/UNIT.txt, where a height variant UNIT_hNN uses UNIT's prompt;
# input = OUT/INPUTS/UNIT.png, then the REF images (look references, colon-separated) if set; results in
# OUT/ROUND/<model>_<unit>_0.*.
# Outputs that already exist are kept.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
tool="$here/../../tools/nano_banana.py"
models="${MODELS:-gemini-3-pro-image gemini-3.1-flash-image}"
prompts="$here/${PROMPTS:-prompts}"
inputs="${INPUTS:-inputs}"
ref_args=()
if [ -n "${REF:-}" ]; then
  IFS=':' read -ra refs <<< "$REF"
  for r in "${refs[@]}"; do ref_args+=(--image "$r"); done
fi
out="$1"; round="$2"; shift 2
mkdir -p "$out/$round"
for m in $models; do
  for u in "$@"; do
    if ls "$out/$round/${m}_${u}_0."* >/dev/null 2>&1; then continue; fi
    base="$u"
    if [[ "$u" =~ ^(.*)_h[0-9]+$ ]]; then base="${BASH_REMATCH[1]}"; fi
    cat "$prompts/common.txt" "$prompts/$base.txt" > "$out/$round/prompt_$u.txt"
    python3 "$tool" gen "$m" "$out/$round/${m}_$u" --prompt-file "$out/$round/prompt_$u.txt" \
      --image "$out/$inputs/$u.png" "${ref_args[@]}" --aspect 1:1 --size 1K &
    while [ "$(jobs -rp | wc -l)" -ge 3 ]; do wait -n; done
  done
done
wait
n=$(ls "$out/$round"/*_0.* 2>/dev/null | wc -l)
echo "done: $n images in $out/$round"
