# Task SCb: The Shadebringer's smoke in the client

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the section "How you work". Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.** This is a client phase (`crates/game`). The sim's smoke is built and merged: change nothing in `crates/sim` but a read-only accessor, if one is needed. QA screenshots are a separate pass after you: take none.

## Why
- **The design:** read these as they stand:
  - `factions/syndicate/units/shadebringer.md > Cover (toggle)` and `> Placeholder stats`;
  - `systems/mechanics/energy_and_effects.md > Ground fields`: a field is drawn over the Visible tiles only (0483).
- **The plan:** `artifacts/director/plan.md`, the Built entry "SC (the sim) The Shadebringer's Cover…" and its handoff for SCb.

## What's built
- **The smoke** is in `sim.patches()`: each `Patch` has a `kind` (`PatchKind::Smoke` or `Sludge`), a centre and a radius, and lasts its time.
- **The fog:** the tiles hidden in smoke and behind it are not Visible to the player, so the fog already covers them. Check that the client shows that shadow as it is; build nothing for it unless a test of yours shows it doesn't.
- **The sludge's look** (`crates/game/src/patches_view.rs`): its discs, clipped per tile by `Sight::shows_field` (`fog/sight.rs`, R5), under the units. It draws the sludge only: it filters on `PatchKind::Sludge`.
- **The Shadebringer's panel** already has the live F, Cover, with its labels (`command_ui/interface/commands/table.rs`).

## Goal
1. **The smoke's look:** draw each smoke patch in `patches_view.rs`, beside the sludge.
   - The same rule for who sees it: per tile, through `Sight::shows_field`.
   - The look is a placeholder, since the design gives none: a grey, mostly opaque disc of the patch's radius, drawn above the units so that it hides what is inside it. Mark it `Placeholder (not in the design: the smoke's look)`.
   - Keep the sludge's look unchanged.
2. **The fog's smoke shadow:** a test that, with a wall of smoke between a player's unit and an enemy, the tiles behind the wall show as fogged to that player, and the enemy unit there isn't drawn.
3. **Its owner's view:** the Shadebringer inside its own smoke sees nothing (Q0212 point 1, built in the sim). Its own units and the smoke still draw for its owner. Check it, and say what the player sees.

## Tests
- **The smoke draws** where the player sees it, over Visible tiles only, and not over fogged ones.
- **It clears:** once its time is over, it no longer draws.
- **The shadow:** as Goal 2.
- **Unchanged:** the sludge's tests, R5's per-tile tests.
- **Checks:** `cargo test -p space_crystals`, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Don't
- The sim's rules, and any other kind's look.
- Don't edit anything under `artifacts/`.
- **Commit early:** once the core builds and its tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 6 lines:
- the smoke's look and where it is drawn;
- the fog's shadow: built or as it was;
- placeholders for the Director to file as questions;
- **a handoff for the QA pass:** the scene and key presses for three shots: the fog with a smoke shadow behind a wall, the enemy's view of a unit inside smoke, and a Scan half over smoke.

Commit in your worktree: `Shadebringer: the smoke's look, over Visible tiles (the client)`.
