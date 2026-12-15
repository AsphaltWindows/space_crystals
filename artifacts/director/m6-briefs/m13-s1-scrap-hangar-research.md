# Task M13-S1: the Scrap Hangar's research: Recruits staff it; Second Chance and Reliable Frames (Reliable Frames' effect)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7a5cc068181bdce1/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Cults' last research building is the Scrap Hangar. As the Gunworks and the Grease Pit did (`git show --stat 0112c6c29`, the Grease Pit's commit, is the model), it becomes **a staffed research building**: Recruits enter it (capacity 4, queue 5), and its SymmetryType changes **from AAAA to ABAC, EntranceSide B, ExitSide C**. It researches two one-offs: **Second Chance** (a destroyed Pilgrim's passengers bail out and survive: **its mechanic is the next phase's**, M13-S2; here the tech only, with no effect yet) and **Reliable Frames**, which raises the MaxHP of the Sparrow (50 to 70) and the Pilgrim (600 to 800), existing aircraft gaining the extra MaxHP **and as much HP** (a full one stays full; 300/600 becomes 500/800). Each 150 SC, 960 frames, nothing required beyond the Scrap Hangar. Its panel: Q Second Chance, W Reliable Frames, A/S/D/F, V Eject All, X Cancel Upgrade.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/cults/structures/scrap_hangar.md` (`> Research`: Second Chance, Reliable Frames, Panel; its Placeholder stats: staffing, queue, SymmetryType and sides); `factions/cults/units/sparrow.md`, `pilgrim.md` (MaxHP); `factions/cults/augmentation.md > Increments` (HP when MaxHP changes, the rule Reliable Frames follows); `core/tech_and_research.md > Research`. The change entries' Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0653-second-chance.md` (the building's part), `0654-reliable-frames.md`.

## The map (on master)
- **The model:** the Grease Pit's commit `0112c6c29` and the Gunworks' `aabd7dbe`: the techs in `crates/sim/src/defs/research.rs` (**new variants at each enum's end**, after the last; the table's size; the pinning test of saved names and hashes), the Cults' in `crates/sim/src/defs/cults/research.rs`; the building's def `crates/sim/src/defs/cults/structures/scrap_hangar.rs` (its SymmetryType, doors, queue engine, research list, evacuation when destroyed); a Recruit's right-click on an own research building is Enter; the client's `tech_label` arms (`crates/game/src/command_ui/interface/commands/table.rs`) and its kind `crates/game/src/kinds/cults/scrap_hangar.rs` with the Temple's panel template.
- **Tests M13-W changed that you change again:** `crates/sim/tests/cults_construction/tech.rs` (the Scrap Hangar is its Move / `NotATunnel` case: pick a building that stays unenterable), `crates/game/src/door_arrows/tests.rs` (the Scrap Hangar is its building without doorways: pick another), the client's `the_scrap_hangar_has_no_commands`.
- **MaxHP from research:** where a unit's MaxHP is read with its owner's research (the augmentation's Constitution: `crates/sim/src/augmentation/stats.rs`, through `Research`); a completed tech takes the HP of every unit it changes along with its MaxHP in `Sim::complete_research` (`crates/sim/src/sim/producers/research.rs`); research effects in `Effect` (`defs/research.rs`), read in `crates/sim/src/tech_effects.rs` (`Effect::Capacity` is the newest model of a per-kind amount).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The techs:** `Tech::SecondChance`, `Tech::ReliableFrames` (after the last variant), their `TechDef`s (names, 150 SC, 960 frames, no requirement); Second Chance with no effect yet (its doc comment names the next phase's mechanic by the design location).
2. **The Scrap Hangar** as the Grease Pit: SymmetryType ABAC, entrance B, exit C, 4 Recruits only, its queue engine, research list Second Chance then Reliable Frames (queue 5), evacuating its footprint when destroyed; its def test as the design says.
3. **Reliable Frames:** a research effect raising the MaxHP of the kinds it names (Sparrow +20, Pilgrim +200), read wherever a unit's MaxHP is; at completion existing ones gain as much HP; new ones are made at the raised MaxHP, full.
4. **Sim tests** in `crates/sim/tests/cults_research/` (a new `hangar.rs`), per the Verification: Recruits enter an own Scrap Hangar and research each one-off; a full Sparrow reads 50/50 before and 70/70 right after Reliable Frames completes; a Pilgrim at 300/600 becomes 500/800; a Pilgrim made after it is 800/800; a def test of the two techs and the building.
5. **The client:** `tech_label`'s two arms; the Scrap Hangar's kind with the Temple's template, its doc; a client test of its keys (Q, W, A/S/D/F, V, X; each gone while queued and once researched); the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`) regenerated: check that only the Scrap Hangar's lines moved.
6. **Docs:** where `docs/architecture/` puts the Grease Pit beside the Temple: the Scrap Hangar; Reliable Frames' effect where the research effects are described. Cite design locations; never quote them.

**Goldens:** a game with a Scrap Hangar now holds its idle queue engine, which the state hash includes, and its sides changed (AAAA to ABAC), so such a golden may move. **Don't re-bless any:** list each one that fails; the Director traces the move and re-blesses it.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it; list the goldens failing);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-O1b** (the Optics Lab's one-offs and the relay's first link): `relay.rs`, `energy.rs`, `object.rs` (`Object::energy_raised`, hash tag 51), `sim/capabilities.rs`, `PoolUse::Energy` and `Effect::Link` at `Effect`'s end in `defs/research.rs`, `tech_effects.rs`, `sim/producers/research.rs` (`give_tech`), `sim.rs`, `sim/gate/orders.rs`, `crates/sim/tests/{relay,laser_battery}/`, the client's relay test, the `syndicate_lasers` golden. A research effect you add goes at `Effect`'s end too: the Director orders the two at the merge.
- **Merged since this brief was written:** M13-A (`5f8540ce5`): `Tech::EnhancedConstitutionL3` and `Tech::ImprovedMetabolismL3` are `Tech`'s last two (yours go after them); the Cults infantry have MaxHP 45; `Sim::complete_research` gives each unit a raised MaxHP's HP (its model for Reliable Frames).

## Commit
One commit, `M13-S1: the Scrap Hangar's research: Second Chance and Reliable Frames, staffed by Recruits`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Second Chance's mechanic** (the bail-out: the next phase), the Grease Pit's one-offs (Blight Payload, Last Resort), the Temple's (Fervor, Empowerment), the computer player.
- **The design.** A gap or contradiction goes in your report.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the techs, the building and the MaxHP effect (where it is read; any that differed from its doc);
- the tests (names), each with what it shows; the existing tests changed, and why;
- the goldens failing;
- the checks (each, green or not).
