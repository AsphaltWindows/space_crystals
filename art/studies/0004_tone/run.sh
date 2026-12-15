#!/usr/bin/env bash
# Study 0004: paint the Raptor B block-out over in three tones (A bright, B darker with caricature, C grounded),
# with two Gemini image models. Usage: run.sh OUT_DIR   (OUT_DIR/inputs/raptor_B_se.png from make_inputs.py)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="$1"
mkdir -p "$out/t1"
for m in gemini-3-pro-image gemini-3.1-flash-image; do
  for t in A B C; do
    cat "$here/prompts/common.txt" "$here/prompts/$t.txt" > "$out/t1/prompt_$t.txt"
    python3 "$here/../../tools/nano_banana.py" gen "$m" "$out/t1/${m}_$t" --prompt-file "$out/t1/prompt_$t.txt" \
      --image "$out/inputs/raptor_B_se.png" --aspect 1:1 --size 1K
  done
done
