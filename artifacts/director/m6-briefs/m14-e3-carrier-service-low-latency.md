# Task M14-E3: Charge Accelerators, Hangar Fabricators and Low-Latency Control get their effects

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); read only the design sections named below, never a whole design file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a04938a4c55833e40/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
Three Colonists one-offs exist as techs without effects (`CHARGE_ACCELERATORS`, `HANGAR_FABRICATORS`, `LOW_LATENCY_CONTROL` in `crates/sim/src/defs/colonists/research.rs`); they get them here:
- **Charge Accelerators** (the Navigation Spire's): the Carrier charges a Talon aboard in **80 frames instead of 128** (5 s instead of 8). Carriers already on the map too; a charge under way keeps what it has done and continues at the new rate.
- **Hangar Fabricators** (the Navigation Spire's): the Carrier repairs a Talon aboard at **15 HP/s instead of 10**.
- **Low-Latency Control** (the Relay Array's): the Observer's, the Transporter's and the Drone's **ForwardAcceleration and OmniDirectionalAcceleration ×1.2**, their DragRatio and TurnRate unchanged, so their top speeds rise 20% (the Observer 7 to 8.4, the Transporter and the Drone 8 to 9.6). Units already on the map too; no other kind changes.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/colonists/structures/navigation_spire.md > Research`; `factions/colonists/units/carrier.md` (its placeholder stats: grep `Repair` and `Charg`); `factions/colonists/structures/relay_array.md > Research > Low-Latency Control`; the three units' movement stats (grep `Acceleration` in `factions/colonists/units/observer.md`, `transporter.md`, `drone.md`); research's shared rules in `core/tech_and_research.md` (grep `Shared`). The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0662-navigation-spire-carrier-one-offs.md`, `0663-relay-array-low-latency-control.md`.

## The map (on master)
- **Effects** are data (`Effect`, `crates/sim/src/defs/research.rs`), read where the stat is used (`crate::tech_effects`; `TechEffects::time(owner, kind, job)` reads `Effect::Work`). **The Director's choice of form: ratios**, so that a later change of the frame rate leaves them right:
  - Charge Accelerators and Hangar Fabricators as **`Effect::Work` on the Carrier**: a new `Job::Charge` (time × 5/8) and the Carrier's repairing aboard as `Job::Repair` (time × 2/3, so 10 HP/s becomes 15). New jobs go at `Job`'s end (same file). If `Job::Repair` read for the Carrier would change anything else it does, say so and give the service a job of its own.
  - Low-Latency Control as a new **`Effect::Acceleration { kinds, factor }`** at `Effect`'s end (× 6/5), with its arm in the ruleset's check (`crates/sim/src/ruleset/check.rs`, as `Effect::Thrusts` has one) and wherever else the compiler asks.
- **The Carrier's service:** `crates/sim/src/sim/holding/service.rs` (the repair, `Rate::Flat(def.repair_per_second)`; the charge, `held.charge.step(def.charge_frames)`); `crates/sim/src/service_aboard.rs` (`Charge::step`: its `Progress` steps by a rate, `RATIO_ONE` today. Stepping by the research's rate, 8/5, keeps a charge under way and continues it at the new rate: 128 frames at 8/5 are 80).
- **Movement:** `Object::movement_ref` (`crates/sim/src/augmentation/stats.rs`) gives a unit's movement numbers with its Augmentations' and buffs', and returns its kind's own on a fast path for a unit with neither. The drag model's top speed is `(omni + forward) / drag_ratio` (`crates/sim/src/defs/units/movement_attrs.rs`), so scaling both accelerations scales it. **Keep the fast path fast:** phase 5d runs it for every unit every tick; a unit whose owner has no acceleration effect for its kind must cost at most one cheap check more than today. Say in your report how you did it.
- **Tests to sit beside:** the Colonists' research tests, `crates/sim/tests/colonists_research/` (`one_offs.rs`: Power Cells, Wideband Sensors, Stasis Shield); the Carrier's service tests (`grep -rln -E 'charge_frames|Charged' crates/sim/tests | head`).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The effects** on the three techs, each with its doc comment naming its design location; the jobs and the new effect; the service and movement reading them.
2. **Sim tests** per the Verification:
   - With Charge Accelerators, a Talon aboard is Charged 80 ticks after its charge starts instead of 128; a Talon half charged when the research completes is Charged 40 ticks later (the rest at the new rate).
   - With Hangar Fabricators, a Talon at 40/100 HP aboard is full after 64 ticks instead of 96.
   - With Low-Latency Control, a Drone, an Observer and a Transporter cross a fixed distance about 20% faster (top speeds 9.6, 8.4 and 9.6), one made before the research too; the other player's, and another kind (a Carrier), unchanged.
3. **Goldens** (`cargo test -p sc_sim --test sim_golden`): none should move unless a computer player researches these. If any moves, prove why before you re-bless: with a throwaway edit emptying the three techs' effects, every golden must pass. Undo it by editing, then re-bless only the goldens that move (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), naming each one's cause.
4. **The computer player:** say whether it researches these three; don't change it.
5. **Docs:** `docs/architecture/` where research effects, the Carrier's service and drag movement are described (`grep -rln -E 'Effect::Work|service_aboard|movement_ref|Drag' docs/architecture`). Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist; fix the citation, never the test).

## Running beside you
- **M13-Lc**, finishing the Cults' Last Resort in the client (`crates/game/src/command_ui/`: the order's row, the Seeker's and the Sparrow's F, the Grease Pit's E, the panels' snapshot, the playtest docs) and `docs/architecture/`. If you both touch a docs file, keep to your own paragraphs.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M14-E3: Charge Accelerators, Hangar Fabricators and Low-Latency Control`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The other one-offs' effects** (Plasma Drills, Compact Storage, Field Catalysts: another phase), **Shield Generators**, **the panels**, **the computer player**, **the Carrier's capacity** (it stays at 6 Talons).
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the effects and where each is read; how the fast path stays fast;
- the tests (names), each with what it shows;
- the goldens re-blessed, with the proof (or none moved); the computer player;
- the docs; the checks (each, green or not).
