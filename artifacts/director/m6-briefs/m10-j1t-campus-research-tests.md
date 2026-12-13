# Task M10-J1t: the Career Campus's research with the real data (tests only)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa2fdf578fb9bf483/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Career Campus researches three one-offs (M10-J1): `Tech::ShieldTraining` (no effect yet), `Tech::MechanicalExpertise` and `Tech::ImprovedCommunications`. Their defs and effects are in `crates/sim/src/defs/gdo/campus_research.rs`, and the effects are read through `crate::tech_effects::TechEffects`. Unit tests cover the mechanisms with test values. This phase tests the real data end to end, as tests only: **no code changes**. If a test shows the code wrong, stop and report it.

To give a player a technology without researching it, use `DebugCommand::CompleteResearch { player, tech }`, through the `TestSim` helper `grant_at(tick, player, tech)`. Use it wherever the research itself isn't the subject.

## The design (cite locations, never quote)
- `factions/gdo/structures/career_campus.md > Research`: `> Shield Training`, `> Mechanical Expertise`, `> Improved Communications`, each with its placeholder numbers;
- `factions/gdo/units/field_engineer.md`, `twister.md` (Mines), `drone_operator.md` (Drone Stock, the leash), `raptor.md`;
- `systems/mechanics/hp_restoration.md` (the Repair archetype);
- change entries 0596 to 0598 (`/home/iv/dev/space_crystals/artifacts/designer/changes/`): their Verification.

## Goal
Tests in a new `crates/sim/tests/campus_research/`: a `main.rs` (helpers copied from `arsenal_research/main.rs`; give the GDO side two Generators), wired into `tests/sim_gdo_colonists.rs` with `#[path]` as `arsenal_research` is, and a file per tech. Each test shows one thing:

1. Shield Training queues for 150 Space Crystals + 4 Supplies, completes after 960 frames, and X refunds both while it is queued.
2. After Mechanical Expertise:
   - a Field Engineer's Bunker site completes 107 frames sooner than without the tech (320 → 213). Time it from `SiteStarted` until the object stops being a site, with and without the tech (`tests/bunker/building.rs` has `build` and `started`);
   - Buy Mine takes 53 frames and Build Drone 107. Counting the press's own frame, they show as 52 and 106 (`tests/mines/lay.rs`, `tests/drone_operator/stock.rs`). The Twister starts with 3 mines, so lay one first;
   - a purchase under way when the tech completes speeds up at once (work in progress follows by `Ratio::step`: ceil(RATIO_ONE·F/F'));
   - a Field Engineer's repair restores HP 1.5 times as fast at the same spend per second, so a full repair costs a third of the target's price, not a half:
     - 150 → 300 HP at 5.625 HP a tick (`tests/field_engineer/verification.rs`' `at_work` and `restored_to`);
     - grant the tech in the `TestSim` before `damaged()` (`tests/field_engineer/main.rs`);
     - the spend should come to about 33 against 50;
   - a kind the tech doesn't name, doing the same job (`Job::done_by`), works at its old pace for the same player.
3. After Improved Communications:
   - a Raptor reveals 9 GU, a Twister 8, a drone 7, and the Drone Operator its own. Put the unit 8 su east of a tile centre: the farthest Visible tile east is then exactly its SightRange in GU (`tests/vision.rs` has helpers);
   - a drone falls past 10 GU from its operator, edge to edge, not 8. In the drone tests' geometry, the blast's `centre.x - HOME.x - 24` should land in (640, 650] (grep `HOME` in `tests/drone_operator/`);
   - a drone in flight when the tech completes sees farther at once.

Commit after the first test passes, then amend after each.

## Checks, once each at the end
`cargo test --workspace --test sim_gdo_colonists -- campus_research::`; `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-J2** (Shield Training gates the Riot Shield): `defs/gdo/units/peacekeeper.rs`, the tests that raise a shield across `crates/sim/tests/` and `crates/game/`, the goldens `riot_shield` and the Bunker's, `crates/sim/tests/riot_shield/`, the client's research panels and their snapshot, `docs/`. Keep out of their files. Yours are `crates/sim/tests/campus_research/` and one line of `tests/sim_gdo_colonists.rs`.

## Commit
One commit, `M10-J1t: the Career Campus's research with the real data: Shield Training's price, Mechanical Expertise's work, Improved Communications' sight and leash`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code.** Tests only. A wrong number or behaviour in the code: stop and report it, with the test that shows it.
- **The design.** A gap goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the tests (names), each with what it shows;
- anything the tests found wrong in the code;
- the checks (each, green or not).
