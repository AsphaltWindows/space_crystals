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
# g4_factory:  01-twister the Twister's panel (R Lay Mine; F Buy Mine greyed, its 3 mines carried; no V, nothing bought);
#   01b-queued a Shift-queued Lay Mine's point in green beside the first's; 02-mine the mine laid; 02b-buy F Buy Mine
#   pressed: its progress on F, V Cancel Purchase shown; 02c-fuse the Peacekeeper on the mine, the fuse bar on the mine
#   (to its owner); 02d-fuse the bar burning down; 03-blast the blast on the Peacekeeper;
#   04-factory the Factory's panel with the Raptor and Twister queued; 05-out the units out of the Factory
# g5_rig:      01-panel the Rig's panel (Deploy); 02-deployed the Rig deployed (Undeploy, Attack Ground); 03-shell
# g6_outpost:  01-panel the Prospector's Deploy into Outpost; 01b-site the Deploy under way: the Outpost's ghost at its
#   site, no point marker; 02-outpost the Outpost deployed; 03-build-area the build
#   area round the Outpost shown while a building is placed
# g7_engineer: 01-menu W Construct (Bunker, First Aid Tent); 02-ghost a Bunker on the cursor; 03-site the site selected
#   with its X; 04-inside four Peacekeepers firing from the Bunker; 05-eject the Bunker selected before A (4 inside); 06-ejected A Eject All: the four coming out
# g8_tent:     01-hurt both Peacekeepers wounded; 02-healed the one inside the radius healed, the one outside not
# g9_airfield: 01-landing Hornets landing, both selected: the ammo pips under their squares; 02-landed; 03-rearmed
# g10_dragonfly: 01-panel the Airfield's W Train Dragonfly; 02-out the Dragonfly, its ammo pip (one missile) on it, to its owner
# g11_supply:  01-tower the Supply Tower's panel, two Choppers queued; 02-rally the first Chopper down on the Tower (attached),
#   the second hovering at the Tower's rally point; 03-boarding the three Peacekeepers walking into it, landed; 04-carried
#   it flying west with them aboard (the Unload All); 05-out the three out round it; 06-run the attached Chopper over the
#   station on its Schedule; 07-home it back down on the Tower, Supplies +4 in the top bar
# g12_raptor:  the Raptor (selected) chasing the running Peacekeeper, its turret on it while the hull drives, a homing
#   missile fired from Range 6 every 32 frames; 01-first the first missile in flight; 02-second the second, the hull
#   driving after the Peacekeeper; 03-third the third, the Peacekeeper's health bar down by two hits; 04-killed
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
    # SCENES=<regex> runs only the scenes whose name matches (for a part of the walkthrough)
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
    "$game" "${flags[@]}" "${screenshots[@]}" > "$out/$scene.log" 2>&1
}

run g1_radar --factions gdo,gdo --unexplored -- 4:01-panel 40:02-scan 400:03-fog
run g2_defense --factions gdo,gdo -- 6:01-panel 95:02-fire 150:03-killed
run g3_drone --factions gdo,gdo -- 6:01-panel 60:02-flying 160:03-attack
run g4_factory --factions gdo,gdo -- 4:01-twister 16:01b-queued 90:02-mine 96:02b-buy 110:02c-fuse 114:02d-fuse 118:03-blast 160:04-factory 700:05-out
run g5_rig --factions gdo,gdo -- 6:01-panel 120:02-deployed 170:03-shell
run g6_outpost --factions gdo,gdo -- 5:01-panel 30:01b-site 280:02-outpost 1504:03-build-area 1510:04-ghost
run g7_engineer --factions gdo,gdo -- 6:01-menu 11:02-ghost 125:03-site 205:04-inside 220:05-eject 232:06-ejected
run g8_tent --factions gdo,gdo -- 72:01-hurt 600:02-healed
run g9_airfield --factions gdo,gdo -- 40:01-landing 200:02-landed 500:03-rearmed
run g10_dragonfly --factions gdo,gdo -- 6:01-panel 1100:02-out
run g11_supply --factions gdo,gdo -- 5:01-tower 470:02-rally 555:03-boarding 740:04-carried 860:05-out 960:06-run 1150:07-home
run g12_raptor --factions gdo,gdo -- 30:01-first 65:02-second 100:03-third 165:04-killed

# ---- MQb2: the Syndicate (player 1 Syndicate against GDO), written by gen_syndicate.py ----
# s1_vehicle:    01-panel the Vehicle Assembly's panel, W/E/R greyed with their requirements; 02-bike Q queued; 03-out an Assault Bike out
# s2_laser:      01-panel the mobile Laser Battery's panel (R Deploy); 02-deployed the deployed battery (R Undeploy); 03-fire its beam on the Peacekeeper
# s3_shade:      01-panel the Shadebringer's panel, Sludge on; 02-sludge the sludge trail behind it; 03-cover Sludge off, Cover on: the pale haze, a Guard in it shown
# s4_null_vault: 01-panel the Vehicle Assembly's W Train Shadebringer; 02-vault the Vault selected; 03-null the Null Chamber selected; 04-out the Shadebringer out
# s5_aero:       01-forge the Forge selected; 02-panel the Aerospace Assembly's panel; 03-doors the air doors opening; 04-phantom the Phantom out
# s6_transport:  01-loaded the Transport with three Guards inside; 01b-burrowing the bar on it; 02-burrowed drawn as an
#                outline to its owner; 03-surfacing the bar, its reserved spot outlined; 04-unloaded
# s7_orbital:    01-panel the Aerospace Assembly's E Train Prism; 02-prism the Prism launched; s7b_prism: 01-panel Thrust; 02-thrust the Prism thrusting
# s8_relay:      01-locked the Batteries' Relay lines to the Prism; 02-fire the Relayed beams on the Peacekeepers; 03-pointer
#                a Battery's C Relay aimed by hand: the pale yellow pointer with two linked rings over the Prism
# s9_specter:    01-panel the Specter's panel, "Bomb: 1/1" in the InfoPanel, its D on the line; 02-run its bomb falling
#                on the line, the Specter past it, "Unarmed"; 02b-marker the bomb's landing ring closing in, with a cross (to its
#                owner); 03-blast the bomb's blast at 1100; 04-after the three Peacekeepers it hit with their health down;
#                05-noammo its A on a Peacekeeper taken, then dropped: "Out of ammo"; 06-circling it circles (no Tier 3 Tunnel)
run s1_vehicle --factions syndicate,gdo -- 6:01-panel 10:02-bike 420:03-out
run s2_laser --factions syndicate,gdo -- 6:01-panel 130:02-deployed 400:03-fire
run s3_shade --factions syndicate,gdo -- 8:01-panel 60:02-sludge 250:03-cover
run s4_null_vault --factions syndicate,gdo -- 10:01-panel 35:02-vault 55:03-null 480:04-out
run s5_aero --factions syndicate,gdo -- 8:01-forge 30:02-panel 408:03-doors 500:04-phantom
run s6_transport --factions syndicate,gdo -- 180:01-loaded 225:01b-burrowing 260:02-burrowed 345:03-surfacing 450:04-unloaded
run s7_orbital --factions syndicate,gdo -- 10:01-panel 600:02-prism
run s7b_prism --factions syndicate,gdo -- 8:01-panel 140:02-thrust
run s8_relay --factions syndicate,gdo -- 30:01-locked 330:02-fire 346:03-pointer
run s9_specter --factions syndicate,gdo -- 10:01-panel 54:02-run 60:02b-marker 66:03-blast 200:04-after 216:05-noammo 300:06-circling

# ---- MQb2: the Cults (player 1 Cults against GDO) ----
# c1_bastion_req:   01-greyed the Chop Shop's Plain menu, R Build Bastion greyed "Requires a Machine Shop"
# c1b_bastion_built: 01-menu R enabled beside a Machine Shop; 02-queued the Bastion queued
# c2_bastion_ride:  01-selected the Bastion with its riders; 02-fire the riders firing while it moves; 03-eject F Eject All, the riders out
# c2b_bastion_dies: 01-attack the Rocketmen on it; 02-out its riders alive where it stood
# c3_pilgrim:       01-panel the Airstrip's Plain menu with W Build Pilgrim; 02-pilgrim the Pilgrim queued; 03-loaded; 04-drop the paradrop
# c4_disciple:      01-shroud R Shroud, the cloud and its soft edge; 02-mirage F Mirage, the Disciple's four illusions
# c5_prayer:        01-panel the Prayer-mobile's panel; 02-inspire R Inspire on the Militants
run c1_bastion_req --factions cults,gdo -- 125:01-greyed
run c1b_bastion_built --factions cults,gdo -- 125:01-menu 130:02-queued
run c2_bastion_ride --factions cults,gdo -- 110:01-selected 244:02-fire 310:03-eject
run c2b_bastion_dies --factions cults,gdo -- 140:01-attack 500:02-out
run c3_pilgrim --factions cults,gdo -- 125:01-panel 130:02-pilgrim 300:03-loaded 420:04-drop
run c4_disciple --factions cults,gdo -- 10:01-shroud 200:02-mirage
run c5_prayer --factions cults,gdo -- 8:01-panel 830:02-inspire
echo "the screenshots are in $out"
