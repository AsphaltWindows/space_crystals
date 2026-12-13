# Task M10-J1b: finish M10-J1 (the Career Campus's research): wire the techs, the debug grant, the panel, the real-data tests

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then wait for its notification: exploring while you wait spent the last agent's context.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in M10-J1's work in progress (one commit, `afcd52a5`: one new file), seed your build cache from its worktree (idle, warm at master's code), and build, in the background:
`git cherry-pick afcd52a5 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a41a5508d613cc1fd/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Career Campus researches three one-offs: **Shield Training** (no effect in this phase; gating the Riot Shield on it is M10-J2), **Mechanical Expertise** and **Improved Communications**. Every mechanism exists:
- `Tech`/`TechDef`/`Ruleset::techs` in `crates/sim/src/defs/research.rs`;
- effects read through `crate::tech_effects::TechEffects`;
- the Arsenal as the model of a research structure (`defs/gdo/structures/arsenal.rs`, `defs/gdo/research.rs`, the client's `templates/gdo/arsenal.rs`, the tests in `crates/sim/tests/arsenal_research/`).

M10-J1 wrote the three `TechDef`s in `crates/sim/src/defs/gdo/campus_research.rs`, checked against the design, not yet wired in. Design locations to cite (never quote): `factions/gdo/structures/career_campus.md > Research` (each tech, `> Panel`), `factions/gdo/units/field_engineer.md`, `twister.md`, `drone_operator.md`, `raptor.md`, `systems/mechanics/hp_restoration.md`, change entries 0595 to 0598.

## Goal, in this order (amend after each)
1. **Wire the techs and the Campus.**
   - `pub(crate) mod campus_research;` in `crates/sim/src/defs/gdo.rs`.
   - In `defs/research.rs`: `ShieldTraining`, `MechanicalExpertise`, `ImprovedCommunications` appended to `Tech` and `Tech::ALL` (places 13 to 15), the `Techs` table size raised to 16, the three added to `TECHS`, `saved_names_and_hashes_stay` extended to them.
   - The Arsenal's test in `defs/gdo/structures/arsenal.rs`: its `&Tech::ALL[4..]` becomes `[4..13]`.
   - `defs/gdo/structures/career_campus.rs`: a `ResearchDef` (the three, queue 5) and a `ProductionDef` that makes no unit, copied from the Arsenal's; its test (which asserts `production.is_none()`) updated.
   - Three arms in the client's `tech_label` (`commands/table.rs`).
   - Build, then `cargo test --workspace --test sim_golden`. A golden with a Career Campus may move only because the Campus now carries a research queue in its state: check its own asserts still hold, re-bless it alone (`SC_BLESS=1 cargo test --workspace --test sim_golden <its test>`), and name it in the commit's body. Any other move: stop and report its name and the first tick it differs. **Commit.**
2. **The debug grant** (for tests, goldens and QA):
   - `DebugCommand::CompleteResearch { player, tech }` in `crates/sim/src/command.rs`;
   - checked in `sim/gate/debug.rs`: `UnknownPlayer`, and `Reject::Researched(tech)` if the player has it; a `Checked` variant in `sim/gate.rs`, applied in `sim/commands.rs`;
   - the player's part of `complete_research` (`sim/producers/research.rs`, about line 130) split into a helper that both call; `SimEvent::ResearchCompleted` names a producer, so the debug path sends no event;
   - the variant in `testing/commands.rs`' `every_command` (its list and its match);
   - a `TestSim` helper beside `debug_at` in `testing.rs`;
   - one test.
3. **The client:**
   - the Campus's panel: `kinds/gdo/career_campus.rs` uses `PanelTemplate::NONE` today; give it a template as `templates/gdo/arsenal.rs` does (`PanelTemplate::of(InterfaceTemplate::Structure)`: Q, W, E, X Cancel);
   - re-bless the panel snapshot (`SC_BLESS=1 cargo test --workspace --lib -- snapshot::`), only the Campus's block changed;
   - a client test of the Campus's keys and labels, and of a key gone once its tech is researched.
4. **Tests with the real data** in a new `crates/sim/tests/campus_research/` (wired in `tests/sim_gdo_colonists.rs`; helpers copied from `arsenal_research/main.rs`; give the GDO side power). Each shows one thing:
   - Shield Training queues for 150 Space Crystals + 4 Supplies, completes after 960 frames, and X refunds both while it is queued;
   - after Mechanical Expertise:
     - a Field Engineer's Bunker site completes 107 frames sooner than without it (320 → 213: time it by the difference with and without the tech);
     - Buy Mine takes 53 frames and Build Drone 107 (the stock's arrival counts the press's own frame: 80 shows as 79);
     - a purchase under way when the tech completes speeds up at once;
     - a Field Engineer's repair restores HP 1.5 times as fast at the same spend per second, so a full repair costs a third of the target's price;
     - another worker's work is unchanged;
   - after Improved Communications:
     - a Raptor reveals 9 GU, a Twister 8, a drone 7, and the Drone Operator its own;
     - a drone falls past 10 GU from its operator, edge to edge, not 8;
     - a drone in flight when the tech completes sees farther at once.

   Grant the techs with your debug command where the research itself isn't the subject.

   Pitfalls (from M10-J1):
   - the Twister starts with 3 mines, so lay one before Buy Mine (`tests/mines/lay.rs`);
   - to test sight against tile states with a drifting drone, offset the unit about 8 su from the tile centre (`tests/vision.rs` has helpers);
   - damage a target through serde with `damaged()` (`tests/field_engineer/main.rs`).
5. **Docs:** the Research bullet in `docs/architecture/production.md` (the Campus and its three), and the debug command where debug commands are listed. Generated docs a test says are stale (`docs/playtest/`): regenerate them as the failing test says (`UPDATE_DOCS=1 …`). Cite design locations; never quote them.
6. **The checks**, below.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-H2** (Field Armor): `armor_upgrade` on the GDO infantry's defs (`defs/gdo/units/{peacekeeper,rocketman,drone_operator,field_engineer}.rs`) and `crates/sim/tests/arsenal_research/armour.rs`. Keep out of those.

## Commit
Amend M10-J1's commit. Its subject at the end: `M10-J1: the Career Campus's research: its three one-offs, their effects, its panel, and a debug command to grant a technology`, with ` WIP` dropped only when every check is green. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope.** No gate on the Riot Shield, no change to any test that raises a shield (M10-J2), no new effect kinds, no AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only M10-J1's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the wiring and the Campus; goldens re-blessed and why;
- the debug command;
- the client;
- the tests (names), each with what it shows;
- the checks (each, green or not);
- anything left.
