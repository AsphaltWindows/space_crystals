# Task DF: an enemy's paths go round a deploying site (design change 0505's Verification)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

## The bug
Design change 0505 (`artifacts/designer/changes/0505-deploy-footprint-blocks-during-switch.md`) confirms the rule as built. Once a targeted deploy into a structure starts, its whole footprint is an obstacle to every ground unit, own or enemy (`systems/mechanics/modes.md > Archetype: Deploy (an order)`). Its Verification: an enemy vehicle driven at a deploying Prospector's site paths around it, and the Outpost stands on schedule.
- **What the Director found:**
  - player 2's Twister, sent across player 1's Prospector's site while it deploys, never enters the site, and the Outpost stands on schedule;
  - but it stops at the site's west edge, about (610, 307), its Move ended, instead of going round;
  - player 1's own Twister, sent the same way, goes round and arrives.
- **The likely cause:** a player's paths plan by what that player knows blocks (`paths::blocking`, `knowledge::own_blockers`, and a record's `remembered_blocking`). The owner knows of its unit's site under way (`vehicle_deploy::site_under_way`). An enemy that sees the deploying unit seems to know nothing of its site, so it plans straight through and stops at the true grid's edge. Confirm or correct this.
- **The test:** `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/df-enemy-vehicle-test.rs`, written for `crates/sim/src/sim/tests/deploy_at.rs`. Put it before the test whose doc comment begins `/// A deploying site blocks placement as it blocks movement`. It fails now on "it got across".

## Goal
1. **The fix:** an enemy that sees a deploying unit's site knows it blocks, as it would know a structure it sees there.
   - Decide what an enemy keeps of it once out of sight. For example, a record, as for a structure seen, which the Outpost replaces at completion. Say which you chose, and why.
   - The test above passes.
2. **The cases 0505 likens it to:** a construction site from its start, and a rising Laser Turret's footprint.
   - Check, by a test each, that an enemy unit sent across one goes round. Write them in the test modules of those features.
   - A failing one is the same bug: fix it the same way, or report it if the fix differs.
3. **Why the Move ended at the edge:** a unit blocked by what it didn't know should learn it and go round, not drop its order. Find why it gave up. If the knowledge fix leaves no case where it matters, say so and leave it; otherwise report it, don't fix it.
- **The hash:** a player's records and path knowledge are hashed. If you add state, take the next tag above the highest in its namespace (`artifacts/director/hash-tags.md`, the rule since 2026-11-29), and name it in your report.

## Checks
- `cargo test -p sc_sim --lib`;
- `cargo test -p sc_sim --test sim_game`;
- the test programs with the vision, knowledge, path and deploy tests (`grep -lE 'vision|knowledge|paths|deploy' crates/sim/tests/sim_*.rs`);
- `cargo test --workspace --test sim_golden`: a golden may move if an enemy saw a deploying site. Re-bless only that one, and say why it moved;
- `cargo test -p sc_ai`: if a row moves, say which and why;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `DF: an enemy's paths go round a deploying site (0505)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each part goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **SQ2**, finishing the stock purchases: `crate::stock`, `sim/drones.rs`, `sim/removal.rs`, the gate's orders and the client's panels. Keep out of them.

## Don't
- **The deploy's rules:** the footprint blocking from the switch's start is as the design has it. Don't change who it blocks, or when.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the cause and the fix, with what an enemy keeps out of sight;
- the construction site and the rising Laser Turret;
- why the Move ended, and whether it still matters;
- the hash, and any golden or `sc_ai` row that moved, and why;
- anything left.
