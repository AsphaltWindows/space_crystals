#!/usr/bin/env bash
# The M10 walkthrough: the research panels of the Arsenal, the Career Campus and Advanced Mechanics, and the Peacekeeper's
# Raise Shield gated by Shield Training. Its README.md gives each scene's command and what its shots show.
#
#     qa/walkthrough/m10/run.sh [out-dir]       (from the repository's root; out-dir defaults to target/qa-m10)
#     SCENES='arsenal|shield' qa/walkthrough/m10/run.sh      only the scenes whose name matches
#
# Each scene is a QA run (docs/architecture/qa-mode.md > QA mode) with its --commands and --input-script files from this
# directory, written by gen.py, --fast. The PNGs and each scene's log and final state (<scene>.state.json) are written
# to the out-dir; the PNGs are never committed.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-target/qa-m10}"
mkdir -p "$out"
cargo build -p space_crystals
game=target/debug/space_crystals

shots() { # scene, then tick:label pairs
    local scene="$1"
    shift
    for s in "$@"; do printf -- '--screenshot\n%s:%s/%s-%s.png\n' "${s%%:*}" "$out" "$scene" "${s#*:}"; done
}

run() { # scene, the game's flags, then -- and the screenshots
    local scene="$1"
    shift
    if [ -n "${SCENES:-}" ] && ! [[ "$scene" =~ $SCENES ]]; then
        while [ "$1" != "--" ]; do shift; done
        return 0
    fi
    local flags=(--fast)
    while [ "$1" != "--" ]; do flags+=("$1"); shift; done
    shift
    [ -f "$here/$scene.commands.json" ] && flags+=(--commands "$here/$scene.commands.json")
    [ -f "$here/$scene.input.json" ] && flags+=(--input-script "$here/$scene.input.json")
    mapfile -t screenshots < <(shots "$scene" "$@")
    echo "== $scene"
    "$game" "${flags[@]}" "${screenshots[@]}" --dump-state "$out/$scene.state.json" > "$out/$scene.log" 2>&1
}

run arsenal_panel --factions gdo,cults -- 6:01-panel 12:02-cancel
run arsenal_requirements --factions gdo,cults -- 8:01-greyed 12:02-reason
run arsenal_in_progress --factions gdo,cults -- 10:01-queued 40:02-later
run campus_panel --factions gdo,cults -- 6:01-panel
run mechanics_panel --factions gdo,cults -- 6:01-panel 10:02-hovered 14:03-reason
run shield_gated --factions gdo,cults -- 8:01-greyed 12:02-refused
run shield_trained --factions gdo,cults -- 8:01-ready 24:02-raised
echo "the screenshots are in $out"
