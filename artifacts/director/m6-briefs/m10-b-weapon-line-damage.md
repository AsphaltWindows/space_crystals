# Task M10-B: weapon-line damage (a mechanic): research raises a weapon's damage by level

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` beyond its core sections, the Director's `plan.md` or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aac136ed9442f8f59/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 builds the GDO's research (design changes 0594 to 0598). M10-A made technologies general: one shared list (`crates/sim/src/defs/research.rs`: `Tech`, `ResearchLine`, `TechDef`, the table `Ruleset::techs`). This phase adds the first effect kind: **a weapon line**. Each completed level of a line raises the damage of every weapon that follows it, for the researching player's units, existing and future. The data (which weapons follow which line, by how much) comes in M10-H1 with the Arsenal's technologies; this phase builds the mechanism and unit-tests it with test values. The milestone's plan is `/home/iv/dev/space_crystals/artifacts/director/m10-plan.md`: read its head (the Director's amendments: they override the body), then sections 2.3.1, 2.4 and decisions T4, T5, T6.

## The design (cite locations, never quote)
- `factions/gdo/structures/arsenal.md > Research`: the Missile Weapons and Barrel Weapons lines and their per-level table.
- The GDO units' "Research upgrades" sections, only for the data's shape. Each weapon gets its own amount per level. The Rocketman's normal and locked missiles both follow Missile Weapons. The Twister's machine gun follows Barrel Weapons, its mines nothing. Drones follow nothing.
- `systems/combat.md`: where a flat bonus applies; AoEDamage (an area weapon's bonus raises its **total** Damage over the circle); damage by distance (a flat research bonus applies after the distance falloff and before armour: design change 0540).
- `core/tech_and_research.md > Research > Shared Rules` (rule 1: existing and future units), and `core/game_rules.md > On Defeat` (a defeated player's research is frozen and keeps applying to their former units, Q0142).
- Change entry 0594 (`/home/iv/dev/space_crystals/artifacts/designer/changes/0594-gdo-arsenal-research.md`): its Implementation impact and Verification.

## The code today
- `crates/sim/src/combat.rs`: `combat::weapons(o, research: Research, slots)` (about line 194). It copies a unit's weapons and adjusts the copy for its Augmentation and its buffs. It returns early when a unit has neither.
- `crates/sim/src/defs/units/attack.rs`: `AttackAttrs` (about line 69): `damage: f32`, `falloff: Option<Falloff>`, `surge`, `hit_count` and the rest.
- `crates/sim/src/augmentation/levels.rs`:
  - `Levels`, the Cults' two lines;
  - `Levels::of`, a player's levels from their techs;
  - the `Research` view, with `Research::at(levels)` for tests: everyone at given levels.
- Where a hit's damage is taken: `Shooter::damage`, area blasts (`phases/effects.rs`), projectiles (`combat/projectiles.rs`, about line 118, damage taken at launch). Mines (`combat/mines.rs`) read their own def's damage.
- Neutral units: `economy/defeat.rs`' `to_neutral` sets `Object::kept_research` (the former owner) only for augmented units. The research lookup is `o.owner.or(o.kept_research)` (`levels.rs`, about line 123). `kept_research` is hashed while set. Invariant A1 is in `testing/invariants/augmentations.rs`.
- The ruleset is the process's: tests don't install rulesets except in `crates/sim/tests/rules.rs` (`crates/sim/src/ruleset.rs`, module docs). Unit-test the mechanism with test values: an `AttackAttrs` literal with an upgrade, and `Research::at(..)`.

## Goal, in this order (amend after each)
1. **Line levels for any line.** The `Research` view gives a unit's owner's completed level in any `ResearchLine`, the Cults' two and every line added later. Generalize `Levels`, or add a sibling summary that `Levels` reads its two from. The Cults' Augmentation amounts must stay exactly as they are.
   - **Cost:** this sits in the combat step's hot loop. Look up the summary only for a unit whose weapons follow a line (or that has an Augmentation), with an early return on the def data first (T4).
2. **The data:** `AttackAttrs` gains `upgrade: Option<WeaponUpgrade { line: ResearchLine, per_level: f32 }>` (names yours), `None` on every weapon today.
3. **The effect:** `combat::weapons` raises the copy's `damage` by `per_level × level`.
   - A falloff weapon's floor rises by the same, so the bonus lands after the falloff (T5).
   - An area weapon's bonus raises its total over the circle: find how area damage is represented and apply the bonus to the total.
   - A surge or ramp multiplies the upgraded value, if such a weapon exists.
4. **Projectiles** keep the damage they were launched with (T6). Confirm it, and say so.
5. **Neutral units.** `to_neutral` also keeps the former owner for a unit whose weapon follows a line in which that owner has a level. Games without research must hash exactly as before. Widen invariant A1 to match.
6. **Checks:** `Ruleset::check` refuses a negative `per_level`.
7. **Tests**, unit tests with test values. Each shows one thing:
   - a single-target weapon +`per_level × level`;
   - an area weapon's total;
   - a falloff weapon at point blank and at its maximum range;
   - a weapon without an upgrade unchanged;
   - a unit whose owner has no level unchanged;
   - the predicate that keeps a neutral unit's research.

   What needs real data (an end-to-end hit, a projectile in flight across a completed level) goes in your report for M10-H1.
8. **Docs:** `docs/architecture/combat.md` (and the research part of whichever doc M10-A updated). Cite design locations; never quote them.

## Behaviour: none changes
No weapon has an upgrade yet, so no golden moves: `cargo test --workspace --test sim_golden`, all 61 passing **without re-blessing**. If one moves, stop and report its name and the first tick it differs.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-E** (work speed and repair price): `crates/sim/src/sim/sites.rs`, `sim/repairs.rs`, `hp_restoration/`, `stock.rs`, and `TechDef` (it adds an `effects` field). Keep out of those. It leaves `Levels` and the `Research` view's line levels to you.

## Commit
One commit, `M10-B: weapon-line damage: research raises a weapon's damage by level`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope.** No GDO technologies or unit data (M10-H1), no client work, no AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the shape: the line levels, the weapon's data, where the bonus is applied;
- area and falloff weapons, projectiles;
- neutral units;
- the tests (names);
- what M10-H1 must test with real data;
- the checks (each, green or not).
