# Task CB1: the Shield Battery's cabin turns to cast

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Colonists' Shield Battery gets a **turning cabin**: its cast source turns at **180° a second** and must face a target before Overcharge or the Stasis Shield goes off. The spec is `systems/mechanics/energy_and_effects.md > Cast source (like a turret)` and `> Targeted unit cast` (Casting and the caster's orders), and `factions/colonists/units/shield_battery.md` (the Look's cabin bullet, `TurretAttributes - The cabin`, `Energy > Cast source`). Read those whole.

- **The cabin**: TurnAngle 360°, TurnRate 180° a second (a half-turn in 1 s). CastArc stays 360°, so the hull never turns to cast.
- **When the cast goes off**: once the cabin's forward line crosses the target's shape. This is the same line test units fire by; it is already in master (`Shape::ray_entry` in `shape.rs` ~314, `fires_along` in `combat/targeting.rs` ~174, `combat/turret.rs`). The cast range itself keeps its own measure (nearest point), as every cast range does. Energy is paid when the cast goes off, not when it is ordered.
- **Orders**: while the cabin turns, the battery keeps its orders and keeps driving, as a turret turns on the move. A cast out of range is still an order: it drives into range, the cabin turns, it casts, then stands. A new cast replaces an earlier cast order as the doc says; a Shift cast is a queued step.
- **The Regeneration Field** is passive and needs no facing.
- **Other casters are unchanged**: the Transporter, the Prayer-mobile and the Shrine aim at once (no turn rate), as today.
- **The client** draws the cabin turning (the placeholder; the sprite comes later from the Art Director).
- **Idle**: the design doesn't say what the cabin does with no cast to aim. Do what a weapon turret with no target does in the code, and mark it `Placeholder (not in the design: the cabin's idle facing)`.
- The method is yours. One way: give the Shield Battery a turret part with no attack, and let the cast gate wait for its line, as an attack's Aiming does.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the tests that touch casting and turrets as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0ffeb3c70f49d670/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none -E 'test(/shield_battery|overcharge|stasis|cast|turret|prayer|shrine|transporter/)' > target/cb1_base.txt 2>&1`

## The map
- **The def**: `crates/sim/src/defs/colonists/units/shield_battery.rs` (`turret: None`, its two spells, its def test); `TurretAttrs` in `defs/units`.
- **The cast gate**: `crates/sim/src/sim/cast_on.rs` (`within_cast_arc` ~68, whether a cast can go off now ~171–184, direction casts ~294), `sim/casts.rs` (`Sim::step_casts`, queued casts), `orders/cast_toward.rs`, `orders/registry.rs` (~457).
- **The turret**: `crates/sim/src/combat/turret.rs` (`TurretState`, `turret_facing`; turning towards the target's centre every tick), `combat.rs` (~319, the object's `turret`), `combat/targeting.rs` (`fires_along`). Any new state is hashed and saved like the turret's.
- **The casters**: `crate::overcharge`, `crate::stasis`; the Transporter in `defs/colonists/units/transporter.rs`, the Prayer-mobile in `defs/cults/units/prayer_mobile.rs`.
- **The client**: `crates/game/src/object_render/turret.rs` (turrets drawn on placeholder bodies), `kinds/colonists/shield_battery.rs`.
- **Tests**: `crates/sim/tests/` (`autotests = false`; programs in `crates/sim/Cargo.toml`); goldens in `sim_golden`: re-record one your change moves with `SC_BLESS=1`, check it green without, and check its scene checks still hold. The client's tests in `crates/game/tests/`.

## Your goals, in this order (one commit of your own, `CB1: the Shield Battery's cabin turns to cast`, amended after each)
1. **The base**: your first command's output.
2. **The cabin in the sim**, with its def test.
3. **Tests in the sim**, one each:
   - (a) **target behind**: Overcharge on an own unit directly behind a driving Shield Battery goes off about 1 s later, as the cabin's line reaches it, and the battery drives on the whole time;
   - (b) **target ahead**: a cast on a unit straight ahead goes off at once;
   - (c) the Energy is paid at the cast, not at the order;
   - (d) a Stasis Shield on an enemy beside it goes off once the cabin's line crosses the enemy's shape, before the line reaches its centre;
   - (e) out of range: it drives into range, casts once the cabin faces the target, then stands;
   - (f) the Regeneration Field works whichever way the cabin faces;
   - (g) a Transporter's and a Prayer-mobile's casts within their arc still go off at once.
4. **The client**: the cabin drawn turning, with a test (the cabin's drawn angle follows the sim's cabin facing, not the hull's).
5. **What moved**: re-stage the tests and goldens your change moves, keeping each claim.
6. **Docs**: `docs/architecture` where casting and the cast arc are described (grep `CastArc`).
7. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line;
   - `git diff HEAD~1 -- crates docs | grep '^+' | grep -nE '\bQ[0-9]{4}\b|\bslices? [A-Z][0-9]'` finds nothing.

## Running beside you
Other agents work on master in their own worktrees: RM1 (the Drone's, the Observer's and the Transporter's numbers and their diamond Silhouettes), DE1 (the Demolisher's numbers; the Lancer's and the Raptor's armour). The Director merges, and re-records a golden that both you and another merge move. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch**, not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each later goal. The message gives:
- how the cabin is built and where the cast waits for it;
- the tests added;
- what was re-staged;
- the goldens re-recorded.

If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**: other casters' behaviour, the Shield Battery's numbers, energy costs and spells' effects, weapons, the sprites and the render tool, the design, `artifacts/`, `art/`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 10 lines:
- the base;
- how the cabin is built, and where the cast waits for it;
- the measured turn (target behind) and the Energy timing;
- the tests added;
- what moved and the goldens;
- the checks.
