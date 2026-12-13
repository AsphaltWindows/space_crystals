# Task M10-Kt: Advanced Mechanics' research with the real data (tests only)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring back the tests M10-K wrote but never compiled (they are in its work-in-progress commit `7d6dc51a`), seed your build cache from an idle one, and build, in the background:
`mkdir -p crates/sim/tests/mechanics_research && for f in main reinforced plating levels; do git show 7d6dc51a:crates/sim/tests/mechanics_research/$f.rs > crates/sim/tests/mechanics_research/$f.rs; done && cp -a --reflink=always CACHE target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

Then wire the module into `crates/sim/tests/sim_gdo_colonists.rs`: `#[path = "mechanics_research/main.rs"]` and `mod mechanics_research;`, placed as the other modules there are.

## Why
Advanced Mechanics researches two armour lines of three levels (M10-K, design change 0599):
- **Vehicle Plating**: +1 PointArmor and +1 FullArmor a level, on the Raptor, the Twister, the Artillery Rig and the Prospector (`VEHICLE_PLATING`, `defs/gdo/units.rs`);
- **Reinforced Structures**: +1 PointArmor and +1 FullArmor per grid square a level, on every GDO building (`reinforced(w, h)`, `defs/gdo/structures.rs`);
- both go through `ObjectDef::armor_upgrade`. Level 2 needs a Supply Tower and level 3 an Industrial Powerplant (`defs/gdo/mechanics_research.rs`).

Unit tests cover the data. This phase finishes the end-to-end tests M10-K wrote, as tests only: **no code changes**. If a test shows the code wrong, stop and report it.

To give a player a technology without researching it, use `TestSim::grant_at(tick, player, tech)`. Use it wherever the research itself isn't the subject.

## The design (cite locations, never quote)
`factions/gdo/structures/advanced_mechanics.md > Research` (`> Vehicle Plating`, `> Reinforced Structures`, `> Level requirements`, `> Costs and values`); `core/entities.md > Building armor rule`; change entry 0599's Verification (`/home/iv/dev/space_crystals/artifacts/designer/changes/0599-advanced-mechanics-armour.md`).

## Goal
Make the restored tests compile and pass, keeping what each shows, so that the module covers:
1. Reinforced Structures 1: a 2x2 Arsenal's armour reads 2 / 8 (was 1 / 4), and a Peacekeeper's 10-damage hit on it does 8, not 9;
2. an Extraction Plate goes from 2 / 2 to 3 / 3;
3. a building under construction gets the bonus too;
4. Vehicle Plating 1: a Raptor's armour reads 2 / 2, and a Peacekeeper's armour is unchanged;
5. level 2 is refused without a Supply Tower, and level 3 without an Industrial Powerplant (`Reject::Requires`);
6. a defeated player's neutral vehicle keeps its plating.

Add whichever of these the restored files lack. M10-K's warnings:
- `sc_sim::Armor` may not be re-exported: compare the armour's fields instead;
- a debug spawn of an Extraction Plate on a plain tile may be refused: see how other tests place one (grep `ExtractionPlate` in `crates/sim/tests/`);
- the 400-tick bound on the Bunker site's start may be too short.

Commit after the first test passes, then amend after each.

## Checks, once each at the end
`cargo test --workspace --test sim_gdo_colonists -- mechanics_research::`; `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
RUNNING_BESIDE. Keep out of their files. Yours are `crates/sim/tests/mechanics_research/` and its lines in `tests/sim_gdo_colonists.rs`.

## Commit
One commit, `M10-Kt: Advanced Mechanics' research with the real data: Reinforced Structures on buildings and sites, Vehicle Plating, the level requirements, neutral vehicles`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code.** Tests only. A wrong number or behaviour in the code: stop and report it, with the test that shows it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the tests (names), each with what it shows;
- anything the tests found wrong in the code;
- the checks (each, green or not).
