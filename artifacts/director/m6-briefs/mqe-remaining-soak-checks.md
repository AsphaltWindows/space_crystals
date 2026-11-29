# Task MQe: the rest of M6's soak checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work". Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 35 tool calls, a hard limit.**

M6's QA asks for soak checks of M6's new state (`artifacts/director/m6-plan.md > #### MQ: M6's QA`, with the original QA brief's list, `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6mq-qa.md > ## Soak invariants`).
- **Already done:** MQa extended L1 (ammo, the owner's Airfield) and added J1 (the armed Prism's chain) and Q1 (thrust charges). D1 bounds the stocks, and N1 expires the patches.
- **Four are left.** They are yours.

## Why
- **`crates/sim/src/testing/invariants.rs` and its modules:**
  - `rules()`, and a capability's `Capability::invariant`, are what the fuzz and the seed sweep run;
  - `Checks` gives a check what the checker remembers of each unit from the tick before (`seen`), and the units the tick's inputs teleported;
  - J1's `relays::Dropped` is the pattern for a check with a memory of its own.
- **The lesson of MQa's X1, dropped:** a check that can't fail checks nothing. Each new check has a negative test that breaks the state, in the way a real bug would, and sees that check fail.

## Goal
1. **A deploying or deployed unit doesn't move,** by `systems/mechanics/modes.md > Archetype: Deploy (an order)`:
   - find every unit kind with the Deploy archetype in the defs;
   - between ticks, while it is switching or deployed, its position is unchanged and it has no momentum, unless the tick's inputs teleported it;
   - if the doc lets something move such a unit (a push, a carrier), the check allows exactly that, and says so.
2. **A mine never moves:** a mine stays where it was laid (`factions/gdo/units/twister.md > Mines`; `systems/mechanics/spawned_objects.md > Common rules for spawned objects`), unless the tick's inputs teleported it.
3. **The Supply Chopper carries one kind at a time:** never units and Supplies at once (`factions/gdo/units/supply_chopper.md > Cargo`), held Choppers included.
4. **No two `OrderKind`s hash under one tag:**
   - a unit test beside the state hash's encoding of `OrderKind`;
   - it covers every variant, so that a new variant can't be left out, for example through an exhaustive match;
   - `artifacts/director/hash-tags.md` is the registry the slices followed: read it, don't edit it;
   - `sim/capabilities.rs`'s `tags_are_unique_and_in_hash_order` already does this for the optional `Object` states.
- **Each check:** a new code (the ones in use are listed on `Violation::invariant`), in `rules()` or a capability's `invariant`.
5. **One test for design change 0501** (`artifacts/designer/changes/0501-descending-through-a-destroyed-air-door.md`, its Verification):
   - its first step is tested already: `a_phantom_descending_into_a_destroyed_tunnel_dies_with_it` (`crates/sim/tests/air_doors/entering.rs`);
   - write its second beside it: a Phantom still flying to the door when its Tunnel is destroyed lives, and idles.
   - If the sim does otherwise, that's a bug to report, not to fix.

## Checks
- `cargo test -p sc_sim --lib`;
- `cargo test -p sc_sim --test sim_game`;
- **the seed sweep,** `cargo test -q -p sc_sim --test sim_game -- --ignored seed_sweep`:
  - a new check that fails there is either a wrong check or a real bug, so find out which;
  - fix a wrong check;
  - report a real bug with its seed and tick, and don't fix the sim;
- `cargo test --workspace --test sim_golden`: the goldens check the invariants; none may move, and none may fail;
- the test programs with the vehicle, mine and Chopper tests (`grep -lE 'deploy|mine|chopper' crates/sim/tests/sim_*.rs`);
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- One commit: `MQe: the rest of M6's soak checks (deploys, mines, the Chopper's cargo, order tags)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit as each check goes green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **MQb1** (the GDO's walkthrough): `qa/walkthrough/m6/` only.

## Don't
- **The sim's rules:** don't change them. A check that a rule breaks is a bug report, not a fix.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- Don't leave cargo runs going when you report.

## Report
At most 6 lines:
- each check: its code, what it checks, and how its negative test breaks the state;
- the seed sweep's result, and any real bug, with its seed and tick;
- the goldens and the other checks;
- anything left.
