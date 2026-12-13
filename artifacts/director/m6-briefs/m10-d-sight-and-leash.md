# Task M10-D: sight and leash (a mechanic): research that lets a unit see farther and a drone fly farther

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` beyond its core sections, the Director's `plan.md` or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3b121c73f9efcbfe/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 builds the GDO's research (design changes 0594 to 0598). Built so far:
- technologies for any faction (`crates/sim/src/defs/research.rs`: `Tech`, `TechDef`, the table `Ruleset::techs`);
- line levels (`augmentation::LineLevels`, weapon and armour upgrades);
- **one-off effects** (M10-E): `TechDef::effects: &'static [Effect]`, with `Effect::Work` and `Effect::RepairPrice`, read through one lookup, `crate::work_speed::WorkSpeeds` (`WorkSpeeds::of(players)`, which gathers every player's completed techs' effects; `Sim::work_speeds()`; queried by `time(owner, kind, job)` and `repair_price(owner, kind)`, returning the identity at once when nothing applies).

This phase adds two more effect kinds, **sight** and **leash**: a listed kind's SightRange, or its leash, longer by a number of grid units for the researching player's units, existing ones and those in flight included. The data (Improved Communications: the Raptor, the Twister and the drone see 2 GU farther, the drone's leash 8 → 10 GU) comes in M10-J2. This phase builds the mechanism and unit-tests it with test values. The milestone's plan is `/home/iv/dev/space_crystals/artifacts/director/m10-plan.md`: read its head (the Director's amendments override the body), then sections 2.3.3 and 2.3.4 and decision T12.

## The design (cite locations, never quote)
- `factions/gdo/structures/career_campus.md > Improved Communications`; the Research upgrades sections of `factions/gdo/units/raptor.md`, `twister.md` and `drone_operator.md` (the drone's sight and its leash, edge to edge).
- `core/tech_and_research.md > Research > Shared Rules` (rule 1: at once, for units already on the map).
- Change entry 0598 (`/home/iv/dev/space_crystals/artifacts/designer/changes/0598-improved-communications.md`): its Implementation impact and Verification.
- **Open question Q0259** (`/home/iv/dev/space_crystals/artifacts/director/questions/Q0259-improved-communications-and-target-scans.md`): whether the longer sight also widens a unit's **target scans**. Build it as **vision only** (the question's option (a), the Director's assumption), as the Null Chamber's sight buff already is. Leave the scans (`orders/world/scan.rs`, `orders/reach.rs` about line 271) reading the type's SightRange.

## The code today
- **Sight:** `vision::sight::range(o)` (`crates/sim/src/vision/sight.rs`, about line 27) is an object's SightRange: its type's, plus the Null Chamber buff's. Its one caller is `Vision::eye` (`vision.rs`, about line 242), from `Vision::update(map, objects, tick)` (about line 281), called from the sim's tick. **`vision::load`** (`sim/load.rs` about line 206; `vision/save.rs`) rebuilds the eyes after a load: it must reach the same sight as the running game, or a loaded game sees differently and its hash differs.
- **Leash:** `tether::past_leash(drone, operator)` (`crates/sim/src/tether.rs`, about line 115) compares the shapes' gap with the drone type's `leash`. Callers: `tether::ends` (about line 103: `Fall::Leash`, the drone falls and explodes), `testing/invariants/tethers.rs` (about line 56), and the client's leash ring (`crates/game/src/command_ui/indicators/leash.rs`, about line 60: `tether::def_of(drone.kind)?.leash`). Leave `disable::past_leash` alone (a different leash).
- The ruleset is the process's: tests don't install rulesets except in `crates/sim/tests/rules.rs`. Unit-test with test values. `WorkSpeeds::from_effects` builds a lookup from test effects, and test helpers already exist for `Effect::Work`: follow them.

## Goal, in this order (amend after each)
1. **The data:** two `Effect` variants, `Sight { kinds, gu }` and `Leash { kinds, gu }` (names yours). `gu` is an `f32` count of grid units added.
2. **The lookup.** One lookup for every one-off effect, not one per family: add `sight(owner, kind)` and `leash(owner, kind)` queries (the grid units added, 0 at once when nothing applies) to E's lookup. Rename it, now that it holds more than work speeds: `WorkSpeeds` → `TechEffects`, the module `work_speed.rs` → `tech_effects.rs`, `Sim::work_speeds()` → `Sim::tech_effects()`. Keep the rename mechanical, in the same commit, with every caller and doc updated.
   - Neutral units: no owner, no bonus.
3. **Sight:** `sight::range` adds the bonus for an owned object of a listed kind with a SightRange above 0 (a type with none still sees nothing). The vision step and `vision::load` both pass the lookup.
   - Cost: the vision step is hot. Build the lookup once per update; with no such effect in the game the query is one check.
   - The sight is read every update, so a drone in flight and units already out see farther at once.
4. **Leash:** `past_leash` takes the lookup (or the bonus) and adds it to the drone type's leash. Every caller passes it: `tether::ends`, the invariant, and the client's ring, which follows the research (`Sim::tech_effects()`).
5. **Checks** (`ruleset/check.rs`' `tech_bounds`): refuse a `gu` that is negative or NaN, a Sight effect on a kind with SightRange 0, and a Leash effect on a kind without a leash.
6. **Tests** with test values. Each shows one thing:
   - a listed kind's eye reveals a tile `gu` farther, and an unlisted kind's doesn't;
   - an enemy's or a neutral unit's sight is unchanged;
   - an effect completed while a drone flies applies at once: its sight grows;
   - a drone falls past its leash + `gu` with the effect, and past its leash without it (both edge to edge);
   - a drone in flight beyond its old leash when the effect completes keeps flying;
   - a game saved and loaded with the effect hashes as the running game does, and sees the same;
   - the checks refuse each bad effect;
   - the client's ring follows the leash with the effect (a client test beside the existing leash-ring tests).
7. **Docs:** `docs/architecture/` where vision's sight, the tether's leash and E's lookup are described (grep `work_speed`, `WorkSpeeds`, `past_leash`, `sight::range`). Cite design locations; never quote them. Note that target scans read the type's SightRange (Q0259).

## Behaviour: none changes
No tech has an effect yet, so no golden moves: `cargo test --workspace --test sim_golden`, all 61 passing **without re-blessing**. If one moves, stop and report its name and the first tick it differs.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-H1b** (finishing the Arsenal's content): `defs/research.rs` (new `Tech` variants and `ResearchLine`s: you add `Effect` variants; keep to your enum), `defs/gdo/` (techs, the Arsenal, the GDO units' weapons), `crates/game/src/command_ui/interface/` (the research panel) and `hud/info_panel/hint.rs`, `crates/sim/tests/arsenal_research/`. Keep out of those: no GDO technologies or unit data.

## Commit
One commit, `M10-D: sight and leash: research that lets a unit see farther and a drone fly farther`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report. Don't widen the target scans (Q0259 is open).
- **Scope.** No GDO technologies or unit data (M10-J2), no Career Campus, no AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the shape: the effects' data, the renamed lookup, where sight and the leash read it, the cost;
- the load path;
- the tests (names);
- what M10-J2 must test with real data;
- the checks (each, green or not).
