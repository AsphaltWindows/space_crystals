# Task M10-E: work speed and repair price (a mechanic): research that makes building, repairing and buying faster or cheaper

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` beyond its core sections, the Director's `plan.md` or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aac136ed9442f8f59/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 builds the GDO's research (design changes 0594 to 0598). M10-A made technologies general: one shared list (`crates/sim/src/defs/research.rs`: `Tech`, `ResearchLine`, `TechDef`, the table `Ruleset::techs`). This phase adds the effect kinds of a one-off technology that changes **work**: a worker's construction, repair and purchase speed, and the price of its repairs. The data (Mechanical Expertise, on the Field Engineer, the Twister and the Drone Operator) comes in M10-J2. This phase builds the mechanism and unit-tests it with test values. The milestone's plan is `/home/iv/dev/space_crystals/artifacts/director/m10-plan.md`: read its head (the Director's amendments: they override the body, **T7 among them**), then sections 2.3.5, 2.4 and decisions T7 and T8.

## The design (cite locations, never quote)
- `factions/gdo/structures/career_campus.md > Mechanical Expertise`; `factions/gdo/units/field_engineer.md` (its construction, its repair, its Research upgrades); `factions/gdo/units/twister.md` (Buy Mine) and `factions/gdo/units/drone_operator.md` (Build Drone).
- `systems/mechanics/hp_restoration.md` (the Repair archetype: its rate and its price per HP).
- `core/tech_and_research.md > Research > Shared Rules` (rule 1). The design reads these as applying at once to work under way.
- Change entries 0596 and 0597 (`/home/iv/dev/space_crystals/artifacts/designer/changes/`): their Implementation impact and Verification. The numbers to reach: construction and purchase times × 2/3, **rounded to the nearest frame** (Buy Mine 80 → 53, Build Drone 160 → 107); repair rate × 1.5 and price per HP × 2/3, so the spend per second is unchanged and a full repair costs 1/3 of the target's price instead of 1/2; several Engineers on one target still add up linearly; other workers (Recruits, Agents) unaffected.

## The code today
- Sites: `crates/sim/src/sim/sites.rs` (about line 98): a site's progress per builder (`Builder::Held(worker)`).
- Repairs: `Sim::step_repairs` (`crates/sim/src/sim/repairs.rs`) and `repair::terms` (`crates/sim/src/hp_restoration/repair.rs`, about line 58). Payment is stateless, derived from the HP, so a price change mid-repair is safe.
- Purchases: `stock::step` (`crates/sim/src/stock.rs`, about line 146, `progress.step(RATIO_ONE)`), called from the tick's phases (`crates/sim/src/sim/phase.rs`).
- A player's completed techs: `Player::techs`. A tech's numbers: `Tech::def()`.
- The ruleset is the process's: tests don't install rulesets except in `crates/sim/tests/rules.rs` (`crates/sim/src/ruleset.rs`, module docs). Unit-test the mechanism with test values: the readers' arithmetic given a factor, and the lookup given test effects.

## Goal, in this order (amend after each)
1. **The data:** `TechDef` gains `effects: &'static [Effect]` (empty for the Cults' four), with two kinds (names and shape yours):
   - **work:** this worker kind's work of this sort (Build, Repair, Purchase) goes at time × a ratio;
   - **repair price:** this worker kind's repairs cost × a ratio per HP.

   Ratios are exact fractions, not floats, so the sim stays deterministic.
2. **The lookup:** a player's factor for a worker kind and a work sort, from their completed techs' effects, read every tick so work under way follows at once.
   - Cheap: nothing to do for a player with no techs, and a ruleset with no such effect costs one check.
   - Neutral units do no work: their factor is 1.
3. **Sites:** a held worker's job of F frames takes F' = round(F × ratio) frames: its step is `ceil(RATIO_ONE × F / F')` per tick, so it ends in exactly F' ticks. Several workers still add up linearly.
4. **Repairs:** the rate × 1.5 and the price per HP × 2/3, from the two effects (T8). The spend per second is unchanged.
5. **Purchases:** the stock's purchase of F frames takes F' frames, as for sites (80 → 53, 160 → 107), at once on a purchase under way.
6. **Checks:** `Ruleset::check` refuses a ratio of 0 or a negative one, and an effect on a kind that can't do that work, if that is checkable from the defs.
7. **Tests**, unit tests with test values. Each shows one thing:
   - 80 → 53 and 160 → 107;
   - a 320-frame site → 213 ticks;
   - two workers on one site, linear;
   - a factor switched on mid-job continues from the progress made;
   - a repair's spend per second unchanged and a full repair at 1/3 of the price;
   - a worker kind not listed is unaffected.

   What needs real data goes in your report for M10-J2.
8. **Docs:** where `docs/architecture/*.md` describes sites, repairs and the stock, and the research part M10-A updated. Cite design locations; never quote them.

## Behaviour: none changes
No tech has an effect yet, so no golden moves: `cargo test --workspace --test sim_golden`, all 61 passing **without re-blessing**. If one moves, stop and report its name and the first tick it differs.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-B** (weapon-line damage): `crates/sim/src/combat*`, `defs/units/attack.rs`, `augmentation/levels.rs` (`Levels` and the `Research` view's line levels: leave them to it), `economy/defeat.rs`, `testing/invariants/augmentations.rs`. Keep out of those. Read the players' techs and your effects through your own lookup.

## Commit
One commit, `M10-E: work speed and repair price: research that makes building, repairing and buying faster or cheaper`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope.** No GDO technologies or unit data (M10-J2), no client work, no AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the shape: the effects' data, the lookup, where each reader applies it;
- the rounding and the steps;
- the repairs' rate and price;
- the tests (names);
- what M10-J2 must test with real data;
- the checks (each, green or not).
