# Task M11-C: M11's client: the Propulsion Labs' panel, the chopper's eight pips, the Sonic Grenade's queued throw and greyed R

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Phases that read before they build run out of context.** Start your first build at once; read only the lines each edit needs, from the map below; let the compiler and the tests find the rest.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build the client and its tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4371125134a1db2f/target target && cargo build -p space_crystals --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The sim has M11's new research and the Grenadier's Sonic Grenade. The client still lacks four things:
1. **The Propulsion Labs' panel's test** (the panel exists, generic, since M11-P1): Q Reinforced Airframes (the next level; greyed with the reason while its requirement is missing or the previous level is queued or in progress; gone after level 3), W Automated Rearming and E Expanded Cargo Bay (each greyed while queued or in progress, gone once researched), X Cancel Upgrade (cancels the last research queue entry, full refund).
2. **The Supply Chopper's passenger pips up to 8** once Expanded Cargo Bay is researched.
3. **A Shift-queued Sonic Grenade throw**: R, then a Shift+left-click on a spot, queues the throw behind the Grenadier's orders.
4. **R greyed "No sonic grenade"** while a Grenadier has thrown its grenade and isn't rearmed yet.

## The design (cite locations, never quote)
- `factions/gdo/structures/propulsion_labs.md > Research > Panel`; `factions/gdo/units/supply_chopper.md > Cargo`;
- `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)` and its `ObjectInterfaceState` heading (R, then left-click a spot; right-click or Escape cancels the targeting);
- `systems/controls/hud.md` (passenger pips; the panel's greyed commands and their reasons).
The change entries' Verification: `0603-reinforced-airframes.md`, `0604-automated-rearming-expanded-cargo-bay.md` and `0610-sonic-grenade.md` in `/home/iv/dev/space_crystals/artifacts/designer/changes/`.

## The map (line numbers on master, approximate)
- **Research panels:** `crates/game/src/command_ui/interface/templates/gdo/propulsion_labs.rs` (M11-P1's, copied from `advanced_mechanics.rs`: Q, W, E by the generic layout, X Cancel Upgrade; the panels' snapshot already lists it). Its test is missing: copy `crates/game/src/command_ui/interface/tests/advanced_mechanics.rs` for the Labs. The techs: `sc_sim::defs::Tech::{ReinforcedAirframesL1, L2, L3, AutomatedRearming, ExpandedCargoBay}`; their panel labels: `crates/game/src/command_ui/interface/commands/table.rs` (the `match tech`, about line 409).
- **Pips:** `passenger_pips` in `crates/game/src/combat_effects.rs` (line 437) returns `(def.capacity - sim.room(o.id), def.capacity)`. `Sim::room` already counts the research's extra places, so after Expanded Cargo Bay the pips are wrong. Use `sc_sim`'s `carry::capacity(def, sim.extra_places(o))` (or whatever `crates/sim/src/carry.rs` and `Sim::extra_places` export) for both numbers. `ABOARD_PIPS` (8) caps the pips drawn.
- **The queued throw:** `crates/game/src/command_ui/systems.rs` about line 284: a Shift-click of a pending `PanelCommand::Cast` that `queues()` sends `OrderKind::CastToward { ability, at }` with queue true; an unqueued one sends `Command::Cast` (`outbox.try_cast`), which the sim turns into `OrderKind::ThrowGrenade { at }` for a thrown ability (`crates/sim/src/sim/casts.rs` line 99-108). The sim's queued throw is `Command::Order { kind: OrderKind::ThrowGrenade { at }, queue: true, .. }` (its test: `crates/sim/tests/sonic_grenade/refusals.rs`, `a_queued_throw_follows_its_move`). Make the Sonic Grenade's Shift-click send that, for a thrown ability (`AbilityArea::Thrown`), not by name, and check what `queues()` (`crates/game/src/command_ui/interface/commands.rs`) answers for it.
- **Greyed R:** the panel's casts are greyed by `crates/game/src/command_ui/interface/conditions/probes.rs` (line 36, `PanelCommand::Cast`). Check that a Grenadier without its grenade greys R with the reason the design gives (the sim's `Reject::NoSonicGrenade`, displayed "no sonic grenade"), and that a group where any Grenadier still carries one keeps R live (every selected Grenadier with a grenade throws). The Grenadier's panel test: `crates/game/src/command_ui/interface/tests/syndicate.rs` about line 458.
- **Generated files:** the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and `docs/playtest/controls.md` (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`). Regenerate both if your changes move them.

## Goal, in this order (commit after the first passing step, amend after each)
1. The Labs' panel test: each key, the greyed states with their reasons, gone after level 3 or once researched, X refunding.
2. The pips and a test: an empty researched chopper shows 0 of 8; with 6 Peacekeepers aboard, 6 of 8; an unresearched one 0 of 4.
3. The queued throw and a test: Shift+left-click in the Sonic Grenade's targeting queues `ThrowGrenade` behind a move; a plain click throws at once.
4. Greyed R and a test.
5. The generated files, if anything changed them; then `docs/playtest/` if a guide lists the panels' keys (grep `Propulsion Labs\|Sonic Grenade` there).

## Checks, once each at the end
- the new tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M11-Q** (tests for four confirmed behaviours): `crates/sim/tests/carrier.rs`, `talon.rs`, `air/edge.rs`, `campus_research/`, `crates/sim/src/sim/holding/service/tests.rs`, `crates/sim/src/service_aboard.rs`, two comment lines of `crates/sim/src/tech_effects.rs`, and the generated `docs/playtest/placeholders.md`.
- **M11-S2** (the Sonic Grenade's rearm at a Vault, being merged): `crates/sim/src/network/services.rs`, `crates/sim/src/sonic_grenade.rs`, the ability defs, `crates/sim/tests/sonic_grenade/`, `docs/architecture/combat.md` and `object-model-holding.md`. Its rearm progress is `Held::service.grenade` (a `Progress`); a held Grenadier carries its grenade again when `sonic_grenade::carries` says so. The client shows none of it yet; leave that out of this phase.
Keep out of their files. `docs/playtest/placeholders.md` is generated: regenerate it if your marks change, never edit it by hand.

## Commit
One commit, `M11-C: the Propulsion Labs' panel, the chopper's eight pips, the Sonic Grenade's queued throw and greyed R`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The sim** (`crates/sim/`), unless the client can't reach something it needs: then a minimal accessor, said in your report.
- **The design.** A gap goes in your report. The throw's command indicator is an open question (Q0260): leave the green placeholder as it is.
- **Goldens:** none may move.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the panel, the pips, the queued throw and greyed R: what changed, where;
- the tests (names), each with what it shows;
- anything found;
- the checks (each, green or not).
