# Task M8-SQ3b: finish M8-SQ3 (every unit ability Shift-queueable unless its doc says not: the sim): build, test, fix, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, the sections "How you work" and "M6 in the ruleset's form (T101): your checklist": their rules on reading, tests, comments, context and handoff apply. Then M8-SQ3's brief, for its goal, design, map, tests and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-sq3-every-ability-queueable-sim.md` (skip its "Your first command"). Don't read `ARCHITECTURE.md`, the plans or other briefs. **M8-SQ3 spent its context in 72 calls: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); **don't read the whole diff**: read what an error, a failing test or the list below points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master (M8-SQ1 merged). Bring in M8-SQ3's work-in-progress (one commit, `6f66b904`, made on a copy of M8-SQ1 that master now has), seed your build cache from an idle one, and build, in the background:
`git cherry-pick 6f66b904 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa5391f3f4199db36/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## What M8-SQ3 wrote (its report; **nothing compiled; no test run**)
- **Inspire and Suppress** (no new kinds): queued as `Command::Order { kind: OrderKind::CastToward { ability, at }, queue: true }` (tag 52); `Command::Cast` unchanged (the client's sender and the AI untouched). The gate (`orders/cast_toward.rs`): without Shift still `LacksAbility`; with Shift `check_caster(units, |s| s.cast() == Some(ability))`, a point not finite refused `OffMap`. The step: Suppress starts in `Approach` and turns as built; Inspire (round its caster) starts in `Plain`, the mover stopped. At its turn `Sim::cast_toward` (`sim/cast_on.rs` ~233-300) judges `can_cast` (the energy then), the arc only for a `Toward` ability; a failure drops the step (`OrderDropped`), nothing paid.
- **Shroud:** a queued Shroud skips the gate's energy check; at its turn, short of 10 energy, dropped in its first tick (`OrderDropped`), nothing drained, the orders behind going on in that tick. Mechanism: `Unit::dropped: Vec<OrderKind>` (`orders/world.rs`); `orders::update` returns `(channelling, dropped)`; `sim/phase.rs` (~138-146) turns each into an `OrderDropped` after phase 5a; `dropped: Vec::new()` in the `Unit` literals (`orders/run.rs`, `orders/tests.rs`, `orders/gather/tests.rs`).
- **Overcharge and Stasis Shield:** no code (`CastOn`, `queueable: true`); tests only.
- **Docs updated:** `orders/cast_toward.rs`, `orders/registry.rs` (the `CastToward` doc), `sim/casts.rs`, `command.rs` (the `Cast` doc), `orders/shroud.rs`.
- **Tests, never compiled:** `crates/sim/tests/prayer_mobile/queued.rs` (new, `sim_cults`: a queued Suppress, a queued Inspire, both short of energy, save and load; `aimed.rs` helpers made `pub(super)`); `prayer_mobile/aimed.rs`' gate test (Shift now `Ok`); `tests/shroud/channel.rs` (`a_queued_shroud_short_of_10_energy_at_its_turn_is_dropped`, asserting `OrderDropped` at tick 178; new `a_shroud_queued_behind_a_move_starts_on_arrival_and_the_next_step_waits_for_its_end`, with a save and load); `crates/sim/tests/shield_battery/queued.rs` (new, `mod queued;` in `shield_battery.rs`, `sim_gdo_colonists`: behind a Move, a target removed, a Stasis target teleported out of sight, short of energy, save and load). Its guesses to check: `Tick` arithmetic `as u32` and the `inspires` pattern in `prayer_mobile/queued.rs`; whether `t.pos` and `debug_at` exist as used; whether `stasis::holds` is public (`shield_battery/queued.rs` ~77).

## The Director's decision: one press, one caster
`systems/mechanics/energy_and_effects.md` (its "One press, one caster" line; `systems/controls/selection.md > No smart-casting`): casters aren't Groupable; each press casts from one caster. **A queued `CastToward` goes to one caster only**, never to every caster in `units`: the first operational caster among them (as `can_cast` takes the first able one without Shift; energy and cooldown aren't judged at the press). Fix the gate so; a test: two Prayer-mobiles selected, Shift Suppress: only one queues it.

## Goal, in this order
1. **Build the workspace** and fix its errors; the decision above. Amend.
2. **The tests green:** `cargo test -p sc_sim --test sim_cults -- prayer_mobile:: shroud::`, then `--test sim_gdo_colonists -- shield_battery::`, then `cargo test -p sc_sim --lib -- orders:: cast_on::`, fixing what fails (tune distances and tolerances where a scene's numbers are off: M8-SQ3 guessed arrival within 48 su, `spent` within 2 ticks of regeneration of 100; a wrong rule: fix the code as M8-SQ3's brief says). Amend after each.
3. **Goal 4 of M8-SQ3's brief** (not started): Legionnaire Shift + R converts at once, its queued moves untouched; one more of Riot Shield, Sludge, Cover or Amplify likewise (a new `tests/conversion/not_queued.rs`, modelled on `orders_stay_and_the_unit_carries_on_with_its_other_weapon`, `conversion/main.rs` ~248-280; Riot Shield helpers in `tests/riot_shield/main.rs`; `Command::Ability` has no `queue`, so these confirm the built behaviour). Amend.
4. **The docs:** `docs/architecture` (grep "queueable", "Suppress", "Shroud", "never queued"). Cite locations only. Amend.
5. **The end checks, once each:** `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::`. The client must still build and its tests pass.

## Running beside you
- **M9-Qb** (the QA harness on the menus: `crates/game/src/qa*`, `cli*`, `crates/game/tests/front_end/`, `docs/playtest/`, `docs/architecture/qa-mode.md`). Keep out of those.

## Commit
Amend M8-SQ3's commit as you go; at the end its subject is `M8-SQ3: every unit ability Shift-queueable unless its doc says not: Inspire, Suppress, Shroud, Overcharge, Stasis Shield (0583)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The client** (M8-SQ2), **the looks**, **the AI**.
- **The design:** don't change its rules; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only M8-SQ3's commit, which is yours to finish.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: what failed and what you fixed; the one-caster gate; the tests added; the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M8-SQ2 (the commands with Shift for Inspire, Suppress, Shroud and the Battery's casts, and the drops to name) and MQ8a (invariants).
