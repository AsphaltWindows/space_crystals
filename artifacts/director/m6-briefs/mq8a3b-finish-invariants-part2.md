# Task MQ8a3b: finish MQ8a3's invariants: E2, O2, U3 and the aura's tests run and green; U3's two missing tests; the docs' invariant list; the end checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Then MQ8a3's brief for its design locations, its rule for failures on master's behaviour and its notes (skip its "Your first command" and its Goal list: yours is below): `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/mq8a3-invariants-part2-soak.md`. Don't read `ARCHITECTURE.md`, the plans or other briefs. **MQ8a3 spent 142k context in 71 calls: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you fix. Start no timers or sleeps of your own. **Amend after each step that works.**

## Your first command
Your worktree starts at origin/master (MQ8a's fix and invariants C2, V3, A2, X2 merged). Bring in MQ8a3's work in progress (one commit, `faa912cd`, on the same code), seed your build cache from its worktree (idle; built with it), and build, in the background:
`git cherry-pick faa912cd && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-afd1ede13d1954539/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## What MQ8a3 left (its report; **no new test run yet**)
- **E2** (`invariants/energy.rs`, `Energies`, checked from `rules()`), compiled; negative test `energy_that_falls_with_no_cause_breaks_e2` (assumes the Psion's starting energy ≥ 1); `cooldowns::cast` made `pub(super)` for the self-cast check.
- **O2** (new `invariants/casts.rs`), compiled; negative test `a_cast_round_its_caster_that_turns_breaks_o2`.
- **U3** (`invariants/detection.rs`, `Surfacing`), compiled; negative test `a_target_below_ground_hidden_from_its_attacker_breaks_u3` (may fail on its JSON edit `object(json,2)["attack"]["target"]` if the Guard's attack is null when saved). Its "below ground and Disabled" clause is always caught first by V3 (fine: say so in its doc).
- **The aura**: `a_battery_in_stasis_gives_no_bonus` in `fields.rs`, compile unverified (`Sim::stasis` made `pub(crate)`). Its doc comment wrongly says no carrier holds a Battery: the GDO Supply Chopper takes a TrackedVehicle (`defs/gdo/units/supply_chopper.rs`).
- `invariants.rs`' doc lists (`Violation`'s invariant list, `check_rules`' doc) lack E2, O2, U3.

## Goal, in this order
1. Build; run the four new tests by name; fix what fails (a test's setup first; a clause only against the design).
2. The aura: correct the carrier comment and add the test that a Battery carried by a Supply Chopper (given to the Battery's owner) gives no bonus to a damaged unit beside the Chopper.
3. U3's missing tests: the negative test for "a unit disabled at both checks that reserved its spot still reserves it" (e.g. from `disable/tests/paused.rs`' `held_game`); the targeted test "a reserving unit is an obstacle from the same tick" in `crates/sim/tests/transport/surfacing.rs` (find the tick a Guard would first overlap the spot without a Surface; Surface as late as the check still passes; assert the Guard never overlaps from the tick the spot is reserved).
4. E2, O2, U3 in `invariants.rs`' doc lists; **the invariants' list in `docs/architecture`** (grep `N2`): C2, V3, A2, X2 and E2, O2, U3, citing locations only.
5. `cargo test -p sc_sim --no-fail-fast` green, then the end checks.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move: report any, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **MQ8a3c** (the Psion in the soak fight: `crates/sim/tests/pairings/`; 0566's citations: comments in `crates/sim/src/stasis.rs`, `buffs.rs`, `sim/stasis/tests/*`, `crates/game/src/command_ui/feedback.rs`). Keep out of those files.

## Commit
Amend MQ8a3's commit as you go (sim fixes, if any, in their own commits before it), its subject at the end `MQ8a3: the invariants E2 (energy), O2 (casts round their caster), U3 (underground); the aura's tests; the invariants' docs`, ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The soak fight, 0566's citations** (MQ8a3c's), **the client**, **the AI**, **the design** (a gap goes in your report), **the goldens**.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`, no interactive git; amend only MQ8a3's commit and your own fix commits.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: each invariant (its negative test green; any clause changed and why); the aura's tests; U3's two tests; what the sim tests found; the docs; the checks (each, green or not).
