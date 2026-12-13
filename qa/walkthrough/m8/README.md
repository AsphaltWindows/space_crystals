# M8 walkthrough: the Psion, queued casts, stasis, the Shield Battery, a surfacing transport

Scenes in the form of `qa/walkthrough/m6/`: `<scene>.commands.json` (timed commands, spawns by debug command) and
`<scene>.input.json` (input steps), both written by `gen.py`. `run.sh [out-dir]` runs them all (`SCENES=<regex>` for
some), `--fast`, screenshots into `target/qa-m8/` (never committed), with each scene's log and final state
(`<scene>.state.json`). Flags: `docs/architecture/qa-mode.md > QA mode`.

From the repository's root, one scene (`<factions>` and `<shots>` from the table):

    target/debug/space_crystals --fast --factions <factions> --commands qa/walkthrough/m8/<scene>.commands.json \
        --input-script qa/walkthrough/m8/<scene>.input.json --screenshot <tick>:target/qa-m8/<scene>-<label>.png

| Scene | Factions | Shots (tick:label) | Each shows |
|---|---|---|---|
| `psion_panel` | colonists,gdo | 6:01-panel | the Psion selected, its panel: R Disable, F Phase Anchor, D Preserve |
| `psion_cooldowns` | colonists,gdo | 90:01-cooling | after R on a Raptor, F to a point and D: the three cooling down |
| `psion_disable` | colonists,gdo | 12:01-tether 40:02-later | the tether to the Disabled enemy Raptor and its disabled ring |
| `psion_anchor` | colonists,gdo | 12:01-flight | the anchor in flight, F showing Phase Shift |
| `psion_shift` | colonists,gdo | 80:01-shifted | F pressed again: the Psion where the anchor was |
| `psion_preserve` | colonists,gdo | 16:01-stasis 24:02-stop 34:03-move | the stasis shell, one "Cannot act in stasis" for the two Moves refused in it; then X (Stop) pressed in it, and Q (Move) with a ground click: each "Cannot act in stasis", the panel's orders greyed |
| `psion_queue` | colonists,gdo | 16:01-queue | a Move, Shift+F with a click and Shift+D: the queue's marks, Shift held through the shot |
| `queued_preserve_cooling` | colonists,gdo | 100:01-cooling 120:02-after | Shift+D while Preserve cools down, at its turn "Preserve is cooling down" |
| `shield_battery` | colonists,gdo | 6:01-panel | the Shield Battery selected: its ring, R Overcharge, F Stasis Shield, D empty |
| `prayer_mobile_queue` | cults,gdo | 14:01-queue | a Move, Shift+R (Inspire: no mark) and Shift+F with a click (Suppress: its mark), Shift held through the shot |
| `surfacing_seen` | syndicate,gdo, `--player 2` | 3:01-burrowed 20:02-surfacing 35:03-later 60:04-up | the enemy's view of a burrowed Transport surfacing: its burrowed outline, then the bar, then up |
