# Task M8-SQ2b2: finish M8-SQ2b (queued casts in the client): a Shift targeting on a greyed cast, two test setups, the end checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then M8-SQ2b's brief, for its goals, design, map, tests and rules: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m8-sq2b-queued-casts-feedback.md` (skip its "Your first command"). Don't read `ARCHITECTURE.md`, the plans or other briefs. **M8-SQ2b spent 146k of context in 91 calls: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); **don't read the whole diff**: read what an error, a failing test or the list below points at. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -60`). Start no timers or sleeps of your own. **Compile after each fix; amend after each step that compiles.**

## Your first command
Your worktree starts at origin/master (M8-SQ2a merged). Bring in M8-SQ2b's work in progress (one commit, `63941ae0`), seed your build cache from its worktree (idle; built with that commit), and build, in the background:
`git cherry-pick 63941ae0 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4c45ce940febc9ce/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What M8-SQ2b wrote (its report; it builds clean with `--all-targets`; no sim code)
- **Goal 1**: the refusal was `interface/panel.rs::press` (`Nothing` for a greyed slot); new `press_queued`, called by `systems/panel.rs::press_command_slots` while Shift is held, presses a slot greyed only by `WhyUnavailable::judged_at_turn` (a cooldown, `Reject::CoolingDown | NotEnoughEnergy`) when its command `.queues()`; a mode switch (no `queued_form`) stays refused; the press logic moved into `command_press(command)`. Untargeted half tested green. **Bug**: `interface.rs::still_valid` (run by `validate_interface`) cancels an `AwaitingTarget` whose button is greyed, so Shift+F on a Suppress short of energy (or a greyed Phase Anchor or unit cast) falls straight back to the default state.
- **Goal 2**: `feedback.rs::dropped_text` returns `Option<&str>`; `dropped_cast` rebuilds what the press sends unqueued (`Command::Ability` for a self-cast, a launch, Phase Shift, Mirage, a unit cast; `Command::Cast` for the Prayer-mobile's, Inspire at where its caster stands now; Shroud's unqueued order) and checks it with `sim.validate`; a cooldown shows `cooling_down_text(spell)`; a cast the gate would take now (Suppress's arc) `CANNOT_DO_TEXT`, marked placeholder (every caster has a full CastArc today: `sim/cast_on.rs` module docs, a placeholder too; keep it so, citing that); a vehicle deploy's drops as built.
- **Goal 3**: a unit in stasis (`sim.stasis_of`) gives `None`: no message; a Preserve dropped for its cooldown gives its message (tested green).
- **Goal 4**: done and tested in part: `orders.rs::indicator_of` gives `None` for a `CastToward` cast round its caster; `indicators.rs::indicator` and `order_color` read it. The unit test `indicators/tests.rs::a_queued_inspire_has_no_mark_and_a_suppress_has_one` never ran.
- **Tests**: new `crates/game/tests/commands/queued_casts.rs` (`psion_game`, `GROUND`, `prayer_mobile_game` made `pub(super)`). Green: `shift_d_queues_a_cooling_down_preserve_which_drops_with_the_cooldowns_message`, `shift_r_queues_an_inspire_short_of_energy`, `shift_f_in_stasis_is_refused`, the existing `psion_ui`, `prayer_mobile`, `mirage`. **Failing**: `a_queued_suppress_short_of_energy_says_so` (the bug above); `a_queued_phase_shift_whose_anchor_landed_says_no_anchor` (the Shift+F after the anchor's click sent no `PhaseShift`: the anchor isn't flying yet on that frame, so F is still Phase Anchor: update, and assert `anchor_of` is `Some`, before the Shift+F); `the_move_a_queued_preserve_drops_says_nothing` (the Move still queued after 4 updates: update until `stasis_of` is `Some`, and check how the Shift right-click went in).
- **Docs**: written (`client-architecture-command-ui.md`'s Shift-on-a-cast paragraph; a sentence in `controls.md`'s preamble); `playtest_docs` not run.

## The Director's decision: a Shift targeting on a greyed cast
In `still_valid`, a pending targeting stays valid when `press_queued` would start it (its button greyed only for cooldown or energy, its command queueing); update its doc. So a targeting started without Shift survives its button greying, and a click without Shift then goes to the gate: **check that such a refused click gives its refusal's message for `Command::Cast`** (as `CastOn`'s does, `Clicked::Refused`); if it gives none, make it give its message as `CastOn`'s does. Test: Shift+F on a Suppress short of energy, then the Shift-click: the queued `CastToward` goes out.

## Goal, in this order
1. **The decision above**, its test; amend.
2. **The two test setups**, then `cargo test -p space_crystals --test game commands::queued_casts` and the indicators unit test (`cargo test -p space_crystals --lib indicators::`) green; amend.
3. **The end checks, once each**: `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs` (re-bless `controls.md` with `UPDATE_DOCS=1` if needed; revert `docs/playtest/placeholders.md` if it changes).

## Running beside you
- Maybe **M9-Qe** (the QA harness: `crates/game/src/qa*`, `crates/game/src/input.rs`, `qa/menus/`, `docs/architecture/qa-mode.md`). Keep out of those.

## Commit
Amend M8-SQ2b's commit as you go; at the end its subject is `M8-SQ2b: queued casts in the client: Shift on a cast cooling down or short of energy queues it; a dropped step names its reason; an Inspire step's look (0581, 0583)`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The sim**, **the AI**, **the panel's looks** (the greyed look stays).
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only M8-SQ2b's commit, which is yours to finish.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the targeting fix and the refused click's message; the two setups; the tests (each, green or not); the checks (each, green or not); anything left. Then **Handoff**, at most 5 lines, for M8-7 (the Director's shots) and MQ8 (invariants).
