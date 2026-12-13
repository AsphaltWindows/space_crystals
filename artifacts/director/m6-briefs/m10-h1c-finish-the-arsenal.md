# Task M10-H1c: finish M10-H1 (the Arsenal's research): the last test fixes, the client tests, two goldens, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in M10-H1's work in progress (one commit, `fae1939e`), seed your build cache from its worktree (idle), format and build, in the background:
`git cherry-pick fae1939e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af063b3cfee76e690/target target && cargo fmt --all && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## Why
M10-H1 is the Arsenal's research: nine technologies in three lines (`crates/sim/src/defs/gdo/research.rs`), the Arsenal researching them (queue 5, a `ProductionDef` with no recipes), the GDO's missile and barrel weapons following their lines (`AttackAttrs::upgrade`), and the panel (labels, the price with its Supplies through `BuildPrice::crystals_and_supplies`). Two agents wrote and compiled it; every price, time and bonus has been checked against `factions/gdo/structures/arsenal.md > Costs` and `> Level requirements`. What is left is below. Design locations to cite (never quote): `factions/gdo/structures/arsenal.md > Research` (`> Panel` for the client), `core/tech_and_research.md > Research`, change entry 0594.

## Where it stopped
- The workspace compiled before the last fixes. Since then, not yet run:
  - the Arsenal's exit rule `ExitRule::Sides(A)` (it is AAAA);
  - three citations fixed for `design_citations`;
  - a `spawn` helper in `crates/sim/tests/arsenal_research/main.rs` that finds the newest unit (the Raptor test reused a dead unit's id).
- `crates/sim/tests/arsenal_research/` (in `sim_gdo_colonists.rs`): `levels::level_2_wants_a_supply_tower_and_its_supplies_and_both_come_back` and `power::under_low_power_the_research_runs_at_the_speed_ratio` passed; `weapons::missile_weapons_1_raises_an_existing_raptors_hit_and_a_new_ones_from_14_to_16` waits on the helper.

## Goal, in this order (amend after each)
1. **The sim tests:** `cargo test --workspace --test sim_gdo_colonists -- arsenal_research::` all three green; then `cargo test --workspace --test sim_game design_citations`.
2. **The client's library tests**, each failing only because the Arsenal now researches (keep what each test means):
   - `interface/tests/temple.rs` (about line 146) loops over `Tech::ALL`: loop over the Temple's own techs (its `ResearchDef`);
   - `interface/tests.rs` (about line 437) `every_producer_gets_the_production_panel_of_its_recipes`: a producer with no recipes but research gets the research panel, as the Temple already does;
   - `hud/info_panel/hint.rs` (about line 248) `the_hint_names_every_button_in_full`: treat the Arsenal's research keys as the Temple's are treated.
3. **The panel snapshot** (`interface/tests/panels.snapshot.txt`): re-bless it (`SC_BLESS=1 cargo test --workspace --lib -- snapshot::`) and check that only the Arsenal's block changed.
4. **Client tests** in a new `crates/game/src/command_ui/interface/tests/arsenal.rs`, beside `temple.rs`:
   - the Arsenal's keys and labels;
   - the next level after a completion;
   - level 2 greyed "Requires …" while its required structure is missing;
   - the price with its Supplies (level 2: 175 crystals + 4 Supplies).
5. **Two goldens**, `golden_gdo_defense` and `golden_gdo_anti_air`. Both have an Arsenal, and both moves come from the research queue the Arsenal now carries in its state, from the tick it exists:
   - `gdo_defense` spawns its Arsenal at the start: it differs at tick 0;
   - `gdo_anti_air` places its Arsenal at `PLACE` = 321 (`crates/sim/tests/golden/anti_air.rs`): it matches at 320 and differs at the next recorded tick, 352. The Director checked these ticks.

   For each: run it and check its own asserts still hold (for `gdo_anti_air`, the same Rocketmen produced at the same ticks). Then re-bless it alone (`SC_BLESS=1 cargo test --workspace --test sim_golden <its test>`), and name both in your commit's body. The client's `crates/game/tests/replay.rs` (`golden_games_play_back_in_the_client`) plays `gdo_anti_air.json`: run it after the re-bless. Any other golden that moves: stop and report its name and the first tick it differs.
6. **The checks**, below.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-D** (sight and leash): `defs/research.rs`' `Effect` (keep to `Tech` and `ResearchLine`), `work_speed.rs` (being renamed `tech_effects.rs`) and its callers, `vision/`, `vision.rs`, `tether.rs`, the client's `command_ui/indicators/leash.rs`, `ruleset/check.rs`' `tech_bounds`. Keep out of those.

## Commit
Amend M10-H1's commit. Its subject at the end: `M10-H1: the Arsenal's research: its three lines, its panel, and the GDO's weapons following Missile and Barrel Weapons`, with ` WIP` dropped only when every check is green. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope.** No more sim tests than the three (the rest are a later phase), no armour data (M10-H2), no Career Campus, no AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only M10-H1's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the fixes;
- the snapshot;
- the client tests (names);
- the two goldens: their asserts, re-blessed;
- the checks (each, green or not).
