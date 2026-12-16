# Task M18-PB1: point-blank up to the attacker's extent toward the target, so any target touching it takes MaxDamage

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master (the Range work merged). Seed your build cache from the worktree the Range work was gated in (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a832c8e3ef3721bd9/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/mechanics/damage_by_distance.md > Point-blank` (MaxDamage up to the attacker's own extent toward the target: from its centre to its Silhouette's edge along the line to the target; from there linear to MinDamage at the base Range, rounded down), `> The gap` (from the attacker's centre to the target's edge, as the hit is delivered); `factions/colonists/units/lancer.md` (its attack, 9 to 3 over Range 4; its Silhouette 48 by 32). Which line is the Director's call: **the line from the attacker's centre to the target's point nearest that centre** (`Shape::nearest_point`), so a hit is MaxDamage exactly when that point lies within the attacker's Silhouette (touching it or overlapping it).

## The map (line numbers about right)
- `crates/sim/src/combat/damage.rs` `falloff_damage` (about 97: it takes `point_blank`; its doc gives half the Silhouette's width);
- `crates/sim/src/combat/phases.rs` `Shooter::damage` (about 250: it passes `self.shape.half_width()` and `self.distance(t)`);
- `crates/sim/src/shape.rs`: `half_width` (about 69; used only there and in `tests/lancer.rs`), `nearest_point` (about 203), `distance_to`, `range_to`, `oriented`, `corners`;
- tests: `crates/sim/tests/lancer.rs` (`its_hit_falls_from_9_to_3_over_its_range`, about 128: a target touching its front takes 8 there today; `its_hit_is_9_up_to_half_its_width_from_its_centre`, about 146), `crates/sim/src/combat/phases/tests/damage_by_distance.rs` (a test def's falloff);
- docs: `docs/architecture/combat.md` and `docs/playtest/m7.md`, where they give point-blank as half the width (`grep -n 'half' ` there).

## Goal, in this order (amend your commit after each; stop at the end of goal 4)
1. **The extent**: `Shape::extent_toward(point) -> f32`, the distance from its centre to its edge along the line to `point`: for its rectangle along its axis, half its length straight ahead, half its width straight out of a side, `min(hx / |u . axis|, hy / |u . side|)` between (a zero term never divides); a point at its centre: its shorter half side (the distance there is 0, MaxDamage either way). `half_width` goes. `Shooter::damage` passes the extent toward `t`'s shape's point nearest the attacker's centre. A touching target counts whatever a float makes of it: `falloff_damage`'s comparison keeps a slack far below a su, as its rounding's `SLACK` does. Find whether the collision holds two units apart by a gap (`movement/collide`): if it does, say so in your report (a target the collision leaves touching the Lancer must take 9).
2. **Lib tests** beside `extent_toward`: an axis-aligned and a turned rectangle; straight ahead, straight out of a side, at 45 degrees, toward a corner; a point at its centre.
3. **The Lancer's tests** (the design's numbers): in a Lancer duel, a target touching its front takes 9 a hit before armor (8 against PointArmor 1); one touching its side takes 9 (set it so in a duel if the hull lets it, else compute it with `falloff_damage` and the extent as `its_hit_is_9...` does now; say which); at its Range, 3; straight ahead the falloff runs from 24 su (at 136 su, 9 less 6 x 112/232 is 6.10, rounded down to 6). Rename the two tests to say what they check now, and fix their docs.
4. **The goldens and the rest**: the full run (below). For each golden that moves (`colonists_lancer` is likely; any other): add a check you drop before committing, in `Shooter::damage`, printing the tick wherever the new damage differs from what half the shorter side gave; the golden's first such tick must fall at or before the tick its harness names, and after the checkpoint before it; then re-record it (`SC_BLESS=1`). A golden that moves without such a hit before it is a fault: report it, never re-record it. A game's end that moves: set its `VERSUS_END` as its doc says. The client's replays (`cargo test --workspace --test game replay`) as the goldens. Docs: `docs/architecture/combat.md` and `docs/playtest/m7.md` give the new point-blank.

## Checks, once each at the end
- the full run: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`;
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --test game playtest_docs`.

## Running beside you
**M15-TL1**'s merge (turret tests only) and, later, a phase on the base's back-off inside MinRange (`orders/engage.rs`, `orders/turret.rs`). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the point-blank measure, its tests and the goldens it moves.

## Commit
One commit, `M18-PB1: point-blank up to the attacker's extent toward the target`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Range**, **acquisition**, **leashes**, **the turret's lock**, **round infantry**, **the Lancer's stats**, **the client's code**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the extent (its signature, the slack, any gap the collision leaves); the tests (each, green or not); the goldens that moved (each, its first differing tick and the Lancer's hit before it); the checks (each, green or not); any gap.
