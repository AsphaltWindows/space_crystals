# Task M13-S2: Second Chance: a destroyed Pilgrim's passengers bail out and survive

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-abe51fc09bb8ddd54/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The Scrap Hangar researches **Second Chance** (`Tech::SecondChance`, added by M13-S1 without an effect). A destroyed carrier kills everyone aboard, wherever it is; with its owner's Second Chance, a destroyed **Pilgrim**'s passengers survive instead (its crew, part of the Pilgrim, still dies; the Sparrow carries no one):
- **In flight:** every passenger bails out **at once** where the Pilgrim was and falls as in its Drop (the fall's frames, an air target while it falls, unable to act, its orders held), landing below on the nearest spots where each fits.
- **Landed, or taking off or landing on the runway:** the passengers come out around it at once, on the nearest free spots, as its Unload All puts them.
- The Pilgrim's Unit Control is freed as any destroyed unit's; the passengers keep theirs.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `factions/cults/structures/scrap_hangar.md > Research` (Second Chance); `factions/cults/units/pilgrim.md > Carrying` (Destroyed, Drop, Unload All, and its Placeholder stats: the fall's frames); `systems/mechanics/carrying.md` (`> Carrier destroyed`, `> Paradrop (an addition to an aircraft carrier)`, `> Unloading`, `> Passengers`). The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0653-second-chance.md`.

## The map (on master)
- **A carrier's destruction:** `crates/sim/src/sim/removal.rs` (where a destroyed carrier's passengers die); the one exception today, the Colonists' Carrier, whose passengers are thrown out alive: `carry::passengers_survive` (`crates/sim/src/carry.rs`), `Sim::throw_out` and `leave_hangar` (`crates/sim/src/sim/holding/hangar.rs`).
- **The Drop and the fall:** `crates/sim/src/paradrop.rs` (module docs first: the Drop, the landing spot, the fall as an air target, orders held), `crates/sim/src/sim/holding/drops.rs` (`nearest_spot`), `Sim::step_drops`. The Unload All: `orders::unload` and the Pilgrim's docked unloading (grep `Unload` in `crates/sim/src/sim/holding/`). Whether a Pilgrim is landed, or on its runway taking off or landing: its landing state (grep `runway` and `Landing` in `crates/sim/src`).
- **Research:** `Tech::SecondChance` (`crates/sim/src/defs/cults/research.rs`); a player's completed techs (the `Research` view); research effects in `Effect` (`crates/sim/src/defs/research.rs`; a variant you add goes after its last), read in `crates/sim/src/tech_effects.rs`. Drive the survival from data (the tech's effect naming the carriers it covers, or the carrier's def), not from the Pilgrim's kind; read the research at the moment of destruction.
- **The client** shows a Drop's fall; a bail-out must show the same way. A sim event you add needs its row in `crates/game/src/viewer_events/tests/table.rs` and its handling where the Drop's is handled.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The bail-out in flight** and **the coming out when landed or on the runway**, as above, with the owner's Second Chance; without it, everyone aboard dies as now. The other carriers unchanged.
2. **Tests** (sim, beside the Pilgrim's: `grep -rln Pilgrim crates/sim/tests | head`), per the Verification: without the research, a loaded Pilgrim shot down kills everyone aboard; with it, shot down in flight, all its passengers appear falling where it was at once, an enemy anti-air unit can hit one while it falls, each lands below on a spot where it fits (over a spot where they can't all fit below, on the nearest ones), their orders held through the fall; the Pilgrim's Unit Control freed, the passengers' kept; destroyed while landed on its Airstrip and while on its take-off run, they come out around it at once; a Disciple's illusion aboard bails out too; research completed after the take-off still counts (read at the destruction).
3. **Goldens:** none may move (no computer player researches Second Chance); if one does, find why and report it.
4. **Docs:** `docs/architecture/` where carrying, the Drop and a carrier's destruction are described (`grep -rln -E 'passengers_survive|Paradrop' docs/architecture`): Second Chance. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M14-R1** (the Colonists' research: `Tech`'s end, `crates/sim/src/defs/colonists/`, `tech_label`, the panels' snapshot), being gated and merged by the Director. You add no techs; if master moves under you, the Director rebases at the merge.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M13-S2: Second Chance: a destroyed Pilgrim's passengers bail out and survive`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **Other research** (Reliable Frames is M13-S1's; the Grease Pit's and the Temple's one-offs), **the computer player**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the bail-out and the coming out: where each is, and what it reuses of the Drop and the Unload All;
- the tests (names), each with what it shows;
- anything found (a gap in the design, with its location);
- the checks (each, green or not).
