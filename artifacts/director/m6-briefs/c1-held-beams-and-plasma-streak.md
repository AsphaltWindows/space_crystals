# Task C1: held beams and the plasma streak, in the client (for the Lancer, the Demolisher and the Plasma Turret)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **This is a client phase** (`crates/game` only): two new ways to draw a shot, for units and a structure that come in later phases. **Your budget is 45 tool calls, a hard limit.**

## The design
- **The Lancer:** `factions/colonists/units/lancer.md`, its AttackAttributes' AttackType line: a beam held on the target while it attacks.
- **The Demolisher:** `factions/colonists/units/demolisher.md`, its AttackAttributes' AttackType line: drawn as a constant line to its target while it attacks, as the Syndicate Laser Battery's beam.
- **The Plasma Turret:** `factions/colonists/structures/plasma_turret.md`, its AttackType line: a short, beam-like streak of plasma to the target.
- **The model:** the Laser Battery's constant beam, `factions/syndicate/units/laser_battery.md > Attack: constant beam with surges`.
- Each is a FullyConnected attack: instant, its damage at the end of Firing (`systems/combat.md > FullyConnected`). The looks are placeholders.

## As built
- **How shots are drawn:** `crates/game/src/combat_effects.rs` (`ShotStyle`, `ShotStyle::of`, the tracers from `SimEvent::Attacked`) and `ClientKind::shot` (`crates/game/src/kinds.rs`).
- **The Laser Battery's held beam:** `crates/game/src/combat_effects/beams.rs` (`HeldBeams`, `beams`). It holds a beam only for surge attacks (`surge::of_kind`) and the relay (`relay::armed`). Its module doc's first lines are garbled (a sentence repeated in the middle of another): rewrite them.
- **What the sim tells the client:** an attacker's `AttackPhase` and target (grep `attack_phase` or `AttackState` in `crates/sim/src/combat.rs` and how `beams.rs` reads them).
- **Client tests:** the existing tests in `beams.rs` (`TestSim`) and `crates/game/tests/`.

## Goal
1. **A held beam** (a new `ShotStyle` or a flag on it): for a kind with it, a line from the shooter to its target from the end of its aim and for as long as it keeps attacking that target (through Firing, Cooldown and Reload), gone when it stops, changes target, or the target dies or leaves the viewer's sight. Each hit (its `SimEvent::Attacked`) flashes along the line, as a Laser Battery's surges do. In the shooter's colour (not the Syndicate's red); a placeholder look.
2. **A plasma streak** (a new `ShotStyle`): for each shot, a short, bright segment travelling from the shooter to the target within the shot's few frames, not a line held between them. A placeholder look.
3. **Both** show only over the viewer's Visible tiles, as every shot does (`super::visible_spans`).
4. **No kind uses them yet:** the Lancer, the Demolisher and the Plasma Turret set their `shot` in their own phases. Make the choice depend on the style (for example `ShotStyle::of` and a function of the style), so tests can drive each style with a stand-in shooter of an existing kind.

## Tests
- The held beam: drawn from the aim's end, kept through a whole cycle on one target, gone on a new target, on the target's death, on Stop, and outside the viewer's sight; a flash on each hit.
- The streak: drawn for a shot, gone after it; never a held line.
- The Laser Battery's beam and every other style draw as before (the existing tests pass unchanged).

## Checks
- **While you work:** `cargo test -p space_crystals --lib -- combat_effects` and `cargo test --workspace --test game`.
- **At the end, once each** (start them by about 32 of your calls; `cargo build` passing is not a check):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Running beside you
- **The entity phases** add kinds: `crates/game/src/kinds.rs`, `kinds/colonists/*`, the panels (`command_ui/interface/templates/`). Don't edit those, beyond a doc line on `ClientKind::shot` if it needs one.
- **A sim mechanic** runs in `crates/sim`. Don't edit the sim.

## Commits
- **One commit:** `C1: held beams and the plasma streak (client)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the held beam's first test is green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **Kinds:** don't give any existing kind the new styles.
- **The sim:** no change.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 6 lines: the held beam (its style or flag, when it shows and goes); the streak; how a later phase turns each on for its kind; the tests; the checks; anything left.
