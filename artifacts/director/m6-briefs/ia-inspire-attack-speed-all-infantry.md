# Task IA: Inspire's attack speed for every own infantry unit, borrowed attacks too (design change 0515)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 35 tool calls, a hard limit.**

Design change 0515 (`artifacts/designer/changes/0515-inspire-attack-speed-all-infantry.md`, answering Q0221) widens the Prayer-mobile's Inspire. Its ×1.25 attack speed went to Recruits only; now it goes to every own infantry unit, and to the attack a Recruit borrows inside a building.

## Why
- **The design:**
  - `factions/cults/units/prayer_mobile.md > Energy` (Inspire: who it reaches) and `> Placeholder stats`;
  - `systems/combat.md > AttackSpeed`: Augmentations add, Inspire multiplies, and the result is rounded to frames once.
- **As built** (`crates/sim/src/buffs.rs`, `attack_speed`):
  - the factor applies only to a unit of a type in the Inspire's `faster_attacks`, which is the Recruit (the Prayer-mobile's def);
  - only to its own kind's attack: a weapon borrowed inside a building fires as its lender's (`combat::occupants`). That exclusion is marked "Placeholder (not in the design)".
  - The cast itself is in `crates/sim/src/sim/casts.rs`; the tests are in the Inspire's and the buffs' test modules (`grep -rln -i inspire crates/sim/src crates/sim/tests | head`).

## Goal
1. **Who:** every own infantry unit the cast reaches, of any infantry type: Recruits, Militants, Gunners and Disciples, and Illusions as copies of Disciples.
   - Read the type from its def (its infantry base, say), not from a list of kinds that must grow with each new one, if the defs allow it.
   - The movement speed is unchanged: every infantry unit already got it.
2. **The borrowed attack:** while the buff lasts, a unit's attack speed factor applies to whatever attack it fires, the Militant's attack a Recruit borrows inside a Garrison or a Bastion included. Remove the placeholder.
   - **Unchanged:** a Recruit's Augmentations still don't change its borrowed attack (`systems/combat.md`, or the Recruit's doc, as built).
   - **Unchanged:** a unit already inside a building isn't reached by a cast: it isn't in the cast's area.
3. **The combat math:** each attack's cycle is its base, with Augmentations added, multiplied by Inspire, and rounded to frames once (`systems/combat.md > AttackSpeed`). Check that the borrowed attack takes the same path.
4. **Tests,** by 0515's Verification:
   - a group of inspired Militants: their attack cycle drops from base to base ÷ 1.25;
   - an inspired Recruit entering a Garrison fires the Militant's attack ×1.25 faster until the buff ends, then at its base rate;
   - a Recruit's Augmentations still leave its borrowed attack unchanged (pin it if no test does).
- **The hash:** a buff is state already, so likely nothing new. If you add state, take the next tag above the highest in its namespace (`artifacts/director/hash-tags.md`, the rule since 2026-11-29), and name it in your report.

## Checks
- `cargo test -p sc_sim --lib`;
- the test programs with the Cults' tests (`grep -lE 'cults|inspire|garrison|bastion' crates/sim/tests/sim_*.rs`), and `cargo test -p sc_sim --test sim_game`;
- `cargo test --workspace --test sim_golden`: a golden with Inspire may move. Re-bless only those the change explains, and say why each moved;
- `cargo test -p sc_ai`: if a row moves, say which and why;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `IA: Inspire's attack speed for every own infantry unit (0515)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **GO**, a glider's steering toward its target (the aircraft's code). Keep out of it.

## Don't
- **As built:** Inspire's movement speed, its energy cost, its area and its length.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going when you report.

## Report
At most 5 lines:
- who the factor reaches now, and how the type is read;
- the borrowed attack, and the combat math;
- the tests;
- the goldens and `sc_ai` rows that moved, and why;
- anything left.
