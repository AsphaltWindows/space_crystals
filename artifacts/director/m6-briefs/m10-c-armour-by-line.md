# Task M10-C: armour by line (a mechanic): research raises a unit's armour by level

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` beyond its core sections, the Director's `plan.md` or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a07477bf6b4ff910e/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 builds the GDO's research (design changes 0594 to 0598).
- **Already built:** M10-A made technologies general (`crates/sim/src/defs/research.rs`); M10-B added weapon lines. A player's completed level in each line is `augmentation::LineLevels`, read through the `Research` view (`Research::lines`, `lines_of`), and a weapon follows a line through `AttackAttrs::upgrade` (`combat/upgrades.rs`).
- **This phase:** the second line effect, **armour**. Each completed level of a line raises the armour of every unit type that follows it, for the researching player's units, existing and future.
- **Later:** the data (Field Armor on the GDO's infantry) comes in M10-H2. This phase builds the mechanism and unit-tests it with test values.

The milestone's plan is `/home/iv/dev/space_crystals/artifacts/director/m10-plan.md`: read its head (the Director's amendments override the body), then section 2.3.2.

## The design (cite locations, never quote)
- `factions/gdo/structures/arsenal.md > Research > Field Armor`, and its per-level table (`> Costs`): +1 PointArmor and +1 FullArmor per level.
- `systems/combat.md`: PointArmor against single-target hits, FullArmor against area damage.
- `core/tech_and_research.md > Research > Shared Rules` (rule 1); `core/game_rules.md > On Defeat` (a defeated player's research is frozen and keeps applying to their former units).
- Change entry 0594 (`/home/iv/dev/space_crystals/artifacts/designer/changes/0594-gdo-arsenal-research.md`).

## The code today
- `Object::armor()` (`crates/sim/src/popup.rs`, about line 144) returns the type's `ObjectDef::armor` (`Armor { point, full }`, `defs.rs` about line 491), or a fully lowered pop-up turret's own `lowered_armor`. It is what every hit meets: it is called from `Targets::snapshot` (`combat/targeting.rs`, about line 232), from the combat step (`combat/step.rs`, about line 89), which has the `Research` view. Find every other caller.
- `ObjectDef` literals end in `..ObjectDef::NONE`, so a new field needs one default there.
- `economy::defeat::keeps_research(o, lines)` (M10-B) decides whether a unit going neutral keeps its former owner's research (`Object::kept_research`). Invariant A1 (`testing/invariants/augmentations.rs`) checks it.
- The ruleset is the process's: tests don't install rulesets except in `crates/sim/tests/rules.rs`. Unit-test with test values: an `ObjectDef`-like armour upgrade and `Research::at_lines(..)` (or `LineLevels::with`). `ResearchLine` has only the Cults' two lines in your worktree (M10-H1, beside you, adds the GDO's): use one of them as a test line.

## Goal, in this order (amend after each)
1. **The data:** `ObjectDef` gains `armor_upgrade: Option<ArmorUpgrade { line: ResearchLine, per_level: Armor }>` (names yours), `None` in `ObjectDef::NONE`.
2. **The effect:** the armour a hit meets is the type's plus `per_level × level` (both PointArmor and FullArmor) at the owner's level in that line, for a unit whose owner (or kept research) has one.
   - A lowered pop-up turret keeps its own `lowered_armor`.
   - Cost: look the levels up only for a unit whose type has an armour upgrade (a check on the def data first), as M10-B does for weapons.
3. **Neutral units:** `keeps_research` also keeps a unit whose type's armour its owner's levels raise. Games without research must hash exactly as before. Widen invariant A1 to match.
4. **Checks:** `Ruleset::check` refuses a negative or NaN `per_level`.
5. **Tests** with test values. Each shows one thing:
   - a single-target hit takes `per_level.point × level` less;
   - an area hit meets the raised FullArmor;
   - a type without an upgrade is unchanged;
   - an owner without a level is unchanged;
   - a lowered pop-up keeps its own armour, if testable;
   - a neutral unit keeps the armour its research gave it.
6. **Docs:** `docs/architecture/combat.md` (armour, beside M10-B's weapon upgrades paragraph if it has landed in your worktree, else a short paragraph of its own) and `docs/architecture/object-model-state.md` (`keeps_research`). Cite design locations; never quote them.

## Behaviour: none changes
No type has an armour upgrade yet, so no golden moves: `cargo test --workspace --test sim_golden`, all 61 passing **without re-blessing**. If one moves, stop and report its name and the first tick it differs.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-H1** (the Arsenal's content): `defs/research.rs` (new `Tech` variants and lines), `defs/gdo/` (the techs, the Arsenal, the GDO units' weapons), `crates/game/` (the panel), `crates/sim/tests/` (new research tests). Keep out of those: no GDO unit data, no client work.

## Commit
One commit, `M10-C: armour by line: research raises a unit's armour by level`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope.** No GDO technologies or unit data (M10-H1, H2), no client work, no AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the shape: the data, where the armour is raised, the cost check;
- neutral units;
- the tests (names);
- what M10-H2 must test with real data;
- the checks (each, green or not).
