#!/usr/bin/env bash
# The M11 walkthrough: the Propulsion Labs' panel, Advanced Mechanics' one-offs, the Supply Chopper's eight pips and the
# Grenadier's Sonic Grenade. Its README.md gives each scene's command and what its shots show.
#
#     qa/walkthrough/m11/run.sh [out-dir]       (from the repository's root; out-dir defaults to target/qa-m11)
#     SCENES='labs|grenade' qa/walkthrough/m11/run.sh      only the scenes whose name matches
#
# Each scene is a QA run (docs/architecture/qa-mode.md > QA mode) with its --commands and --input-script files from this
# directory, written by gen.py, --fast. The PNGs and each scene's log and final state (<scene>.state.json) are written
# to the out-dir; the PNGs are never committed.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-target/qa-m11}"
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

run labs_panel --factions gdo,cults -- 6:01-panel 10:02-hovered 14:03-cancel
run labs_requirements --factions gdo,cults -- 8:01-greyed 12:02-reason
run mechanics_one_offs --factions gdo,cults -- 6:01-panel 10:02-hovered 16:03-queued
run chopper_eight --factions gdo,cults -- 30:01-boarding 64:02-eight
run grenade_throw --factions syndicate,gdo -- 8:01-targeting 24:02-flight 34:03-landing 38:04-burst 60:05-slowed
run grenade_empty --factions syndicate,gdo -- 44:01-greyed 50:02-refused
run grenade_queued --factions syndicate,gdo -- 12:01-queued 60:02-thrown 90:03-after
echo "the screenshots are in $out"
