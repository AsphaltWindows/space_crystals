# Task MQ10d: the playtest guide for M10 (the GDO's research)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read in pieces (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code), in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6f4452cedb92bd9c/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 built the GDO's research:
- **the Arsenal:** three lines of three levels (Missile Weapons, Barrel Weapons, Field Armor) that raise the GDO's weapons and its infantry's armour;
- **the Career Campus:** three one-offs (Shield Training, Mechanical Expertise, Improved Communications);
- **Advanced Mechanics:** two armour lines (Vehicle Plating, Reinforced Structures);
- **the Riot Shield's gate:** the Peacekeeper's shield needs Shield Training.

A playtester needs a page that says what to try.

## The design (cite locations, never quote)
`factions/gdo/structures/arsenal.md > Research`; `factions/gdo/structures/career_campus.md > Research`; `factions/gdo/structures/advanced_mechanics.md > Research`; `factions/gdo/units/peacekeeper.md > Riot Shield`; `core/tech_and_research.md`.

## Goal
1. **`docs/playtest/m10.md`**, in the form of `m8.md`: its "Starting a playtest" and "Not in M10" sections, then one section per thing to try, each giving what to do, the keys, what to see, and the design's locations:
   - the Arsenal's three lines: a level's requirements (greyed; hovering shows the name and price, pressing shows the reason), In progress, Cancel Upgrade's full refund, a Raptor's or a Rocketman's hit raised, an infantry unit's armour raised;
   - the Career Campus: Shield Training (R greyed, then working), Mechanical Expertise (faster building, repair and purchases; repairs cheaper), Improved Communications (longer sight, the drone's longer leash);
   - Advanced Mechanics: Vehicle Plating, Reinforced Structures (a building's armour per grid square, sites included);
   - research is permanent and reaches units already on the map; a defeated player's neutral units keep it.

   "Not in M10" lists what the design leaves for later: the Propulsion Labs' aircraft armour, Advanced Mechanics' one-offs, and the computer players not researching.
2. **The playtest docs' index** (`docs/playtest/README.md`) lists the new page, as it lists the others.
3. **Generated parts:** `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs` rewrites what is stale (`controls.md`, `placeholders.md`). Keep what it writes.

## Checks, once each at the end
`cargo test -p space_crystals --test game playtest_docs`; `cargo test --workspace --test sim_game design_citations`; `git status` shows only `docs/playtest/`.

## Running beside you
**MQ10a2** (an invariant: `crates/sim/src/testing/invariants/`, `crates/sim/tests/invariants_state.rs`, `docs/architecture/`). Yours is `docs/playtest/` only. Keep out of their files.

## Commit
One commit, `MQ10d: the playtest guide for M10: the GDO's research`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code.** Docs only. A behaviour that seems wrong: say so in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 5 lines:
- the page's sections;
- the generated parts rewritten;
- the checks.
