# Task MQ7b: M7's playtest guide, `docs/playtest/m7.md`

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. **Your phase is docs**: you change no code. Keep tool output short (head, grep, cut, `-q`). **Budget your context:** read the design's sections and the guide's models, not whole code files; find what you need in code with `grep -n` and read a few lines.

## Your starting point
Your worktree starts at origin/master: M7 is built there but for the Shield Battery, which is being finished beside you (its design and the notes below are enough to write its section).

## What M7 is
M7 is the Colonists' remaining content, with the mechanics it needed and the Prayer-mobile's aimed Suppress:
- **Buildings:** the Heavy Portal (the Bio Portal's upgrade in place), the Star Portal, the Exophysics Engine, the Fusion Core, the Plasma Turret, the Structural Analyzer, the Relay Array.
- **Units:** the Slinger (Missile and Rifle forms, converting), the Skysling, the Lancer, the Observer (detection), the Transporter (Transport), the Talon (a glider), the Demolisher (its held, ramping beam), the Warden (missiles at air, torpedoes at ground), the Shield Battery (Overcharge R, the Regeneration Field D on and off, the Stasis Shield F; W at the Heavy Portal once a Fusion Core and a Structural Analyzer stand; panel Q Move, W Reverse, E Hold Position, S Patrol, X Stop).
- **Mechanics:** stealth and detection, targeted unit casts, Transport, Overcharge, the Regeneration Field, stasis, multiple weapons, damage by distance, the damage ramp, held beams, every caster's cast arc (a caster casts at once only toward what is within its arc and range; else the cast is an order), and the Prayer-mobile's Suppress aimed at a point (F, then a click: the 90° wedge shows while aiming).
- The design's index: `artifacts/designer/design/README.md`; the Colonists' files: `artifacts/designer/design/factions/colonists/` (`units/`, `structures/`, `economy.md`); the mechanics: `artifacts/designer/design/systems/mechanics/`.

## Goal
1. **Write `docs/playtest/m7.md`** in `docs/playtest/m6.md`'s form (read its first 45 lines and two of its sections, e.g. "The Artillery Rig" and "The Laser Battery and its Relay", as your models):
   - **Starting a playtest:** unchanged from M5 (link it, as M6 does); the two generated lists (`controls.md`, `placeholders.md`); what is new for M7 (the chain that reaches each part: the Bio Portal's upgrade to a Heavy Portal, which tech building each unit needs; computer players build no M7 kind).
   - **Not in M7:** what a playtest won't find (find it in the design: what is designed but not built, e.g. the Exophysics Engine's antimatter upgrades; and what isn't designed yet). Check each claim with `grep` in the code before writing it.
   - **A section per building or unit**, in the order a player reaches them, each with **Design** (the design file and section it plays), **How to get it** (what must stand first, which building's which key), **Keys** (from `docs/playtest/controls.md`; the commands that show only some of the time named, with when), **Try** and **Expect** (what the design says should happen, in the player's words: what to do and what to see). Group a building with the units it makes where M6 does.
   - **A section per mechanic** where it shows across units (stasis's rules; detection; the cast arc and the aimed Suppress), each pointing to the units that carry it.
2. **The index:** `docs/playtest/README.md` lists M7 as the current guide, M6 as the previous (as M6's line does now).
3. **Check every key and every "how to get it"** against the code: the panels in `docs/playtest/controls.md`, the recipes and requirements in `crates/sim/src/defs/colonists/` (`grep -n 'requires\|RECIPE' ...`). A claim you can't check: say so in your report, don't guess.

## Checks
- `cargo test -p space_crystals --test game playtest_docs` (the guide's links and names); `cargo test --workspace --test sim_game design_citations` (the guide's design citations, if the test reads `docs/playtest`): run each once, with run_in_background, one at a time.

## Running beside you
- **E11a-2** (the Shield Battery): its def, client kind, panel, a golden, `docs/playtest/controls.md` (regenerated) and the guide's list of planned units. Don't edit `controls.md`; if your Shield Battery section needs its keys, take them from the design (`factions/colonists/units/shield_battery.md`, the placeholder stats' ObjectInterfaceState) and say so in your report: the Director checks them after its merge.

## Commits
- **One commit:** `MQ7b: M7's playtest guide`, amended as you go, its message ending with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code:** change none. A bug or a mismatch between the design and the build that you find goes in your report (with the file and what you saw), not into the guide as fact.
- **The design:** don't restate its numbers as yours: a number in the guide is the design's placeholder, and the placeholders list has them all; prefer "see the placeholders list".
- **The placeholders list** (`docs/playtest/placeholders.md`) and **the controls list** (`controls.md`): don't regenerate or edit them.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 8 lines: the guide's sections; the claims you couldn't check; any mismatch between the design and the build you found (file, what); the checks.
