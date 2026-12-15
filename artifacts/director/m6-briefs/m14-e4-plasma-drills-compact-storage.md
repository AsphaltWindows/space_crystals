# Task M14-E4: Plasma Drills and Compact Storage; the Drone's mining time per resource

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always SEED target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
Two Colonists one-offs exist as techs without effects (`PLASMA_DRILLS`, `COMPACT_STORAGE` in `crates/sim/src/defs/colonists/research.rs`); they get them here, with a change to how the Drone mines:
- **The Drone's MiningDuration becomes a time per resource mined:** 4 frames each, so a load of 8 still takes 32. A load's time is its size × the time per resource, **rounded up to whole frames**. A smaller load at a nearly empty patch takes less in proportion (3 in 12 frames). This changes existing play for those smaller loads only.
- **Plasma Drills** (the Fusion Core's): the time per resource **3.125** frames: a load of 8 in 25, of 10 in 32 (31.25 rounded up), of 3 in 10.
- **Compact Storage** (the Structural Analyzer's): the Drone carries **10 per load instead of 8**, for every resource type it carries (Space Crystals today): 10 in 40 frames alone, in 32 with Plasma Drills. Neither requires the other.
- **A load being mined when either completes keeps its size and time**; the change applies from the next load.
- **Only the Drone's mining:** other workers (the Cults' Recruit, the Syndicate's Agent and its Supplies) keep their fixed times per load. **Field Catalysts** (the Exophysics Engine's) stays without effect: refineries don't exist yet.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/colonists/units/drone.md > Gathering` (CarryCapacity, MiningDuration and its table; `### Patch Occupancy (one Drone per patch)`); `factions/colonists/structures/fusion_core.md > Research > Plasma Drills`; `factions/colonists/structures/structural_analyzer.md > Research > Compact Storage`. The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0658-colonists-economic-one-offs.md` (ignore its Field Catalysts line).

## The map (on master)
- **The Drone's load:** `WorkerDef { crystals: LoadDef { carry_capacity: 8, pick_up_ticks: 32, .. } }` in `crates/sim/src/defs/colonists/units/drone.rs`; `LoadDef` in `crates/sim/src/defs/units/worker.rs` is shared with the Recruit and the Agent, so the per-resource rule must be the Drone's alone (a field of its load, say).
- **The mining:** `crates/sim/src/economy/gathering.rs`: `GatherPhase::Mining { done }` counts ticks to `def.crystals.pick_up_ticks`, then `mined.push((id, source, carry_capacity))`, and the amount is taken from the patch later in the same file; the Agent's Supplies take the `either` path. One Drone mines a patch at a time, so a load's size (the carry or what the patch has left, the smaller) and its time are known when its mining starts: fix both then, held in the mining phase, so a research completing mid-load changes nothing until the next. The phase is saved: the save tests tell you if the format moved.
- **Effects** are data (`Effect`, `crates/sim/src/defs/research.rs`), read where the stat is used (`crate::tech_effects`; `TechEffects::time(owner, kind, job)` reads `Effect::Work`). **The Director's choice of form: ratios**, so that a later change of the frame rate leaves them right:
  - Plasma Drills as **`Effect::Work` on the Drone** with a new `Job::Mine` (time × 25/32: 4 frames to 3.125), at `Job`'s end (same file).
  - Compact Storage as a new **`Effect::Carry { kinds, extra }`** at `Effect`'s end (+2), with its arm in the ruleset's check (`crates/sim/src/ruleset/check.rs`, as `Effect::Thrusts` has one) and wherever else the compiler asks.
- **Exact arithmetic:** a load's ticks are the amount × the def's time per resource (32 / 8) × the research's ratio, rounded up, in integers or the `Ratio` type, never floats (the sim is deterministic): 10 × 4 × 25/32 = 31.25, so 32.
- **Tests to sit beside:** the Colonists' research tests, `crates/sim/tests/colonists_research/` (`one_offs.rs`); the gathering tests (`grep -rln -E 'MiningDuration|pick_up_ticks|ResourcesDelivered' crates/sim/tests | head`).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The per-resource mining** for the Drone (its load's size and time fixed when its mining starts); the other workers' unchanged.
2. **The effects** on the two techs, each with its doc comment naming its design location.
3. **Sim tests** per the Verification:
   - A Drone mines a load of 8 in 32 ticks; after Plasma Drills in 25; after Compact Storage alone a load of 10 in 40; with both, 10 in 32. Each trip delivers its load's size.
   - A load being mined when a research completes keeps its size and time; the next load takes the new ones.
   - At a patch with 3 left, a load of 3 in 12 ticks (10 with Plasma Drills).
   - The other player's Drones unchanged; a Recruit's and an Agent's loads unchanged.
4. **Goldens** (`cargo test -p sc_sim --test sim_golden`): games where a Drone mines a patch down to its last few may move (the smaller load's shorter time), and any where a computer player researches these. Prove what moves before you re-bless: with a throwaway edit restoring the fixed time per load and emptying the two techs' effects, every golden must pass. Undo it by editing, then re-bless only the goldens that move (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), naming each one's cause. A replay or save test that moves: fix it the same way, naming the cause.
5. **The computer player:** say whether it researches these two; don't change it.
6. **Docs:** `docs/architecture/` where gathering and research effects are described (`grep -rln -E 'gathering|GatherPhase|Effect::Work' docs/architecture`). Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist; fix the citation, never the test).

## Running beside you
RUNNING

## Commit
One commit, `M14-E4: Plasma Drills and Compact Storage; the Drone's mining time per resource`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Field Catalysts**, **refineries**, **the other one-offs' effects**, **the panels**, **the computer player**, **other workers' gathering**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the per-resource mining (where the load's size and time are fixed); the effects and where each is read;
- the tests (names), each with what it shows;
- the goldens re-blessed, with the proof (or none moved), and any replay or save test; the computer player;
- the docs; the checks (each, green or not).
