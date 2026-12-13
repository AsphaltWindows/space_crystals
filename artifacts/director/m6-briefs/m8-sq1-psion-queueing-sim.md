# Task M8-SQ1: the Psion's four casts are Shift-queueable: the sim's order steps; Preserve clears the orders (design changes 0581, 0582)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` whole (grep it), the plans or other briefs. Keep tool output short; read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); the map below names the places. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). Start no timers or sleeps of your own. **Compile after each step; amend your commit after each step that compiles.** If the context message comes before the tests have run, hand off with everything written and compiling.

## Your first command
Your worktree starts at origin/master (M8-SB, the Shield Battery's passive field, merged: it touched `command.rs`, `stasis.rs` and the gate before you). Seed your build cache from an idle one and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a8979e70ecdc3bee6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite, never quote)
- `systems/mechanics/energy_and_effects.md > Queueing`: a queued cast is used when its turn comes if it can be, else dropped with the refusal feedback.
- `systems/mechanics/ability_cooldowns.md` (lines on when it starts and on a Shift-queued step): a queued step is used at its turn if the cooldown is ready, else dropped with the refusal feedback; a cast refused or dropped starts no cooldown.
- `systems/mechanics/anchored_teleport.md > Stage 2: teleport` ("Both stages are Shift-queueable"): Shift + launch + a point adds a launch step (at its turn: launched if the cooldown is ready, else dropped); **stage 2 can be pressed, with or without Shift, only while a projectile is in flight** (a merely queued launch doesn't make it available); a queued teleport step teleports at its turn if the projectile still flies, else it is dropped.
- `systems/mechanics/disable.md > Rules` ("Shift-queueable"): Shift + Disable + a click adds a Disable step: at its turn it is cast (approaching first if out of range) if the target is still valid and the cooldown ready.
- `factions/colonists/units/psion.md > Preserve` ("Shift-queueable"): a Preserve step used at its turn (cooldown ready, else dropped); **when a queued Preserve goes off, every order queued behind it is dropped**: the Psion is idle when its stasis ends.
- **Design change 0582** (`factions/colonists/units/psion.md > Preserve`; `systems/mechanics/stasis.md > Rules`, Orders): **Preserve pressed without Shift also clears the Psion's orders** (its current order and queue), so Preserve always leaves it idle when its stasis ends; orders given to it during its Preserve stasis are held and carried out after, as in any stasis (a designer reading); a Stasis Shield cast on a Psion keeps the general rule (its orders resume).

## The map (as built: the four casts aren't queueable)
- **Orders:** `crates/sim/src/orders/registry.rs` (`OrderKind`, a macro with a tag per kind: `CastOn { spell, target }` tag 51, `CastToward { ability, at }` tag 52; take the next free tags); `crates/sim/src/orders.rs` (~147-155: a targeted unit cast as a queue step); `orders/cast_on.rs` (~28-39: a Shift-queued `CastOn` of a cast that may not be queued refused, `Reject::NotQueueable`).
- **Commands:** `crates/sim/src/command.rs`: `Command::Order { …, queue }` (~24-30: with Shift appended, without replacing) and `Command::Ability { units, ability }` (~33-37: not an order: Shift means nothing); `enum Ability` (~152; the docs of `CastSelf`, `PhaseAnchor`, `PhaseShift` at ~206-221 say "not queueable").
- **The casts:** `crates/sim/src/sim/anchor.rs` (`check_anchor` ~67, `launch_anchor` ~85, `check_shift` ~110, `phase_shift` ~125) and `crates/sim/src/anchor.rs` (its module doc ~25: "Not queueable"); `crates/sim/src/sim/cast_self.rs` (`cast_self` ~77); `crates/sim/src/sim/cast_on.rs` (the `CastOn` order: ~113, ~170, ~252); `crates/sim/src/sim/modes.rs` (`use_ability` ~68); the gate (`crates/sim/src/sim/gate/orders.rs`); the cooldowns (`crate::ability_cooldown`); the Psion's def (`crates/sim/src/defs/colonists/units/psion.rs`: its Disable has `queueable: false`).

## Goal
1. **The Disable:** `queueable: true` in the Psion's def; the existing `CastOn` step: at its turn, cast if the target is still valid and the cooldown ready (approaching first, as built); a cooldown not ready at its turn drops it with the refusal (`Reject::CoolingDown`, the usual `OrderDropped`), starting nothing.
2. **The Phase Anchor:** a new order step carrying the point: with Shift (`Command::Order`, `queue`), appended; at its turn, launched from where the Psion stands then (the max distance measured from there, as built) if the cooldown is ready, else dropped with the refusal. Without Shift, the press stays the ability it is (at once, the orders kept).
3. **The Phase Shift:** a new order step: accepted with Shift **only while the Psion's projectile flies** (refused otherwise, `Reject::NoAnchor`, as the press without Shift is); at its turn, the teleport if the projectile still flies, else dropped (`NoAnchor`).
4. **Preserve:** a new order step (the self-cast's): at its turn, the stasis if the cooldown is ready (else dropped); **when it goes off, every order queued behind it is dropped** (the usual feedback for each, or one: see how the queue's clearing reports drops elsewhere and follow it); the Psion is idle when its stasis ends. **Without Shift (0582)**, the press, still at once, also clears the Psion's current order and queue; orders given during its stasis are held and run after it (as built for any stasis); a Stasis Shield on a Psion leaves its orders to resume (the general rule, unchanged).
5. **Plumbing:** the new kinds hashed, saved and loaded as every order is; the behaviours' and the queue's rules for a step that doesn't move (it runs where the unit stands when its turn comes; look at how `CastOn` and `VehicleDeploy` steps start); the gate's checks; `Reject::NotQueueable` kept for any other cast that isn't queueable (no unit has one now).
6. **Docs:** the module and variant docs that say "not queueable" (`anchor.rs`, `command.rs`' `Ability` variants, `orders/cast_on.rs`), `docs/architecture` where the casts or the queue are described (grep "queueable", "Phase Anchor", "Preserve"). Cite locations only.

## Tests
Beside the casts' own (`crates/sim/src/sim/anchor*`, `cast_self*`, `disable*` tests, or `crates/sim/tests`):
- Move to A, then a Shift-queued Disable on a tank beyond A: the Psion walks to A, approaches and disables it; its cooldown not ready at its turn: dropped with `CoolingDown`, no cooldown started;
- Move to a point, then a Shift-queued Phase Anchor: it launches on arrival (from there); cooling down at its turn: dropped;
- a Shift-queued Phase Shift refused while no projectile flies (a merely queued launch included); accepted while one flies, it teleports at its turn; the projectile landed before its turn: dropped;
- Move A, Shift Preserve, Shift Move B: at A it enters stasis, Move B is dropped, the Psion idle when the stasis ends;
- without Shift, each press behaves as before (at once, the orders kept for the Phase Anchor and the Phase Shift; the Disable replacing the queue); **Preserve without Shift (0582)**: a Psion walking across the map, D mid-walk: idle when its stasis ends; a Move given during the stasis carried out when it ends; a Stasis Shield on a walking Psion: it walks on afterwards;
- save and load with each new step in a queue: the state hash unchanged.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move: no golden queues a Psion cast); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test -p space_crystals data::`. The client must still build and its tests pass (it sends none of the new orders yet: M8-SQ2 will).

## Running beside you
- **The Map Editor's leaving dialog** (M9-E1b: the client's `crates/game/src/front_end*`, `editor*`, `lib.rs`). Keep out of those.

## After you
- **M8-SQ3** (design change 0583: every unit ability is queueable unless its doc says not) will make the other units' casts queueable (the Prayer-mobile's Inspire and Suppress, the Disciple's Shroud, the Battery's Overcharge and Stasis Shield), and **M8-SQ2** the client. Build the new steps so they can take another unit's cast later (one self-cast step for any `CastSelf`-like press, not a Preserve-only one; the turn's check of the cooldown or the energy in one place), but implement and test only the Psion's.

## Commit
One commit, `M8-SQ1: the Psion's four casts are Shift-queueable; Preserve clears the orders (0581, 0582)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The client** (M8-SQ2: the buttons sending the queued forms), **the looks**, **the AI**.
- **The design:** don't change its rules; a gap goes in your report.
- **Goldens:** re-bless none.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the new order kinds (tags) and how each runs at its turn; the gate's Shift path (Phase Shift's check); Preserve's drop; the cooldown at a turn; the tests and checks; anything left. Then **Handoff**, at most 5 lines, for M8-SQ2 (the commands the client must send with Shift, and the drops' rejects it must name) and MQ8a (invariants).
