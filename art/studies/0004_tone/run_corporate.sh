#!/usr/bin/env bash
# Study 0004, round 2: the corporate white Raptor (GDO A) painted over in three corporate treatments
# (1 clean, 2 in the field, 3 dark), with two Gemini image models. Usage: run_corporate.sh OUT_DIR
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="$1"
mkdir -p "$out/t2"
for m in gemini-3-pro-image gemini-3.1-flash-image; do
  for t in 1 2 3; do
    cat "$here/prompts/corp_common.txt" "$here/prompts/corp_$t.txt" > "$out/t2/prompt_$t.txt"
    python3 "$here/../../tools/nano_banana.py" gen "$m" "$out/t2/${m}_$t" --prompt-file "$out/t2/prompt_$t.txt" \
      --image "$out/inputs/raptor_A_se.png" --aspect 1:1 --size 1K
  done
done
