#!/usr/bin/env bash
# The M12 to M14 walkthrough: the Syndicate's, the Cults' and the Colonists' research buildings, the Refract and Stasis
# Shield tech gates and a Cults lab's staff. Its README.md gives each scene's command and what its shots show.
#
#     qa/walkthrough/m12/run.sh [out-dir]       (from the repository's root; out-dir defaults to target/qa-m12)
#     SCENES='syndicate|refract' qa/walkthrough/m12/run.sh      only the scenes whose name matches
#
# Each scene is a QA run (docs/architecture/qa-mode.md > QA mode) with its --commands and --input-script files from this
# directory, written by gen.py, --fast. The PNGs and each scene's log and final state (<scene>.state.json) are written
# to the out-dir; the PNGs are never committed.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-target/qa-m12}"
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

run syndicate_labs --factions syndicate,gdo -- 5:01-optics 11:02-chemical 17:03-null
run syndicate_labs_late --factions syndicate,gdo -- 5:01-forge 11:02-orbital 19:03-optics-r
run refract --factions syndicate,gdo -- 8:01-greyed 16:02-refracting 60:03-after
run gunworks_staff --factions cults,gdo -- 8:01-empty 150:02-three 175:03-two
run cults_labs --factions cults,gdo -- 5:01-grease 11:02-scrap 17:03-temple
run colonists_labs --factions colonists,gdo -- 5:01-core 11:02-analyzer 17:03-exophysics
run colonists_labs_late --factions colonists,gdo -- 5:01-psionic 11:02-spire 17:03-relay
run energy_weapons --factions colonists,gdo -- 7:01-level2 12:02-queued 17:03-level3
run stasis_shield --factions colonists,gdo -- 8:01-greyed 1321:02-targeting 1327:03-shield
echo "the screenshots are in $out"
