# Task M10-B2: finish M10-B (weapon-line damage): the docs and the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in M10-B's commit (`83a12670`, marked WIP), seed your build cache from its worktree (idle, built at that commit), and format, in the background:
`git cherry-pick 83a12670 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a2c47937c8333e784/target target && cargo fmt --all && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where M10-B stopped
The code is done, and its new tests pass. The workspace builds with all targets and no warnings.
- **Line levels:** `augmentation::LineLevels`, one level per `ResearchLine`. `Levels::of` reads the Cults' two through `Levels::of_lines`. The `Research` view stores `LineLevels`, with `Research::at_lines`, `lines` and `lines_of`.
- **The data:** `AttackAttrs::upgrade: Option<WeaponUpgrade { line, per_level }>`, `None` in `AttackAttrs::BASE` (`defs/units/attack.rs`).
- **The effect:** `crates/sim/src/combat/upgrades.rs` (`follows_a_line`, `raises`, `bonus`, `raised`).
  - `combat::weapons` looks up the owner's line levels only for a unit whose weapons follow a line.
  - The bonus goes on the weapon copy's `damage`, and on a falloff's `min_damage`, so it lands after the falloff. An area weapon's `damage` is its total.
  - Projectiles keep their launch damage.
- **Neutral units:** `economy::defeat::keeps_research`; `to_neutral` takes the `Research` view. Invariant A1 is widened.
- **Checks:** `Ruleset::check` refuses a negative or NaN `per_level`, and an upgrade on a surge attack.
- **Tests:** in `combat/upgrades/tests.rs` (six); `ruleset::check::tests::an_upgrade_adds_no_less_than_nothing_to_an_attack_without_surges`; `invariants_state::research_kept_by_a_unit_whose_stats_don_t_follow_it_breaks_a1` (in `sim_game`).

The phase's design locations: `factions/gdo/structures/arsenal.md > Research`, `systems/combat.md` (AoEDamage, damage by distance), `core/tech_and_research.md > Research > Shared Rules`, `core/game_rules.md > On Defeat`, change entry 0594. Cite them; never quote them.

## Goal, in this order (amend after each)
1. **Docs** (cite design locations, never quote):
   - `docs/architecture/combat.md`: about line 42, it says a research bonus goes in `Shooter::damage`. It now goes in the `combat::weapons` copy (`combat/upgrades.rs`). Add a short paragraph on weapon upgrades near "The weapons in hand" (about line 58): the data, where the bonus lands (after the falloff; an area weapon's total; a ramp multiplies it; a projectile keeps its launch damage), and the cost rule (looked up only for a unit whose weapons follow a line).
   - `docs/architecture/object-model-state.md`, about lines 64 to 71: `LineLevels`, `Research::lines`, and `kept_research` set through `keeps_research`.
2. **The checks**, below. Fix what fails without changing what the code does. If a golden moves, stop and report its name and the first tick it differs; don't re-bless (no weapon has an upgrade yet, so none should).

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-E2** (work speed and repair price): `defs/research.rs` (`TechDef::effects`, `Effect`, `Job`, `Ratio`), `work_speed.rs`, `sim/sites.rs`, `sim/repairs.rs`, `hp_restoration/`, `stock.rs`, `ruleset/check.rs`' `tech_bounds`, `docs/architecture/production.md`, `economy.md`, `tick-pipeline.md`. Keep out of those.

## Commit
Amend M10-B's commit. Its subject at the end: `M10-B: weapon-line damage: research raises a weapon's damage by level`, with ` WIP` dropped only when every check is green. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design**; GDO technologies or unit data (M10-H1); client work; AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). No interactive git; amend only M10-B's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 5 lines:
- the docs changed;
- the fixes the checks needed;
- the checks (each, green or not);
- anything left.
