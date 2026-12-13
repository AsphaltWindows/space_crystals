# Task MQ8a3c: the Psion in the soak fight; 0566's stale stasis citations re-pointed

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. **Keep your context tight**: read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result|soak' -A7 | head -50`). Start no timers or sleeps of your own. Amend your commit after each step that works.

## Your first command
Your worktree starts at origin/master (the invariants C2, V3, A2, X2 merged; they run every tick in the soak). Seed your build cache from an idle one and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a96f5c5310541fac0/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite, never quote)
`factions/colonists/units/psion.md` (Disable R, Phase Anchor and Phase Shift F, Preserve D); `systems/mechanics/energy_and_effects.md > Queueing`; `systems/mechanics/stasis.md > Rules`.

## Goal
1. **The Psion in the soak fight** (`crates/sim/tests/pairings/soak/fight.rs`): `(Psion, 2)` in the Colonists' extras, and a `Psion =>` arm beside the `ShieldBattery =>` one (around line 284) giving it, over the fight: a Disable on the nearest enemy ground vehicle (`cast_on(o.id, OnUnitEffect::Disable, …)` as the other casters' arms do), `Command::Ability(Ability::PhaseAnchor { at })` and later `Ability::PhaseShift`, `Ability::CastSelf { spell: OnSelfEffect::Stasis }`, and some of them Shift-queued behind a Move (`OrderKind::PhaseAnchor { at }`, `OrderKind::PhaseShift`, `OrderKind::CastSelf { .. }`, `OrderKind::CastOn { .. }` with `queue: true`). Follow how the fight already paces its casters' commands (by tick, by seed). Then **run the soak's fight once** (release, `--ignored`; grep `fight.rs` and `soak.rs` for its test name and any filter env var such as `SOAK_ONLY`; the Colonists' pairings at least, all if it takes under ~15 minutes) and report its summary lines. A violation: report the invariant, the seed, the tick and the unit; if it is the fight's commands (an order the rules refuse), fix the commands; if it looks like the sim or an invariant, report it with its reproduction and don't fix it.
2. **0566's stale citations**: comments that cite `factions/colonists/units/shield_battery.md > Stasis Shield` for a general stasis rule (frozen in time, nothing affects or moves a unit in stasis, no new effects, a channel broken) re-pointed to `systems/mechanics/stasis.md > Rules`. Grep the citation in `crates/` (about 13: `crates/sim/src/stasis.rs`, `buffs.rs`, `sim/stasis/tests.rs`, `sim/stasis/tests/{frozen,paused,untouched}.rs`, `crates/game/src/command_ui/feedback.rs`, `combat_effects/stasis_looks.rs`); **keep** those about the Stasis Shield itself (the spell as a stasis source, its targets, a Stasis Shield aimed at a unit in stasis, its looks). List each line changed or kept.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **MQ8a3b** (the invariants: `crates/sim/src/testing/`, `crates/sim/src/sim/stasis.rs`, `crates/sim/tests/transport/`, `crates/sim/src/disable/`, `docs/architecture`). Keep out of those.

## Commit
One commit, `MQ8a3c: the Psion in the soak fight; stasis rules cited from stasis.md (0566)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The invariants, the sim's rules, the client's behaviour, the design, the goldens.**
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`, no interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the Psion's arm (what it casts, when, which queued); the soak run (its command, its summary, any violation with its reproduction); the citations (changed and kept, with counts); the checks (each, green or not).
