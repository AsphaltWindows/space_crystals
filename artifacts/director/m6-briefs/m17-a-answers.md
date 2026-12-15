# Task M17-A: two design answers at 16: a Drone's partial last load takes a full load's time; the attack-speed minimums as times

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one built at master's code and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4bf74e0fa45fe046/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- `systems/mechanics/gathering.md > Last load of a patch` and `> Interrupted mining`; `factions/colonists/units/drone.md > MiningDuration`: a Drone mining a patch with fewer crystals left than its CarryCapacity mines for a full load's time, set by its researches (none 32 frames, Plasma Drills 25, Compact Storage 40, both 32; the docs' frames are at 16), and takes what is left; the time per resource only sets a full load's length, never multiplied by a smaller amount. The GDO's Extraction Plate is unchanged.
- `systems/combat.md > AttackSpeed` (the Frames bullet, Minimums): Aim, Cooldown and Reload at least 1/32 s, FiringDuration at least 1/16 s, each rounded to whole frames at the current rate, halves up, never below 1 frame: at 16 every phase bottoms out at 1 frame (FiringDuration from 2) and the shortest cycle at 4; at 32, Firing 2 frames, the others 1, the cycle 5.
- `systems/mechanics/suicide_charge.md > Rules`: a charger put in stasis drops its charge, as built; nothing to change.

## The map
- **A Drone's load**: `LoadDef` (`crates/sim/src/defs/units/worker.rs` about 25 to 46: `carry_capacity`, `per_resource`, `ticks_for`: today a per-resource load's time follows the amount it takes); `crates/sim/src/economy/gathering.rs` (a per-resource load's time about 189 to 229, the carry with the researches' effects `effects.carry`, about 279 and 317; interrupted mining).
- **The minimums**: `crates/sim/src/combat/attack_speed.rs` (about 75 to 93: the phases' floors from `rules().tuning.combat.min_firing_ticks` and `min_phase_ticks`); the tunables in `crates/sim/src/tuning/combat.rs` (34: `secs(0.125)`, 38: `secs(0.0625)`). `secs` (`crates/sim/src/units.rs`) refuses at compile time a value that isn't a whole tick, so 1/32 s at 16 needs a helper of its own.

## Goal, in this order (amend the commit after each)
1. **A Drone's partial last load**: a per-resource load always takes a full load's time (the researched carry capacity times the time per resource), whatever it takes; interrupted mining counts from that time too. Tests: a patch with 3 left, a Drone with each of the four research states (32, 25, 40, 32 ticks at 16), returning with 3; any test that pinned the shorter last load moves, its doc saying why.
2. **The attack-speed minimums as times**: a `const fn` beside `secs` in `units.rs` giving seconds as ticks rounded halves up, at least one tick, its core taking the rate as a parameter so its tests check 16 and 32 (1/32 s: 1 and 1; 1/16 s: 1 and 2); the two tunables written through it (1/16 s FiringDuration, 1/32 s the others), their docs citing the design's location. Tests: at 16 every phase bottoms out at 1 tick and the cycle at 4 under a strong attack-speed effect; the tests that pinned FiringDuration's floor of 2 move, their docs saying why.
3. **The goldens**: run them; any that moves (an attack at its floor, a Drone's last load): find which and why, then re-record it (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`) with the cause in your report.
4. **Docs**: `docs/architecture/` where a worker's load time or the attack-speed floors are described (`grep -rln -E 'per_resource|min_firing|attack.speed' docs/architecture | head`).

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks);
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if the generated lists moved: `UPDATE_DOCS=1` and commit them).

## Running beside you
**M15-AP1** (limited-arc turrets' aim and pursuit: `combat/turret.rs`, the arc in `combat/phases.rs`, `orders/engage.rs`, the turret units' defs; it may move the goldens where a Lancer, a Laser Battery, a Demolisher or a Hand of Heaven attacks). **M17-S2**'s merge (the map format). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the gathering and attack-speed code, `units.rs`' new helper, their tests, any golden they move and the docs above.

## Commit
One commit, `M17-A: a Drone's last load takes a full load's time; the attack-speed minimums as times`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The rate itself** (it stays 16), **the GDO's Extraction Plate**, **the suicide charge's code**, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the Drone's load (the change, the tests, the tests moved); the minimums (the helper, the tunables, the tests moved); the goldens (moved or not, which, why); the docs; the checks (each, green or not); any gap.
