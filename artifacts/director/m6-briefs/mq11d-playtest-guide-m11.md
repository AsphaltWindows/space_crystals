# Task MQ11d: the playtest guide for M11

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read in pieces (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code), in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af7596ad2c0b5cad2/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M11 built:
- **Advanced Mechanics' one-offs:** Reinforced Barrels (the GDO's ground units' weapons reach farther, the Artillery Rig's minimum range unchanged) and Advanced Minelaying (mines laid tougher, and laid faster);
- **the Propulsion Labs' research:** Reinforced Airframes (three levels of aircraft armour), Automated Rearming (the Hornet's and the Dragonfly's rearm halved, a round under way sped up at once), Expanded Cargo Bay (the Supply Chopper carries 8 infantry, a vehicle still fills it);
- **each GDO object's own armour per level** (Vehicle Plating's and Reinforced Structures' amounts per vehicle and building);
- **the glider leash:** an attacking glider keeps its target while it is within the leash and seen, and takes a new one only within it;
- **the Grenadier's Sonic Grenade:** R, a thrown slow on every infantry unit in its circle (the thrower's too), one carried, rearmed at a Vault.

A playtester needs a page that says what to try.

## The design (cite locations, never quote)
`factions/gdo/structures/advanced_mechanics.md > Research`; `factions/gdo/structures/propulsion_labs.md > Research`; `factions/gdo/units/supply_chopper.md > Cargo`; `core/tech_and_research.md > Research > Upgrade stats (every unit)`; `systems/controls/behaviors.md` (the glider leash); `factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`; `factions/syndicate/structures/vault.md`.

## Goal
1. **`docs/playtest/m11.md`**, in the form of `m10.md`: its "Starting a playtest" and "Not in M11" sections, then one section per thing to try, each giving what to do, the keys (`docs/playtest/controls.md` lists them), what to see, and the design's locations:
   - Advanced Mechanics' one-offs: a researched Peacekeeper hitting from farther off without moving; a deployed Artillery Rig's longer reach and unchanged minimum range; a mine's armour after Advanced Minelaying, and the shorter stop to lay one;
   - the Propulsion Labs: Reinforced Airframes' levels and their requirements; an emptied Hornet full again in 5 s instead of 10 after Automated Rearming; 8 Peacekeepers in a chopper after Expanded Cargo Bay, the ninth idle outside, the pips;
   - per-object armour: a Twister's and a Raptor's armour after Vehicle Plating 1 differ;
   - the glider leash: an attacking Talon or Dragonfly keeps its target while it is within the leash and seen, and drops one that leaves it;
   - the Sonic Grenade: R and a click (the walk into range, the throw, the burst), the slowed infantry of both sides, the vehicles spared, R greyed after the throw, a Shift-queued throw, the rearm in a Tunnel with a Vault.

   "Not in M11" lists what the design leaves open or for later: the throw's command indicator (an open question, Q0260), the rearm progress not shown in the client, the computer players not researching or throwing.
2. **The playtest docs' index** (`docs/playtest/README.md`) lists the new page, as it lists the others.
3. **Generated parts:** `UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs` rewrites what is stale (`controls.md`, `placeholders.md`). Keep what it writes.

## Checks, once each at the end
`cargo test -p space_crystals --test game playtest_docs`; `cargo test --workspace --test sim_game design_citations`; `git status` shows only `docs/playtest/`.

## Running beside you
**MQ11c** (QA scenes: `qa/walkthrough/m11/`); being merged: **MQ11a** (the soak) and **MQ11b** (goldens). Yours is `docs/playtest/` only. Keep out of their files.

## Commit
One commit, `MQ11d: the playtest guide for M11`, amended as you go. Its message ends with:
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
