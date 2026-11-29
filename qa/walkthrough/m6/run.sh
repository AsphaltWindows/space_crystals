#!/usr/bin/env bash
# The M6 walkthrough (slice MQb1: the GDO's scenes; MQb2 adds the Syndicate's and the Cults'). It covers the slices
# GR (Radar Station, Scan, Defense System, Missile Turret), GD (Drone Operator), GF/GA (Factory, Raptor, Twister, mines,
# Artillery Rig), GP (Prospector, Outpost), GB (Field Engineer, Bunker, First Aid Tent), GH (Airfield, Hornet),
# GL (Propulsion Labs, Dragonfly) and GS (Supply Tower, Supply Chopper) of `artifacts/director/m6-plan.md > #### MQ: M6's QA`.
#
#     qa/walkthrough/m6/run.sh [out-dir]       (from the repository's root; out-dir defaults to target/walkthrough-m6)
#
# Each scene is a QA run (docs/architecture/qa-mode.md > QA mode) with its --commands and --input-script files from this
# directory, written by gen_gdo.py (its header gives the screen mapping), --fast, player 1's view, GDO against GDO. Look
# at every PNG it writes; the comment of each says what it must show.
#
# g1_radar (--unexplored):  01-panel the Radar Station selected, Q Scan; 02-scan the 6 GU circle revealing the enemy
#   Peacekeeper in the fog; 03-fog the circle gone after its duration, the fog delay's remembered tiles
# g2_defense:  01-panel the Defense System building a Missile Turret (Place, Cancel); 02-fire the turrets shooting the
#   Peacekeepers; 03-killed
# g3_drone:    01-panel Launch Drone on the Drone Operator's panel; 02-flying the Operator Drone out; 03-attack
# g4_factory:  01-twister the Twister's panel (Buy Mine, Lay Mine); 02-mine the mine laid; 03-blast the Peacekeeper on it;
#   04-factory the Factory's panel with the Raptor and Twister queued; 05-out the units out of the Factory
# g5_rig:      01-panel the Rig's panel (Deploy); 02-deployed the Rig deployed (Undeploy, Attack Ground); 03-shell
# g6_outpost:  01-panel the Prospector's Deploy into Outpost; 02-outpost the Outpost deployed; 03-build-area the build
#   area round the Outpost shown while a building is placed
# g7_engineer: 01-menu W Construct (Bunker, First Aid Tent); 02-ghost a Bunker on the cursor; 03-site the site selected
#   with its X; 04-inside four Peacekeepers firing from the Bunker; 05-eject the Bunker selected before A (4 inside); 06-ejected A Eject All: the four coming out
# g8_tent:     01-hurt both Peacekeepers wounded; 02-healed the one inside the radius healed, the one outside not
# g9_airfield: 01-landing Hornets landing; 02-landed; 03-rearmed
# g10_dragonfly: 01-panel the Airfield's W Train Dragonfly; 02-out the Dragonfly
# g11_supply:  01-tower the Supply Tower's panel; 02-chopper the Chopper attached; 03-run the supply run; 04-transport
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-target/walkthrough-m6}"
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
    local flags=(--fast)
    while [ "$1" != "--" ]; do flags+=("$1"); shift; done
    shift
    [ -f "$here/$scene.commands.json" ] && flags+=(--commands "$here/$scene.commands.json")
    [ -f "$here/$scene.input.json" ] && flags+=(--input-script "$here/$scene.input.json")
    mapfile -t screenshots < <(shots "$scene" "$@")
    echo "== $scene"
    "$game" "${flags[@]}" "${screenshots[@]}" > "$out/$scene.log" 2>&1
}

run g1_radar --factions gdo,gdo --unexplored -- 4:01-panel 40:02-scan 400:03-fog
run g2_defense --factions gdo,gdo -- 6:01-panel 95:02-fire 150:03-killed
run g3_drone --factions gdo,gdo -- 6:01-panel 60:02-flying 160:03-attack
run g4_factory --factions gdo,gdo -- 4:01-twister 90:02-mine 112:03-blast 160:04-factory 700:05-out
run g5_rig --factions gdo,gdo -- 6:01-panel 120:02-deployed 170:03-shell
run g6_outpost --factions gdo,gdo -- 5:01-panel 280:02-outpost 1504:03-build-area 1510:04-ghost
run g7_engineer --factions gdo,gdo -- 6:01-menu 11:02-ghost 125:03-site 205:04-inside 220:05-eject 232:06-ejected
run g8_tent --factions gdo,gdo -- 72:01-hurt 600:02-healed
run g9_airfield --factions gdo,gdo -- 40:01-landing 200:02-landed 500:03-rearmed
run g10_dragonfly --factions gdo,gdo -- 6:01-panel 1100:02-out
run g11_supply --factions gdo,gdo -- 5:01-tower 400:02-chopper 700:03-run 900:04-transport
echo "the screenshots are in $out"
