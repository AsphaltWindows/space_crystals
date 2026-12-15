# M12 to M14 walkthrough: the Syndicate's, the Cults' and the Colonists' research

Scenes in the form of `qa/walkthrough/m11/`: `<scene>.commands.json` (timed commands, spawns and technologies by debug
command) and `<scene>.input.json` (input steps), both written by `gen.py`. `run.sh [out-dir]` runs them all
(`SCENES=<regex>` for some), `--fast`, screenshots into `target/qa-m12/` (never committed), with each scene's log and
final state (`<scene>.state.json`). Flags: `docs/architecture/qa-mode.md > QA mode`. The game binary needs the Bevy
dylib on the loader's path (`LD_LIBRARY_PATH=target/debug:<rustc sysroot>/lib/rustlib/<host>/lib`), as `cargo run` sets
it.

From the repository's root, all of them, or one (`<factions>` and `<shots>` from the table):

    SCENES='syndicate|refract|gunworks|cults|colonists|energy|stasis' qa/walkthrough/m12/run.sh
    target/debug/space_crystals --fast --factions <factions> --commands qa/walkthrough/m12/<scene>.commands.json \
        --input-script qa/walkthrough/m12/<scene>.input.json --screenshot <tick>:target/qa-m12/<scene>-<label>.png

The lab scenes spawn three buildings in a row at tiles (10, 6), (14, 6) and (18, 6) and select each in turn by a click,
the pointer then moved off the map. Each faction's camera starts at a different height (Syndicate and Colonists 512,
Cults 640), and the first spawned object's id differs (25, 30 and 28): see `FIRST_ID` and `CAMERA_Y` in `gen.py`.
A greyed button's reason shows over the map when it is pressed (hovering shows its name and price).

| Scene | Factions | Shots (tick:label) | Each shows |
|---|---|---|---|
| `syndicate_labs` | syndicate,gdo | 5:01-optics 11:02-chemical 17:03-null | an Optics Lab, a Chemical Plant and a Null Chamber selected: each one's research panel |
| `syndicate_labs_late` | syndicate,gdo | 5:01-forge 11:02-orbital 19:03-optics-r | a Forge and an Orbital Command: their panels; an Optics Lab with Laser Weapons Level 1 granted: Q is Level 2, R hovered and pressed: "Requires an Aerospace Assembly" |
| `refract` | syndicate,gdo | 8:01-greyed 16:02-refracting 60:03-after | a Shadebringer and a Phantom, no Refract: D pressed, "Requires Refract"; Refract granted, D on the Shadebringer: it refracts (D on cooldown); later |
| `gunworks_staff` | cults,gdo | 8:01-empty 150:02-three 175:03-two | a Gunworks with Gun Tuning Level 1 queued, no Recruit inside: Staff 0, 0%; three Recruits inside: Staff 3, 15%; one released (A): Staff 2, 21% |
| `cults_labs` | cults,gdo | 5:01-grease 11:02-scrap 17:03-temple | a Grease Pit, a Scrap Hangar and a Temple selected: each one's panel with its Staff line |
| `colonists_labs` | colonists,gdo | 5:01-core 11:02-analyzer 17:03-exophysics | a Fusion Core, a Structural Analyzer and an Exophysics Engine: each one's panel |
| `colonists_labs_late` | colonists,gdo | 5:01-psionic 11:02-spire 17:03-relay | a Psionic Amplifier, a Navigation Spire and a Relay Array: each one's panel |
| `energy_weapons` | colonists,gdo | 7:01-level2 12:02-queued 17:03-level3 | Energy Weapons Level 1 granted, a Fusion Core: W is Level 2, hovered (name, price); queued: Researching; W is Level 3, greyed, pressed: "Requires Energy Weapons Level 2" |
| `stasis_shield` | colonists,gdo | 8:01-greyed 1321:02-targeting 1327:03-shield | a Shield Battery, no Stasis Shield: F pressed, "Requires Stasis Shield"; granted, the Battery's energy up (tick 1320): F pressed, the range circle; a click on a Rifle Legionnaire: the shield on it |
