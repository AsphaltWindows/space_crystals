#!/usr/bin/env bash
# Study 0005: edit a picked painting with Nano Banana Pro (the faithful editor), one variant per prompt.
# Usage: [MODEL=id] [REF=image[:image...]] run_edits.sh OUT_DIR ROUND INPUT PROMPT_DIR PREFIX VARIANT...
#   e.g. run_edits.sh OUT r4 OUT/r2/gemini-3.1-flash-image_peacekeeper_0.jpg prompts_r4 gun 1 2 3
# Prompt = PROMPT_DIR/PREFIX_common.txt + PROMPT_DIR/PREFIX_VARIANT.txt; results in OUT/ROUND/PREFIX_VARIANT_0.*.
# REF images (colon-separated) follow the painting as extra --image inputs. Outputs that already exist are kept.
# MODEL picks the editor (default gemini-3-pro-image; gemini-3.1-flash-image when Pro's daily quota is spent;
# gpt-image-2.6-sunburst or -flare: OpenAI's, by art/tools/openai_image.py).
# Three requests at a time.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
tool="$here/../../tools/nano_banana.py"
case "${MODEL:-}" in gpt-image-*) tool="$here/../../tools/openai_image.py" ;; esac  # OpenAI's GPT Image models
out="$1"; round="$2"; input="$3"; pdir="$here/$4"; prefix="$5"; shift 5
mkdir -p "$out/$round"
ref_args=()
if [ -n "${REF:-}" ]; then
  IFS=':' read -ra refs <<< "$REF"
  for r in "${refs[@]}"; do ref_args+=(--image "$r"); done
fi
for v in "$@"; do
  if ls "$out/$round/${prefix}_${v}_0."* >/dev/null 2>&1; then continue; fi
  cat "$pdir/${prefix}_common.txt" "$pdir/${prefix}_$v.txt" > "$out/$round/prompt_${prefix}_$v.txt"
  python3 "$tool" gen "${MODEL:-gemini-3-pro-image}" "$out/$round/${prefix}_$v" --prompt-file "$out/$round/prompt_${prefix}_$v.txt" \
    --image "$input" "${ref_args[@]}" --aspect 1:1 --size 1K &
  while [ "$(jobs -rp | wc -l)" -ge 3 ]; do wait -n; done
done
wait
echo "done: $(ls "$out/$round/${prefix}"_*_0.* 2>/dev/null | wc -l) images in $out/$round"
