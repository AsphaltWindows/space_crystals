# M10 walkthrough: the research panels, the gated shield

Scenes in the form of `qa/walkthrough/m8/`: `<scene>.commands.json` (timed commands, spawns and technologies by debug
command) and `<scene>.input.json` (input steps), both written by `gen.py`. `run.sh [out-dir]` runs them all
(`SCENES=<regex>` for some), `--fast`, screenshots into `target/qa-m10/` (never committed), with each scene's log and
final state (`<scene>.state.json`). Flags: `docs/architecture/qa-mode.md > QA mode`.

From the repository's root, all of them, or one (`<factions>` and `<shots>` from the table):

    SCENES='arsenal|campus|mechanics|shield' qa/walkthrough/m10/run.sh
    target/debug/space_crystals --fast --factions <factions> --commands qa/walkthrough/m10/<scene>.commands.json \
        --input-script qa/walkthrough/m10/<scene>.input.json --screenshot <tick>:target/qa-m10/<scene>-<label>.png

Each building scene spawns its building at tile (14, 6) with a Generator beside it (player 1's Power up) and selects
it with a click; the pointer then moves off the map, or onto a button, whose full name the InfoPanel shows.

| Scene | Factions | Shots (tick:label) | Each shows |
|---|---|---|---|
| `arsenal_panel` | gdo,cults | 6:01-panel 12:02-cancel | an Arsenal selected: Q, W, E (Missile Weapons, Barrel Weapons, Field Armor Level 1), X Cancel Upgrade greyed; then X hovered: "X: Cancel Upgrade" |
| `arsenal_requirements` | gdo,cults | 8:01-greyed 12:02-reason | Missile Weapons Level 1 granted, no Supply Tower: Q (Level 2) greyed, hovered: its name and price; then pressed: "Requires a Supply Tower" |
| `arsenal_in_progress` | gdo,cults | 10:01-queued 40:02-later | Q pressed: Missile Weapons Level 1 researching, Q In progress, the InfoPanel's queue (1 / 5), X Cancel Upgrade ready |
| `campus_panel` | gdo,cults | 6:01-panel | a Career Campus selected: Q Shield Training, W Mechanical Expertise, E Improved Communications, X |
| `mechanics_panel` | gdo,cults | 6:01-panel 10:02-hovered 14:03-reason | Vehicle Plating Level 1 granted, an Advanced Mechanics selected: Q (Vehicle Plating Level 2) greyed, W Reinforced Structures Level 1, X; Q hovered, then pressed: "Requires a Supply Tower" |
| `shield_gated` | gdo,cults | 8:01-greyed 12:02-refused | two Peacekeepers selected in a new game: R (Raise Shield) greyed, hovered: "R: Raise Shield"; then pressed: "Requires Shield Training" |
| `shield_trained` | gdo,cults | 8:01-ready 24:02-raised | the same with Shield Training granted: R ready; pressed: the shields up, the Peacekeeper (Shielded)'s panel, R Lower |
