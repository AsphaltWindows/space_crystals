# Task M12-D: the Disabled state becomes a mechanic of its own, which any source can apply; the Psion's tether is one source

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Phases that read before they build run out of context.** Start your first build at once; read only the lines each edit needs, from the map below; let the compiler find the rest. Commit after each step.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-adef2728c5cd76dbd/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Colonists' Psion disables an enemy vehicle by a tether (`crate::disable`). The design has split that in two: **Disabled** is now a vehicle state any source can put a vehicle in (`systems/mechanics/disabled.md`), and the tether (`systems/mechanics/disable.md`) is one way to deliver it. The next source, the Syndicate Guard's EMP Grenade, comes in a later phase: it disables every ground vehicle in its blast for a fixed time, with no caster and no tether, enemy or not. This phase makes the state ready for it. **No behaviour changes for the Psion.**

## The design (cite locations, never quote)
- `systems/mechanics/disabled.md`: `> Who can be disabled`, `> What it does`, `> Duration and overlap` (two sources at once: disabled until the last ends, each source's time running on its own; stasis ends it), `> Shown`;
- `systems/mechanics/disable.md > Rules`: what is left there is the tether's delivery (enemy only, the visible target, the leash, the caster's stasis, queueing), and a tether refused on a vehicle already disabled by anything;
- the change entry: `/home/iv/dev/space_crystals/artifacts/designer/changes/0612-disabled-state-mechanic.md` (its Verification).

The design root is `/home/iv/dev/space_crystals/artifacts/designer/design/`.

## The map (line numbers on master, approximate)
- **The state today:** `crates/sim/src/disable.rs`: its module docs (line 1-60) describe every rule and where each is enforced; `pub struct Disabled { caster, until }` (line 63), `holds` (77), `DisableEnd` (96), `past_leash` (123). `Object::disabled: Option<crate::disable::Disabled>` (`object.rs` line 284).
- **The Sim side:** `crates/sim/src/sim/disable.rs`: `disabled_of` (14), `disable(caster, target, duration)` (21), `step_disables` (53), `end_disable` (68), `casters_gone` (78). The cast: `sim/cast_on.rs` (`OnUnitEffect::Disable`; the refusal `Reject::TargetDisabled`).
- **Events:** `crates/sim/src/events.rs` line 595-608 (`SimEvent::Disabled { unit, caster, until }`, `DisableEnded { unit, why }`); the client draws the tether and the ring from them: `crates/game/src/combat_effects/disables.rs`, `crates/game/src/viewer_events.rs`.
- **Readers of the state** (grep `disabled` in `crates/sim/src`): `acts.rs`, `movement/scratch.rs`, `movement/yielding.rs`, `combat/step.rs`, `relay.rs`, `vehicle_deploy.rs`, `regeneration_aura.rs`, `sim/transform.rs`, `sim/anchor.rs`, `sim/gate/`, `sim/network/`, `sim/holding/`, `sim/producers/release.rs`, `orders/run.rs`, `testing/invariants/disables.rs`. Most ask only "is it disabled": give them one query of the state.
- **Tests:** `crates/sim/src/disable/tests.rs`, `disable/tests/{paused,queued}.rs`, and the Psion's in `crates/sim/tests/psion.rs`.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The state** in a module of its own (`crate::disabled`), its rules cited to `systems/mechanics/disabled.md`: which units can be disabled, what it does (the readers above), its sources each with its own end tick, released when the last ends, ended by stasis or death. A source applying to a vehicle already disabled adds its own time; the vehicle is released only when every source has ended. One entry point for a timed source with no caster (the EMP's later; a `pub(crate)` `Sim` method), and the tether as the other source. A query of the ticks left until release, for the owner's timer a later client phase shows.
2. **The tether** stays in `crate::disable`, its rules cited to `systems/mechanics/disable.md > Rules`: its ends (its time, the leash, its caster gone) end the tether's source only; a vehicle still disabled by another source stays disabled; the tether is refused on a vehicle disabled by any source (`Reject::TargetDisabled`, as now). Its events keep meaning what the client draws (the tether's line while the tether lasts; the ring while the vehicle is disabled).
3. **No golden moves:** hash and serialize a tether-only state exactly as today's (the same values in the same order), so every golden passes un-blessed; a timed source adds to the hash only when present.
4. **Tests** beside `disable/tests.rs` (a test-only helper or a `DebugCommand` may apply a timed source until the EMP exists): a timed source stops a vehicle for its time and releases it; a vehicle under a timed source refuses a tether; a tether, then a timed source longer than it: the leash breaking ends the tether and the vehicle stays disabled until the timed source ends; the timed source ending first leaves the tether holding; stasis ends both; every existing Psion test passes unchanged.
5. **Docs:** `docs/architecture/combat.md` and `movement-and-collision.md` where Disable is described (grep `Disable`): the state and its sources. Cite design locations; never quote them.

## Checks, once each at the end
- `cargo test -p sc_sim --lib disable` and `cargo test -p sc_sim --test sim_gdo_colonists psion` (or wherever the Psion's tests run: grep `mod psion`);
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M12-R1** (the Syndicate's research): `crates/sim/src/defs/research.rs`, `defs/syndicate/`, `defs/gdo/`, `defs/cults/research.rs`, `sim/producers/research.rs`, `tech.rs`, the client's `command_ui/feedback.rs`, `command_ui/interface/templates/syndicate/`, `kinds/syndicate/`, the generated panels' snapshot and `docs/playtest/controls.md`, `docs/architecture/production.md`, and a new `crates/sim/tests/syndicate_research/`. It adds a `Reject` variant in `sim/gate/reject.rs`: if you add one too, the Director merges them. Keep out of its files.

## Commit
One commit, `M12-D: the Disabled state, its own mechanic: any source applies it, the Psion's tether one of them`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The EMP Grenade** (a later phase) or any new look in the client (the owner's timer is a later client phase); the client changes only as the sim's types make it.
- **Behaviour:** the Psion's Disable must behave exactly as before.
- **The design.** A gap or contradiction goes in your report.
- **Goldens:** none may move.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the state's module, its sources, the entry point for a timed source, the query of the time left;
- what the tether's ends do now, and the events;
- the tests (names), each with what it shows;
- anything found;
- the checks (each, green or not).
