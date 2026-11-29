#!/usr/bin/env bash
# Usage: build_perf_lto.sh <sha>... : builds the sim's perf test binary at each sha with one codegen unit and fat LTO,
# in the cl-integration worktree (detached), and copies it to target/perf/<sha>-lto in the main checkout.
set -e
M=/home/iv/dev/space_crystals
WT=$M/.claude/worktrees/cl-integration
for sha in "$@"; do
  git -C "$WT" checkout -q --detach "$sha"
  CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 CARGO_PROFILE_RELEASE_LTO=fat \
    cargo test --manifest-path "$WT/Cargo.toml" -p sc_sim --release --test perf --no-run > "$WT/../perf_lto_$sha.log" 2>&1 \
    || { echo "build of $sha failed"; tail -5 "$WT/../perf_lto_$sha.log"; exit 1; }
  bin=$(grep -oE 'Executable tests/perf.rs \([^)]+\)' "$WT/../perf_lto_$sha.log" | tail -1 | sed -E 's/.*\((.*)\)/\1/')
  case $bin in /*) ;; *) bin=$PWD/$bin ;; esac
  cp "$bin" "$M/target/perf/$sha-lto"
  echo "built $sha-lto: $(stat -c %s "$M/target/perf/$sha-lto") bytes"
done
