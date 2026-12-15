#!/usr/bin/env bash
# Study 0004: one round of paint-overs with both Gemini image models.
# Usage: run_round.sh OUT_DIR ROUND INPUT PREFIX VARIANT...
#   e.g. run_round.sh OUT t3 raptor_B_se.png mil 1 2 3
#   prompt = prompts/PREFIX_common.txt + prompts/PREFIX_VARIANT.txt; input = OUT/inputs/INPUT; results in OUT/ROUND/
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="$1"; round="$2"; input="$3"; prefix="$4"; shift 4
mkdir -p "$out/$round"
for m in gemini-3-pro-image gemini-3.1-flash-image; do
  for v in "$@"; do
    cat "$here/prompts/${prefix}_common.txt" "$here/prompts/${prefix}_$v.txt" > "$out/$round/prompt_$v.txt"
    python3 "$here/../../tools/nano_banana.py" gen "$m" "$out/$round/${m}_$v" --prompt-file "$out/$round/prompt_$v.txt" \
      --image "$out/inputs/$input" --aspect 1:1 --size 1K
  done
done
