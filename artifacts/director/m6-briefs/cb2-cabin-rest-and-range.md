# Task CB2: the cabin returns to the front; a target leaving range makes the cast an order

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
Two rules for a cast source with a turn rate. So far that is only the Colonists Shield Battery's cabin, which turns at 180° a second before Overcharge or the Stasis Shield goes off. The design settled both rules against the build's two placeholders. The spec is `systems/mechanics/energy_and_effects.md > Cast source (like a turret)` (A cast source with a turn rate: its sub-bullets) and `> Targeted unit cast` (Casting and the caster's orders: Castable without changing its movement), and `factions/colonists/units/shield_battery.md > TurretAttributes - The cabin`. Read those whole.

1. **At rest**: with no cast left to aim, the cast source **turns back to face the caster's front** at its turn rate. Weapon turrets are unchanged: they keep their last facing.
2. **The target leaves the cast range while the source is still turning**, whether the battery or the target moved. The pending cast **becomes a cast order**, as an out-of-range cast is. It **replaces the caster's orders**, which are dropped, not resumed. The caster drives until the target is back in range, the source finishes turning, the cast goes off, and the caster **stands**.

- **Unchanged**: a cast whose target stays in range still goes off on the move, and the caster keeps its orders. A new cast still replaces an earlier cast order. A Shift cast is still a queued step.
- **Both rules replace placeholders** in `crates/sim/src/cast_source.rs` (its module docs, ~11 and ~16): the idle facing held, and the pending cast dropped with `OrderDropped`. Remove those two Placeholder marks with the behaviour.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the tests that touch the cabin and casting as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af4eda9de66a95af0/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none -E 'test(/shield_battery|cast_source|cabin|overcharge|stasis|cast/)' > target/cb2_base.txt 2>&1`

## The map
- **The cast source**: `crates/sim/src/cast_source.rs` (`CastSource`, its `pending` cast, the facing it turns; module docs) and `cast_source/tests.rs`.
- **Where the cast waits**: `crates/sim/src/sim/cast_on.rs` (`Sim::step_cast_sources`, right after phase 5a; `Sim::casts_at_once`, `Sim::cast_at_once`); the cast order in `crates/sim/src/orders/cast_on.rs` (its approach, then standing until the source faces).
- **The turn**: `crates/sim/src/combat/turret.rs` (`turn`, shared by weapon turrets and the cabin).
- **Tests**: `crates/sim/tests/shield_battery/cabin.rs` (the cabin's scenes); `crates/sim/tests/` has `autotests = false` (programs in `crates/sim/Cargo.toml`). The golden `colonists_shield_battery` in `sim_golden`: re-record it if it moves (`SC_BLESS=1`), check it green without, and check its scene checks still hold. The client draws the cabin from the sim's facing (`crates/game/tests/client/visuals/kinds.rs`).

## Your goals, in this order (one commit of your own, `CB2: the cabin returns to the front; a target leaving range makes the cast an order`, amended after each)
1. **The base**: your first command's output.
2. **At rest**, with tests:
   - (a) after an Overcharge on a unit behind it, the cabin swings back to face the hull's front at 180°/s (about 1 s for a half-turn);
   - (b) a weapon turret with no target still keeps its last facing.
3. **The target leaving range**, with tests:
   - (a) a Shield Battery ordered to move away from an own unit at the edge of the cast range is given, at once, a cast on that unit while the cabin faces away. The unit drops out of range before the cabin faces it. The battery abandons its move, drives back into range, casts and stands;
   - (b) the same with the target moving out of range while the battery stands;
   - (c) a cast whose target stays in range still goes off on the move, and the move order is kept.
4. **What moved**: re-stage the tests and goldens your change moves, keeping each claim.
5. **Docs**: `docs/architecture/combat.md` where the cabin and the cast source are described; the module docs of `cast_source.rs`.
6. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line;
   - `git diff HEAD~1 -- crates docs | grep '^+' | grep -nE '\bQ[0-9]{4}\b|\bslices? [A-Z][0-9]'` finds nothing.

## Running beside you
Other agents work on master in their own worktrees: TP2 (the tracked vehicles' tight-spot check: the corner choice, the route search and the creep), CH1 (the Supply Chopper's numbers, weighted cargo, landing and the free Chopper at the cap). The Director merges, and re-records a golden that both you and another merge move. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch**, not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after goal 3 and each later goal. The message gives:
- the two rules and where they live;
- the tests added;
- what was re-staged;
- the goldens re-recorded.

If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**: weapon turrets' behaviour, other casters, the Shield Battery's numbers, spells' effects, the sprites, the design, `artifacts/`, `art/`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 8 lines:
- the base;
- the two rules and where they live;
- the measured return to the front;
- the tests added;
- what moved and the goldens;
- the checks.
