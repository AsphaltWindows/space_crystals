# M11 walkthrough: the Propulsion Labs, Advanced Mechanics' one-offs, the chopper's eight pips, the Sonic Grenade

Scenes in the form of `qa/walkthrough/m10/`: `<scene>.commands.json` (timed commands, spawns and technologies by debug
command) and `<scene>.input.json` (input steps), both written by `gen.py`. `run.sh [out-dir]` runs them all
(`SCENES=<regex>` for some), `--fast`, screenshots into `target/qa-m11/` (never committed), with each scene's log and
final state (`<scene>.state.json`). Flags: `docs/architecture/qa-mode.md > QA mode`.

From the repository's root, all of them, or one (`<factions>` and `<shots>` from the table):

    SCENES='labs|mechanics|chopper|grenade' qa/walkthrough/m11/run.sh
    target/debug/space_crystals --fast --factions <factions> --commands qa/walkthrough/m11/<scene>.commands.json \
        --input-script qa/walkthrough/m11/<scene>.input.json --screenshot <tick>:target/qa-m11/<scene>-<label>.png

Each building scene spawns its building at tile (14, 6) with two Generators beside it (player 1's Power up) and selects
it with a click; the pointer then moves off the map, or onto a button, whose full name the InfoPanel shows. The grenade
scenes put two Grenadiers 200 su west of four enemy Peacekeepers round a Raptor, all inside the grenade's circle, and
select the Grenadiers with a box.

| Scene | Factions | Shots (tick:label) | Each shows |
|---|---|---|---|
| `labs_panel` | gdo,cults | 6:01-panel 10:02-hovered 14:03-cancel | a Propulsion Labs selected: Q Reinforced Airframes Level 1, W Automated Rearming, E Expanded Cargo Bay, X Cancel Upgrade greyed; Q hovered: its name and price; then X hovered: "X: Cancel Upgrade" |
| `labs_requirements` | gdo,cults | 8:01-greyed 12:02-reason | Reinforced Airframes Level 1 granted, no Supply Tower: Q (Level 2) greyed, hovered: its name and price; then pressed: "Requires a Supply Tower" |
| `mechanics_one_offs` | gdo,cults | 6:01-panel 10:02-hovered 16:03-queued | an Advanced Mechanics selected: E Reinforced Barrels and R Advanced Minelaying beside Q and W; E hovered: its name and price; then pressed: E In progress, the InfoPanel's queue (1 / 5), X Cancel Upgrade ready |
| `chopper_eight` | gdo,cults | 30:01-boarding 64:02-eight | Expanded Cargo Bay granted, a Supply Chopper selected while eight Peacekeepers enter it: 6 of 8 pips, two still walking; then all aboard: 8 of 8 |
| `grenade_throw` | syndicate,gdo | 8:01-targeting 24:02-flight 34:03-landing 38:04-burst 60:05-slowed | R pressed: R lit, the grenade's circle under the pointer over the clump; clicked: both grenades in flight, then landing; after the burst (tick 37) the four Peacekeepers slowed, the Raptor not (in the state dump: the client draws no burst and no slow mark) |
| `grenade_empty` | syndicate,gdo | 44:01-greyed 50:02-refused | after the throw: R greyed, hovered: "R: Sonic Grenade"; then pressed: "No sonic grenade" |
| `grenade_queued` | syndicate,gdo | 12:01-queued 60:02-thrown 90:03-after | a Move, then Shift+R and a click on the clump: Shift held, the queue's marks (the Move's, then the throw's on the clump); the Grenadiers walk back into range and throw; after it, R greyed |
