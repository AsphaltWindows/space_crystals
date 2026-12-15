# Task M13-S1b: the Scrap Hangar's research: the build, the tests, the goldens, the docs, the checks (finishing M13-S1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase spent its whole context reading: you have its map below, so read only the lines each fix needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); let the compiler and the tests tell you what is wrong; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (already rebased on master), seed your build cache from its worktree, and build, in the background:
`git cherry-pick d09cff6dc && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab6d2d0ce71fd23d4/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## Why
The Scrap Hangar becomes a staffed research building (Recruits enter it, 4 at most, a queue of 5; SymmetryType ABAC, entrance B, exit C) researching two one-offs, each 150 SC and 960 frames with nothing required beyond it: **Second Chance** (its bail-out is the next phase's: here a tech without an effect) and **Reliable Frames** (the Sparrow's MaxHP 50 to 70, the Pilgrim's 600 to 800; those existing gain the MaxHP and as much HP, so a full one stays full and 300/600 becomes 500/800; new ones are made full at the raised MaxHP). The earlier phase (M13-S1, commit `d09cff6dc`, now yours) wrote it all; **none of it has been compiled**:
- **The techs:** `Tech::SecondChance` and `Tech::ReliableFrames` after `ImprovedMetabolismL3` (the table 67: `ALL`, `Techs`, `TECHS`, pinned at 65 and 66, in `crates/sim/src/defs/research.rs`); `SECOND_CHANCE` (no effect) and `RELIABLE_FRAMES` at the end of `crates/sim/src/defs/cults/research.rs`.
- **The building** (`crates/sim/src/defs/cults/structures/scrap_hangar.rs`, after the Grease Pit's): ABAC, its doors, 4 Recruits, its queue engine, research `[SecondChance, ReliableFrames]`, queue 5, evacuating its footprint when destroyed; its def test.
- **Reliable Frames' effect:** `Effect::MaxHp { kinds, hp }` (`Effect`'s last variant), read by `tech_effects::max_hp` and `max_hp_gain`, added in `Object::max_hp_with` (`crates/sim/src/augmentation/stats.rs`) so that every reader of a unit's MaxHP takes it; `tech_effects::changes` counts it (a defeated player's unit keeps it). `Sim::give_tech` (`crates/sim/src/sim/producers/research.rs`) takes each unit's MaxHP from the research as it now is and its previous MaxHP as that less the line's rise and the tech's gain; `Sim::new_object` (`crates/sim/src/sim.rs`) makes a new unit full at the raised MaxHP.
- **Tests, never run:** `crates/sim/tests/cults_research/hangar.rs` (registered in its `main.rs`): a def test of the two techs and the building; Recruits enter, both one-offs researched, a full Sparrow 50/50 until Reliable Frames completes and 70/70 at that tick; a Pilgrim and a Sparrow made after it, 800/800 and 70/70. A unit test `crates/sim/src/sim/tests/max_hp_research.rs` (registered in `sim/tests.rs`): a Pilgrim at 300/600 becomes 500/800.
- **Existing tests changed:** `crates/sim/tests/cults_construction/tech.rs` (the three research buildings take Recruits and hold an idle queue; its Move / `NotATunnel` case is now a Storage at (26,22)); `crates/game/src/door_arrows/tests.rs` (the building without doorways is now the Radar Station); the client's `the_scrap_hangar_has_no_commands` became `the_scrap_hangar_researches_second_chance_and_reliable_frames` (`crates/game/src/command_ui/interface/tests/cults.rs`). Also `tech_label` (SC, RF), the client kind `crates/game/src/kinds/cults/scrap_hangar.rs` (the Temple's template), docs in `templates/cults/temple.rs`, `crates/sim/src/holding.rs`, `cults_construction/main.rs`.

**Risks it named:** whether `ObjectDef::doors()` is public to integration tests (`hangar.rs` uses it); unused imports in `tests/cults.rs` (`ScenarioBuilder`?) and `scrap_hangar.rs`; the `Research` borrow in `give_tech`; in `max_hp_research.rs`, its import paths and whether `TestSim::without_auto_targeting` exists in the crate; `recruits_enter_…` assumes player 2's debug spawn works and the staff finish both one-offs within 1920 ticks.

**The queued one-off's button:** the design's panels say "gone while queued"; the client greys it as researching (`Conditions::key`), as at the other buildings. That is with the Designer: keep the client's present behaviour and its test as written.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/cults/structures/scrap_hangar.md` (`> Research`, its Placeholder stats); `factions/cults/units/{sparrow,pilgrim}.md` (MaxHP); `factions/cults/augmentation.md > Increments` (HP when MaxHP changes). The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0653-second-chance.md` (the building's part), `0654-reliable-frames.md`.

## Goal, in this order (amend the commit after each step)
1. **The build passes**, then `cargo test -p sc_sim --lib -- augmentation tech_effects research max_hp scrap_hangar`.
2. **The tests pass**, each showing what its name says: `cargo test -p sc_sim --test` with `sim_cults` (or the program holding `cults_research` and `cults_construction`: `crates/sim/Cargo.toml` lists them), and the client's `cargo test -p space_crystals --lib -- door_arrows cults`. Where a test is wrong, fix the test; where the code is wrong, fix the code and say so.
3. **The panels' snapshot** (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the **playtest docs** (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`) regenerated: check with `git diff --stat` and a grep of the diff that only the Scrap Hangar's lines moved.
4. **Goldens** (`cargo test -p sc_sim --test sim_golden`): a game with a Scrap Hangar now holds its idle queue engine (hashed), and the building's sides changed (AAAA to ABAC), so such a golden may move. Prove it before you re-bless: with a throwaway edit giving the Scrap Hangar its old def back (AAAA, no staff, no research; nothing else), every golden must pass. Undo it, re-bless only those (`SC_BLESS=1 cargo test -p sc_sim --test sim_golden <name>`), and run `sim_golden` again: all pass. One that fails with the throwaway too: report it, don't re-bless it.
5. **Docs:** `docs/architecture/{object-model-holding,production,client-architecture-command-ui}.md`: the Scrap Hangar beside the Grease Pit; `Effect::MaxHp` where the research effects are described. Cite design locations; never quote them.
6. **The commit:** amend it, its subject `M13-S1: the Scrap Hangar's research: Second Chance and Reliable Frames, staffed by Recruits` (without `(WIP)`), its message ending as it does.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-O1b** (the Optics Lab's one-offs and the relay's first link): `relay.rs`, `energy.rs`, `object.rs`, `sim/capabilities.rs`, `PoolUse::Energy` and `Effect::Link` at `Effect`'s end (yours, `MaxHp`, is there too: the Director orders the two at the merge), `tech_effects.rs`, `sim/producers/research.rs` (`give_tech`: its energy room; your MaxHP part beside it), `sim.rs` (`new_object`), `crates/sim/tests/{relay,laser_battery}/`, the client's relay test, the `syndicate_lasers` golden.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Second Chance's bail-out** (the next phase), other buildings' research, the computer player.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a throwaway edit, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- what the build needed, and any fault the tests found in the code (with its fix);
- the tests (names), each with what it shows;
- the goldens re-blessed, with the proof (or none moved);
- the checks (each, green or not).
