# Task GO: a glider whose target lies inside its turning circle loops round to it

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

M6's walkthrough found a game bug: a Specter whose target lies inside its turning circle at full speed orbits it and never drops its bomb. Its failing test is in `crates/sim/tests/air_doors/specter.rs`, marked ignored: `a_target_inside_its_turning_circle_is_bombed`. A Guard stands 230 su from the Specter, well off its heading. With the placeholder stats, the turning circle at full speed is 11² / 0.5 = 242 su in radius.

## Why
- **The design:**
  - `systems/units.md > GliderMovement`: a glider must keep moving; given orders, it accelerates to max speed; its turn radius is v² / a.
  - `factions/syndicate/units/specter.md > Attack` and its placeholder stats: the bomb's range and aim.
  - **The rule, the Director's:** the design doesn't say how a glider lines up on a target inside its turning circle. It keeps its max speed and loops round: it flies on until the target lies outside its turning circle, then turns in. This is predictable rather than optimal (`systems/controls/behaviors.md`, its core principle).
- **As built:**
  - find the glider's steering toward a target or a point (`grep -rln -i glider crates/sim/src | head`);
  - R6's glider approach to an air door lines up on a point, and may already solve a like geometry.

## Goal
1. **The fix:** a glider whose target lies inside its turning circle flies on at max speed until the target lies outside it, then turns in, and so reaches it.
   - **Every glider** whose attack needs it to fly over or face its target takes this rule. One with a turret that aims while it circles needs nothing.
   - **The Move:** check that a glider ordered to a point inside its turning circle gets there, as the Move's rule says it arrives. If it orbits too, fix it by the same rule; if not, say so.
   - **Cheap:** a check per tick per glider of the target's place against its turning circle (two circle centres) is fine.
2. **Tests:**
   - un-ignore `a_target_inside_its_turning_circle_is_bombed`. Its doc comment says the Specter turns "tighter at a lower speed if it must": correct it to the rule built, at max speed (`systems/units.md > GliderMovement`);
   - a target ahead of it, or outside its circle, is bombed as before: the existing tests;
   - the Move, if it needed the fix.
3. **The hash:** if you add state, take the next tag above the highest in its namespace (`artifacts/director/hash-tags.md`, the rule since 2026-11-29), and name it in your report.

## Checks
- `cargo test -p sc_sim --lib`;
- `sim_air` and the other test programs with the aircraft tests (`grep -lE 'aircraft|air_doors|glider' crates/sim/tests/sim_*.rs`), and `cargo test -p sc_sim --test sim_game`;
- `cargo test --workspace --test sim_golden`: goldens with gliders may move (the Specter's, the Hornet's, the Dragonfly's, the Pilgrim's). Re-bless only those the change explains, and say why each moved;
- `cargo test -p sc_ai`: if a row moves, say which and why;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `GO: a glider loops round to a target inside its turning circle`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **IA**, the Cults' Inspire: `buffs.rs` and the attack speed's combat math. Keep out of them.
- **SU** (merged before you) changed the unarmed Specter's orders: `Sim::takes_attack_for_ammo`, `step_unarmed`, the gate's Attack Ground. **SD** follows you in the same code (the unarmed Attack with no Tier 3 Tunnel), so keep your change to the steering where you can.

## Don't
- **As built:** the glider's speeds and its idle circling, the landing approach at an air door, and the bomb's own rules.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the rule as built, and the gliders it covers;
- the Move: fixed or not needed;
- the tests;
- the hash tag, and the goldens and `sc_ai` rows that moved, and why;
- anything left.
