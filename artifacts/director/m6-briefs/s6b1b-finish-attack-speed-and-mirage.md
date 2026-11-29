# Task S6b1b: Finish S6b1: green, 0464's tests, the goldens

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 50 tool calls, a hard limit.**

S6b1 built design changes 0455 and 0464 and stopped at its budget with a WIP commit that isn't green. Its brief is `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/s6b1-attack-speed-and-mirage.md`: its parts, acceptance and checks still stand. You finish it.

## Start
- **Take S6b1's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-a0808cc06efdbcf88`. That branch is master plus S6b1's one WIP commit, rebased by the Director with no conflict.

## What S6b1 built
- **0455:**
  - `crates/sim/src/combat/attack_speed.rs`: `SpeedFactor`, an exact fraction; `frames()` rounds once, then gives the minimums first, then the largest remainders;
  - the tunables `tuning.combat.min_firing_ticks` and `min_phase_ticks`; the defs' `IncrementEffects::speed_percent` and `BuffEffect::Inspire { speed_percent, faster_attacks }`;
  - the factor built in `augmentation::attack_speed`, `buffs::attack_speed` and `buffs::movement_speed`, and applied in `combat::weapon_ref`.
  - **Its unit test** asserts the whole cycle table, with the phases. The Director checked the table against the share-out rule: it is right.
  - **Rewritten to 0455:** `tests/prayer_mobile/inspire.rs`, `tests/augmentation/stats.rs` and `src/augmentation/tests.rs`.
- **0464:**
  - `Sim::cast_mirage` copies the parent's buffs, with each `until`, to every illusion;
  - `OrderKind::Mirage` (hash tag 50), in `orders/mirage.rs`, run by `Sim::step_mirages` after `step_lays`. Without the energy it gives `SimEvent::OrderDropped`;
  - the gate refuses an illusion's Shift+F (`IllusionsCantCast`), through `casters` and `check_caster` (`sim/gate/orders.rs`);
  - the client: `PanelCommand::queued_order`, so that Shift+F sends a queued `OrderKind::Mirage`.

## Goal
1. **Green:**
   - S6b1 fixed two type errors in `tests/prayer_mobile/inspire.rs` and a registry row, but never re-ran them. Build and run `sim_cults`, then the rest of the checks below. Fix what fails.
   - An exhaustive `match` on `OrderKind` that misses `Mirage` will show as a build error: give it its arm.
2. **0464's acceptance tests,** as S6b1's brief has them (its Part 2's Acceptance):
   - an inspired Disciple casts Mirage 4 s later: all five move at the inspired speed, and the illusions' buff ends in the same tick as the parent's;
   - a Move, then Shift+F: Mirage casts when it arrives;
   - with too little energy then, nothing is cast, and the refusal feedback comes;
   - plain F during a Move still casts at once;
   - an illusion's Shift+F is refused;
   - `cults_mirage` doesn't move.
3. **The goldens:** `cargo test --workspace --test sim_golden`.
   - `cults_prayer_mobile` is expected to move, by Inspire. A golden with an augmented Recruit may move too.
   - For each that moves, check that 0455 explains it (an inspired unit, or an augmented one, in its scene), then re-bless it as m6-common's "Goldens" says. List them with their new hashes.
   - A golden that moves with no such unit is a bug: find it, and don't bless it.
4. **The computer players:** `cargo test -p sc_ai`. If a row moves, say which and why: the Cults' computer player may augment Recruits or cast Inspire.
5. **The client:** `cargo test -p space_crystals`. Regenerate the controls doc (`UPDATE_DOCS=1 cargo test -q -p space_crystals --test game playtest_docs::controls`). If the panel snapshot changes for the Mirage row, re-bless it (`SC_BLESS=1 cargo test -q -p space_crystals --lib every_kinds_panel_matches_the_snapshot`) and check that only that row moved.
6. **Placeholders:** S6b1 named three. Mark each in the code as `Placeholder (not in the design: …)`, if it isn't marked yet:
   - a factor at or below 0, clamped to 1/100;
   - a weapon phase of 0 frames, which stays 0;
   - Inspire's attack speed on the unit's own attack only, not on a borrowed weapon (a Recruit in a Garrison fires the Militant's).

## Checks
- `cargo test -p sc_sim --lib`;
- the test programs with the augmentation, buff, Inspire, Mirage and Cults tests (`grep -lE 'augment|buff|inspire|mirage|cults' crates/sim/tests/sim_*.rs`);
- the goldens, `sc_ai` and `space_crystals`, as above;
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Commits
- **Squash** S6b1's WIP and your work into one commit: `S6b1: attack speed, Metabolism and Inspire as percentages (0455); Mirage copies buffs, Shift+F queues (0464)`.
- Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- **Commit early:** once it is green, commit, and amend as you go. If the budget message comes before then, commit as WIP anyway.

## Running beside you
- **S6b2** (0459, the Tunnel's exit; the 0456 and 0457 marks; the Shroud's edge): `sim/network/ejects.rs`, def marks, `shroud_view.rs`.
- **R9** (one garrison holder), in the Director's gate: `combat/occupants.rs`, `holding.rs`.

## Don't
- **S6b2's parts,** and R9's.
- **Rules:** 0455's and 0464's only, as built.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.

## Report
At most 6 lines:
- what failed, and your fixes;
- 0464's tests;
- the goldens that moved, why, and their new hashes; the `sc_ai` rows;
- the client: the snapshot, the controls doc;
- anything left.
