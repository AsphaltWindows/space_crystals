# Task MQ8a: M8's invariants (cooldowns, Disable, anchors, stasis and orders, queued casts, underground, auras) and the Psion in the soak fight

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **Keep your context tight**: read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.**

## Your first command
Your worktree starts at origin/master (every M8 mechanic merged). Seed your build cache from an idle one and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4ee2a5221f515f17/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite, never quote)
`systems/mechanics/ability_cooldowns.md`; `systems/mechanics/stasis.md > Rules` (timed effects pause; orders dropped, refused while in stasis); `systems/mechanics/disable.md`; `systems/mechanics/anchored_teleport.md`; `systems/mechanics/energy_and_effects.md > Queueing`; `systems/mechanics/shield_regeneration_aura.md`; `factions/colonists/units/psion.md`; underground surfacing as 0580 left it (grep `underground::reserves`).

## As built (where to look)
- The invariants: `crates/sim/src/testing/invariants.rs` (the list each runs from; `teleported()` already knows `PhaseShifted`), one module per family in `crates/sim/src/testing/invariants/` (e.g. `frozen.rs`: X1, whose bound is already the longest stasis of any source; `fields.rs`: N2, already "who an aura affects"; `tethers.rs`, `energy.rs`, `reservations.rs`, `detection.rs`), each with negative tests that break it (`frozen.rs`' `a_stasis_or_a_delay_that_thaws_breaks_x1_or_y2` is the form).
- The soak fight: `crates/sim/tests/pairings/soak/fight.rs` (no Psion in it yet).
- The mechanics: cooldowns (grep `cooldown` in `crates/sim/src/`), `crate::disable`, `crate::anchor`, `crate::stasis` (`drops_orders`), `crate::regeneration_aura`, `crate::underground`.

## Goal
1. **The Psion in the soak fight**: Psions on the Colonists' side casting each ability during the fight (Disable on an enemy ground vehicle, Phase Anchor then Phase Shift, Preserve), some of them Shift-queued behind moves; a Shield Battery giving its aura beside them if the fight has none. Every invariant then runs over them.
2. **New invariants**, each registered like the others, each with a negative test that breaks it, each citing its design location:
   - **Cooldowns**: each ability's time left is at most its def's cooldown; between two checks it falls by exactly one tick, stays while the unit was in stasis at both, and starts (to its full time) only on a tick the unit cast that ability. So a refused or dropped cast never starts one.
   - **V1, Disable**: a disabled unit is of a base the Disable lists, on the surface (a surfacing unit counts: 0580), not in stasis; its caster on the map and within the leash, or the Disable ends that tick; its end within the spell's time from now; a caster in stasis keeps its Disable (`disable.md`).
   - **Anchors**: at most one anchor in flight per unit; its target within the spell's range of its launch point; it lands no later than its launch plus its flight; it is gone with its caster; a shifted unit arrives where `teleported()` expects.
   - **Stasis and orders** (0584): a unit in stasis has no orders and no attack under way (what the design keeps, such as a deploy or a process under way, is not an order: check how it is stored and exempt only that).
   - **Queued casts** (`energy_and_effects.md > Queueing`): energy falls only on a tick the unit casts or a drain it has on runs (a queued cast pays at its turn, a dropped step pays nothing); `Unit::dropped` is empty as the tick leaves the state; an around-caster `CastToward` is never in `Approach`; a unit whose queued self-stasis went off has an empty queue.
   - **Underground** (0580): an underground object not reserving its spot is never seen or recorded by a non-owner unless detected, never a non-owner's single-target target or Disable target; a reserving one is seen, Ground and an obstacle from the same tick; a disabled surfacing unit keeps its reservation.
   - **Auras**: a held unit (a passenger) gives none; N2 covers the rest (check and extend it if not).
   An item that can't be stated over the state from tick to tick: a targeted test instead, named in your report.
3. **Docs**: the invariants' list in `docs/architecture` (grep `X1` or `N2` to find it), citing locations only.

## When an invariant fails on master's behaviour
First check the invariant against the design. If the sim is wrong, a fix of up to about 20 lines goes in its own commit `MQ8a fix: …` with a test; anything larger: report it with its reproduction (seed, tick, unit) and leave that clause out (its negative test kept, `#[ignore]` with the reason). Never weaken a clause to pass without saying so.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (**none may move**: invariants don't change state; if one does, report which and why, don't re-bless); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M8-7** (the golden `colonists_psion` in `crates/sim/tests/golden/`, the Colonists' unit lists in `docs/architecture`, `qa/walkthrough/m8/`). Keep out of `crates/sim/tests/golden/` and `qa/`; in `docs/architecture` edit only the invariants' lists.

## Commit
One commit, `MQ8a: M8's invariants (cooldowns, Disable, anchors, stasis and orders, queued casts, underground, auras) and the Psion in the soak fight`, amended as you go (fixes in their own commits before it), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the client**, **the AI**, **the goldens**.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the soak fight's Psions (what each casts, when); each invariant (its id, its module, its negative test); the targeted tests instead; fixes and failures found; the checks (each, green or not). Then **Handoff**, at most 4 lines, for MQ8b (seed sweep, `ai_games`, perf A/B): what to watch.
