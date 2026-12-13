# Task M8-CA3: the Carrier's client: F Launch Talons, its targeting and feedback, the passenger pips, the rally on a Carrier, its look

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. **The Carrier's phases fill 140k in 68 to 100 calls: work in the order below and amend after each step that works.** Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: a build can take 15 minutes. Wait for it and don't edit meanwhile.** Start no timers or sleeps of your own.

## Your first command
Your worktree starts at origin/master (the Carrier, Launch Talons and the Star Portal's rally merged). Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6c91e97c57cfe5b3/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`factions/colonists/units/carrier.md`: its Placeholder stats' ObjectInterfaceState (the BasicCombatUnit panel without attack commands, plus F Launch Talons: then left-click; right-click or Escape cancels the targeting; right-click: Move, Follow on a unit); `> Launch Talons` (on an enemy, Attack; elsewhere, Attack-move; refused with the unavailable-command feedback when empty; Shift-queueable; every selected Carrier launches its own); `> Charging`'s Shown (the passenger pips, shown to the owner, give each Talon's health and its Charged mark); `> Rally into the Carrier`. Design change 0586's Verification (Production, Rally, Launch lines). `systems/controls/hud.md > Types` has no row for Launch Talons (the client's placeholder row in `command_ui/orders.rs`: an Attack's indicator and pointer).

## As built
- **The client kind**: `crates/game/src/kinds/colonists/carrier.rs` (label CA, the Observer's round look, `without_attacks`).
- **The panel**: the template's `hold()` (`command_ui/interface/templates/parts.rs`) gives every carrier F Unload All (a Supply Chopper's Unload All At, the Bastion's Eject All); `PanelCommand` (`command_ui/interface/commands.rs`, its `flow.rs`, `sim.rs`, `table.rs`, `names.rs`); its conditions and probes (`interface/conditions/`). The Supply Chopper's targeted Unload All At is the model for a targeted carrier command.
- **The sim**: `OrderKind::LaunchTalons(Target)` (an enemy object: Attack; else Attack-move), its gate `Sim::check_launch_talons` (refusals `LacksAbility`, `NothingInside`, `InStasis`), `SimEvent::TalonLaunched { unit, carrier }`, `OrderDropped` (a queued launch that comes up empty or at a target gone); `sc_sim::carry::hangar(def)` (whether a carrier is a Hangar carrier); `Sim::passengers(carrier)` (each a `Held` with its `Object`, longest aboard first); a Talon delivered aboard by the Star Portal has `Boarded` but never was on the map.
- **The pips**: `passenger_pips` and `HpBar::passengers` in `crates/game/src/combat_effects.rs` (places taken of capacity, to the owner).
- **The order row**: `command_ui/orders.rs`' `LaunchTalons` row.

## Goal, in this order (amend after each)
1. **F Launch Talons**: a Hangar carrier's F (in `hold()`, by `carry::hangar`, not by kind) is Launch Talons in place of Unload All; F then left-click on an enemy or the ground sends `LaunchTalons` to every selected Carrier (Shift queues); right-click or Escape cancels the targeting; an empty Carrier's refusal shows the unavailable-command feedback (as the client shows other refusals). The Supply Chopper's and the Bastion's F unchanged. The kind's module docs updated.
2. **The pips**: a Hangar carrier's pips each show their Talon's health (e.g. a fill or a colour by its HP fraction), longest aboard first, to the owner only. Placeholder looks, said so in the comments as the code base does.
3. **The Star Portal's W and the right-click on a Carrier**: the Star Portal's W trains the Carrier, greyed with its reason (Requires a Navigation Spire) until one stands, as other unmet unit prerequisites are; a Talon's right-click on an own Carrier is Enter (it flies there and boards; full, it follows), another unit's is its usual right-click on it (Follow). Likely as built: check with tests, change only what is wrong.
4. **The rally on a Carrier**: a Star Portal's rally set on an own Carrier (right-click with the portal selected, as on any own object) shows its marker on the Carrier; a `Boarded` for a Talon that was never on the map plays without a panic (no entity of its own to animate). `TalonLaunched` and `ThrownOut`: the Talon appearing is enough unless an existing effect fits.
5. **Its look**: a placeholder of its own, bigger than the Observer's (its silhouette is 112 su), e.g. another `UnitShape` or the Round one at its size; the Shield Regeneration Aura's ring if the client draws the Battery's (it may come for free once the def has its aura: M8-CA2).
6. **Docs**: `docs/playtest/controls.md` and the panel snapshot regenerated as their tests say.
7. **The Charged mark** on each pip: this needs M8-CA2 (`held.charge.is_charged()` on what `Sim::passengers` returns), not merged yet. When the Director's message gives you its merged commit, `git cherry-pick` it and add the mark (placeholder look) with a test. If the rest is done and checked before that message comes, report without it.

**Tests** (the client's test harness and helpers, as the Psion's and the Transport's client tests do):
- the Carrier's panel (F Launch Talons, no attack commands), the Supply Chopper's and the Bastion's F unchanged;
- F then a click on an enemy gives `LaunchTalons(Object)`, on the ground `LaunchTalons(Point)`, Shift queues, right-click and Escape cancel;
- two Carriers selected both get it;
- the empty Carrier's feedback;
- the pips' count and health (and the Charged mark, step 7);
- the Star Portal's W greyed without a Navigation Spire and ready with one;
- a Talon's right-click on an own Carrier gives Enter, a Lancer's (or another unit's) its usual right-click;
- the rally marker on a Carrier;
- a delivered Talon's `Boarded` with no entity.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-CA2b** (the service aboard, in the sim: `carry`, `sim/holding/`, `service_aboard.rs`, the Carrier's def, `network.rs`' `Held`). Keep out of the sim but for a read you need; if you need a sim change, say so in your report instead.

## Commit
One commit, `M8-CA3: the Carrier's client (F Launch Talons, its targeting and feedback, the passenger pips, the rally on a Carrier, its look)`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the sim** (M8-CA2b's), **the goldens**, the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: F Launch Talons (where, how the targeting and the feedback work); the pips; the rally and the events; the look and the aura's ring; each test (green, or what it found); the Charged mark (done, or left); design gaps; the checks (each, green or not). Then **Handoff**, at most 2 lines, for M8-CA4 (the QA scenes: what to shoot and how to set each up).
