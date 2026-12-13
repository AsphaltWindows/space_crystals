# Task M8-SQ2a: the client sends every queueable cast's Shift form (design changes 0581, 0583)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. **The command panel's code is long and heavily documented, and agents on it have run out of context reading: keep yours tight.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); the map below names the places. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling.

## Your first command
Your worktree starts at origin/master (M8-SQ1 merged: the Psion's queued steps). Bring in M8-SQ3 (the other casts' queued steps, its gate running) unless master has it by now, seed your build cache from an idle one, and build, in the background:
`(git log --format=%s -40 | grep -q '^M8-SQ3:' || git cherry-pick b56de4f8) && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1fe9c9d8fe2e0970/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite, never quote)
- `systems/mechanics/energy_and_effects.md > Queueing`: every unit ability Shift-queueable unless its doc says not; Shift on one that isn't (mode switches and drain toggles: Weapon Conversion, Riot Shield, Sludge, Cover; the Laser Battery's Amplify) uses it at once, the queue untouched; buildings have no queue: Shift changes nothing. Its "One press, one caster" line (casters aren't Groupable; each press casts from one caster; `systems/controls/selection.md > No smart-casting`).
- The Psion: `factions/colonists/units/psion.md > Preserve` (Shift-queueable), `systems/mechanics/anchored_teleport.md > Stage 2: teleport` (both stages queueable; stage 2 pressable, with or without Shift, only while a projectile flies: a merely queued launch doesn't make it available), `systems/mechanics/disable.md > Rules`.

## The sim's commands (merged or in your first command)
- **The Psion** (M8-SQ1): with Shift, `Command::Order { units, kind, queue: true }` with `OrderKind::CastSelf { spell }` (D, Preserve), `OrderKind::PhaseAnchor { at }` (F and a click), `OrderKind::PhaseShift` (F while its projectile flies; the gate refuses `Reject::NoAnchor` otherwise), `OrderKind::CastOn { spell: Disable, target }` (**already queued by the client**: it reads `OnUnitDef::queueable`). Without Shift, as built (`Command::Ability` for Phase Anchor, Phase Shift and Preserve).
- **The Prayer-mobile** (M8-SQ3): with Shift, `Command::Order { units, kind: OrderKind::CastToward { ability, at }, queue: true }`: Suppress (F and a click) at the clicked point, Inspire (R, instant) at the caster's own position; the sim gives it to the first operational caster in `units` only. Without Shift, `Command::Cast` as built.
- **The Disciple:** Shroud (R) with Shift: `Command::Order { kind: OrderKind::Shroud, queue: true }` (the gate no longer judges a queued one's energy at the press). Check what the client sends today.
- **The Shield Battery:** Overcharge and Stasis Shield are `CastOn` with `queueable: true`: queued by the client already (check).

## The client (as built)
- Shift is read once: `crates/game/src/command_ui/systems.rs` ~203 (`queue: actions.held(InputAction::Queue)`); orders go out through `systems/outbox.rs`' `give(player, units, kind, queue)` (~32); abilities as `Command::Ability` "at once: an ability isn't queued" (~102-121); casts as `Command::Cast` (~275-289).
- The panel's rows: `interface/commands/table.rs` (a row's `.queues()` ~94; `on_unit_queueable` ~341 for unit casts; the self-cast's label ~360); a pending click queues only when `flow.rs`' `queues()` (~89) says so (M8-6a1); `interface/commands/sim.rs` (a `PanelCommand` to its `SpellKey`); `interface/conditions.rs` ~535 (F becomes `PanelCommand::PhaseShift` while the anchor flies); `interface/templates/parts.rs` ~157-167 (the Psion's F and D).
- `docs/architecture/client-architecture-command-ui.md` has a "Placeholder (Q0252)" note on Shift for casts that weren't queueable: Q0252 is answered (0581, 0583).

## Goal
1. **Shift sends the queued form** for the Psion's Preserve, Phase Anchor and Phase Shift, the Prayer-mobile's Inspire and Suppress and the Disciple's Shroud, as listed above, to the one caster the press casts from (as built for the press without Shift); without Shift, nothing changes.
2. **The rest as built, confirmed by tests:** the Disable and the Battery's casts queue; Shift on Convert, Riot Shield, Sludge, Cover or Amplify uses them at once, the queue untouched; a building's cast with Shift as without.
3. **Phase Shift's button with Shift**: available only while the projectile flies (as without Shift); a merely queued launch doesn't make F become Phase Shift.
4. **Docs:** `client-architecture-command-ui.md` (the Q0252 placeholder replaced by the rule, with the locations of the code), `docs/playtest/controls.md` if its Shift notes change (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`; revert `docs/playtest/placeholders.md` if it changes).

## Tests
Beside the command tests (`crates/game/tests/commands/`, modules of `--test game`, e.g. `commands::psion_ui`) and the panel's own: for each cast in goal 1, Shift and the press (and its click where it has one) send the queued `Command::Order` for one caster, the order shown queued after the unit's Move (its queue in the sim); without Shift, as before; goal 2's confirmations (one test each kind); goal 3.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals --test game playtest_docs`.

## Running beside you
- **M9-Qd** (the Map Editor opened from the menu: `crates/game/src/editor*`, `front_end*`, `crates/game/tests/front_end/`). Keep out of those.
- **After you, M8-SQ2b**: naming a dropped step's reason in the feedback (`command_ui/feedback.rs`' `dropped_text`) and the queued steps' looks (`command_ui/orders.rs`' `ROWS`). Not yours.

## Commit
One commit, `M8-SQ2a: the client sends every queueable cast's Shift form: Preserve, Phase Anchor, Phase Shift, Inspire, Suppress, Shroud (0581, 0583)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The sim** (its commands are done), **the feedback texts and the queued steps' looks** (M8-SQ2b), **the AI**.
- **The design:** don't change its rules or texts; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: how Shift reaches each cast's command (the rows, the click flow, the outbox); the one-caster rule; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M8-SQ2b (where a queued step's order is shown, which drops can arrive for each kind) and M8-7 (what the Director's shots should show).
