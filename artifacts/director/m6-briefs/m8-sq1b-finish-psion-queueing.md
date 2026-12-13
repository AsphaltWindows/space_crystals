# Task M8-SQ1b: finish M8-SQ1 (the Psion's four casts Shift-queueable; Preserve clears the orders): build, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, the sections "How you work" and "M6 in the ruleset's form (T101): your checklist": their rules on reading, tests, comments, context and handoff apply. Then M8-SQ1's brief, for its goal, design, map, tests and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-sq1-psion-queueing-sim.md` (skip its "Your first command"). Don't read `ARCHITECTURE.md`, the plans or other briefs. **M8-SQ1 spent its whole context in 52 calls, reading: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); **don't read the whole diff**: read what an error, a failing test or the list below points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master. Bring in M8-SQ1's work-in-progress (one commit, `6d218791`), seed your build cache from its worktree, and build, in the background:
`git cherry-pick 6d218791 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a021affae064d8246/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M8-SQ1 wrote (its report; **its only build ran while it edited, so whether it builds is unknown; no new test has run**)
- **Three new order kinds** (`crates/sim/src/orders/registry.rs`, at the end; 55 the highest tag): `CastSelf { spell: OnSelfEffect }` tag 53 (`orders/cast_self.rs`: one step for any self-cast); `PhaseAnchor { at: Vec2 }` tag 54 (`at` clamped onto the map by the gate's `point_mut`); `PhaseShift` tag 55 (both in `orders/anchor.rs`); `ends_at: Stands`, `tethered_ok`. Registry tests updated (`one_of_each`, `variant`, `VARIANTS = 39`; `PhaseShift` among the kinds hashing their tag alone).
- **The gate:** all three `check_caster` (the type has the spell; illusions refused); with Shift, `CastSelf` and `PhaseAnchor` check nothing more at the press; without, `check_cast_self` / `check_anchor`; `PhaseShift` always `check_shift` (`NoAnchor` unless the projectile flies). `check_cast_self`, `check_anchor`, `check_shift` made `pub(crate)`.
- **At its turn:** phase 5a starts each step standing (the default `start`, as `Mirage`); `Sim::step_casts` (`sim/cast_on.rs` ~226-275) casts through the cast's own check, the one place the cooldown is judged: `Casting::OnSelf` → `cast_self`; `Casting::Anchor(Some(at))` → `launch_anchor` from where the Psion stands then; `Casting::Anchor(None)` → `phase_shift`; a failed cast drops the step (`OrderDropped`), starting no cooldown.
- **Preserve:** `Sim::preserve_clears(caster, spell, queued)` (`sim/cast_self.rs`): queued, every order behind it dropped in order, each with its `OrderDropped` (as the vehicle deploy does); pressed without Shift (0582, from `use_ability` in `sim/modes.rs`), the current order and queue cleared with no events, the mover stopped (momentum zeroed), the attack disengaged (`engage(None)`).
- **Disable:** `queueable: true` (`defs/colonists/units/psion.rs` ~81, citing `disable.md > Rules`; its def test ~165 updated); the existing `CastOn` step already drops a Disable whose cooldown isn't ready at its turn (`may_cast_on` with `now`).
- **Docs** updated: `anchor.rs`, `command.rs`' `Ability` variants, `sim/cast_self.rs`, `defs/spells.rs`, `stasis.rs` ("Its orders held"), `docs/architecture/combat.md`, `client-architecture-command-ui.md` (one example).
- **Tests written, unrun** (`sim/cast_self/tests.rs`): changed for 0582: `it_is_held_for_exactly_its_time_untouched_and_idle_after`, `a_press_behind_queued_orders_casts_at_once_and_clears_them`; new: `a_move_given_in_its_stasis_runs_after_it`, `a_stasis_shield_on_it_leaves_its_orders_to_resume`, `a_queued_stasis_at_its_turn_drops_the_orders_behind_it`, `a_queued_stasis_cooling_down_at_its_turn_is_dropped`; its new `idle()` helper sits between two tests.

## Goal, in this order
1. **Build the workspace** and fix its errors (a new `OrderKind` variant may break an exhaustive `match` in the client or the AI: give it the arm its neighbours have). Then `cargo test -p sc_sim --lib -- cast_self:: anchor:: registry:: psion disable::`, fixing what fails (a wrong scene: fix the test; a wrong rule: fix the code as M8-SQ1's brief says). Amend.
2. **Read only** `git show 6d218791 --stat`, then the diffs of `step_casts` (`sim/cast_on.rs`), `preserve_clears` (`sim/cast_self.rs`), `orders/anchor.rs` and `orders/cast_self.rs`, to know the steps.
3. **The anchor tests** (beside `sim/anchor/tests.rs`' launch tests, helpers `press`, `game`, `step` at ~41-137; the shift helpers in `anchor/tests/shift.rs` ~1-51): Move, then a queued Phase Anchor: it launches on arrival, from there; cooling down at its turn: dropped, no cooldown restarted; a queued Phase Shift refused with `NoAnchor` while no projectile flies (a merely queued launch included), accepted while one flies, teleporting at its turn, dropped if the projectile lands first; presses without Shift unchanged (at once, the orders kept). Amend.
4. **The Disable tests** (`disable/tests.rs`: its test def ~72-90; a variant with `queueable: true` ~481): Move to A, then a Shift-queued Disable on a tank beyond A: walks to A, approaches, disables; its cooldown not ready at its turn: dropped, no cooldown started. **The save/load test:** a queue holding each new step (and a queued Disable) saved and loaded: the state hash unchanged. Amend.
5. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::`. The client must still build and its tests pass (it sends none of the new orders yet).

## Running beside you
- **M9-E1b** (the Map Editor's leaving dialog: `crates/game/src/editor*`, `front_end*`). Keep out of those.

## Commit
Amend M8-SQ1's commit as you go; at the end its subject is `M8-SQ1: the Psion's four casts are Shift-queueable; Preserve clears the orders (0581, 0582)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The client** (M8-SQ2), **the other units' casts** (M8-SQ3), **the looks**, **the AI** (beyond a `match` arm the build needs).
- **The design:** don't change its rules; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only M8-SQ1's commit, which is yours to finish.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed; the tests added; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M8-SQ2 (the commands with Shift; how a drop at a step's turn reaches the client: `SimEvent::OrderDropped` carries no reason, so say what the client can read to name it) and M8-SQ3 (how another unit's cast plugs into the steps).
