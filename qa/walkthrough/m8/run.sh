#!/usr/bin/env bash
# The M8 walkthrough: the Carrier, the Psion, queued casts, stasis, the Shield Battery and a surfacing transport. Its README.md gives
# each scene's command and what its shots show.
#
#     qa/walkthrough/m8/run.sh [out-dir]       (from the repository's root; out-dir defaults to target/qa-m8)
#     SCENES='psion_(panel|queue)' qa/walkthrough/m8/run.sh      only the scenes whose name matches
#
# Each scene is a QA run (docs/architecture/qa-mode.md > QA mode) with its --commands and --input-script files from this
# directory, written by gen.py, --fast. The PNGs and each scene's log and final state (<scene>.state.json) are written
# to the out-dir; the PNGs are never committed.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-target/qa-m8}"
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

run psion_panel --factions colonists,gdo -- 6:01-panel
run psion_cooldowns --factions colonists,gdo -- 90:01-cooling
run psion_disable --factions colonists,gdo -- 12:01-tether 40:02-later
run psion_anchor --factions colonists,gdo -- 12:01-flight
run psion_shift --factions colonists,gdo -- 80:01-shifted
run psion_preserve --factions colonists,gdo -- 16:01-stasis 24:02-stop 34:03-move
run psion_queue --factions colonists,gdo -- 16:01-queue
run queued_preserve_cooling --factions colonists,gdo -- 100:01-cooling 120:02-after
run shield_battery --factions colonists,gdo -- 6:01-panel
run prayer_mobile_queue --factions cults,gdo -- 14:01-queue
run surfacing_seen --factions syndicate,gdo --player 2 -- 3:01-burrowed 20:02-surfacing 35:03-later 60:04-up
run carrier_panel --factions colonists,gdo -- 40:01-panel
run carrier_pips --factions colonists,gdo -- 364:01-pips
run carrier_target --factions colonists,gdo -- 40:01-target
run carrier_launch --factions colonists,gdo -- 66:01-first 74:02-second 86:03-attacking
run carrier_empty --factions colonists,gdo -- 14:01-refused
run star_portal_w --factions colonists,gdo -- 10:01-greyed 24:02-ready
run carrier_rally --factions colonists,gdo -- 8:01-rally 440:02-delivered
run carrier_destroyed --factions colonists,gdo -- 33:01-before 40:02-thrown
echo "the screenshots are in $out"
