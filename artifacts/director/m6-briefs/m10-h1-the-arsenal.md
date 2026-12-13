# Task M10-H1: the Arsenal's research (content): its three lines, its panel, and the GDO's weapons following Missile and Barrel Weapons

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` beyond its core sections, the Director's `plan.md` or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab76e88c762700a51/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 builds the GDO's research (design changes 0594 to 0598). The mechanisms exist:
- **Technologies for any faction** (M10-A): `crates/sim/src/defs/research.rs` (`Tech`, append-only; `ResearchLine` with `techs()`; `TechDef { name, line, level, cost, supplies, frames, requires, requires_structures, effects }`; the table `Ruleset::techs`), a structure researching through `StructureDef::research` (`ResearchDef { techs, queue }`, with a `ProductionDef` that makes no unit, as the Cults' Temple has), the gate refusing a short bank in crystals then Supplies.
- **Weapon lines** (M10-B): a weapon follows a line through `AttackAttrs::upgrade: Option<WeaponUpgrade { line, per_level }>` (`defs/units/attack.rs`; `combat/upgrades.rs`), and a player's completed level in each line is `augmentation::LineLevels`.

This phase is the **content**: the Arsenal researches its three lines, the GDO's missile and barrel weapons follow theirs, and the panel shows it all. After it, a player can build an Arsenal, research Missile Weapons 1, and see every Raptor hit for 16 instead of 14. The milestone's plan is `/home/iv/dev/space_crystals/artifacts/director/m10-plan.md`: read its head only (the Director's amendments).

## The design (cite locations, never quote)
- `factions/gdo/structures/arsenal.md > Research`, all of it:
  - the three lines and which weapons follow them (`> Missile Weapons`, `> Barrel Weapons`, `> Field Armor`, `> Not upgraded here`);
  - `> Level requirements`;
  - `> Costs`: the prices and times, the same for all three lines, and the per-level bonus table;
  - `> Panel`.
- Each listed unit's "Research upgrades" section (`grep -ln 'Research upgrades' /home/iv/dev/space_crystals/artifacts/designer/design/factions/gdo -r`).
- `core/tech_and_research.md > Research` (Shared Rules, Research Prerequisites, the Counting Rule).
- Change entry 0594 (`/home/iv/dev/space_crystals/artifacts/designer/changes/0594-gdo-arsenal-research.md`): its Verification.
- `factions/gdo/overview.md` (Power): the Arsenal draws Power −20, so its research runs at the speed ratio under low Power, as any GDO producer does (already true in `Sim::step_production`).

## Goal, in this order (amend after each)
1. **The technologies.** Append nine `Tech` variants after the Cults' four, in the design's order: Missile Weapons 1 to 3, Barrel Weapons 1 to 3, Field Armor 1 to 3.
   - Add three `ResearchLine` variants listing them.
   - Put their `TechDef`s in a new `crates/sim/src/defs/gdo/research.rs`, with the design's prices, Supplies, times, previous levels and required structures (`> Level requirements`). Level 1 needs only the Arsenal.
   - Extend the pinning test (`saved_names_and_hashes_stay`, `defs/research.rs`) to the nine, so their places and saved names are fixed from now on.
   - Field Armor's levels have no effect until M10-H2 (armour by line is M10-C, beside you). They are researchable now so that the panel is whole.
2. **The Arsenal researches.** Its def (`defs/gdo/structures/`) gets `research` (the nine techs, its queue: find the design's number, or the 5 that change entry 0594 gives) and a `ProductionDef` that makes no unit, as the Temple's. The ruleset's checks (`ruleset/check.rs`) must pass.
3. **The weapons.** `upgrade: Some(WeaponUpgrade { line, per_level })` on each weapon the table lists:
   - **Missile Weapons:** the Rocketman (its normal missile; its Target Lock missiles are built from the same copy, so check they rise too), Raptor, Hornet, Dragonfly, Missile Turret;
   - **Barrel Weapons:** the Peacekeeper (both forms), the Twister's machine gun (not its mines), the Artillery Rig.

   Drones and mines get none. Use the per-level numbers from the table.
4. **The client** (`crates/game/src/command_ui/interface/`):
   - **The panel.** The research part (`templates/parts.rs`' `research`) already puts each line's first level in Q, W, E and Cancel in X. Check the Arsenal's panel shows the line's next level, greyed with its reason ("Requires …" while a required structure is missing, In progress while the previous level is queued or under way), as `> Panel` says.
   - **The labels:** each tech's label (`commands/table.rs`' `tech_label`).
   - **The price:** a research key's price with its Supplies (`conditions.rs`, about line 303, crystals only today; `BuildPrice` already has Supplies).
   - **The snapshot:** update the panel snapshot (`interface/tests/panels.snapshot.txt`) for the Arsenal, and nothing else in it.
5. **Tests with the real data** (sim tests in `crates/sim/tests/`, beside the existing research tests; give the GDO side power, e.g. its Deployment Center or Generators, else its research stands still):
   - Missile Weapons 1 queued at an Arsenal completes after its 960 frames, and an **existing** Raptor's hit goes from 14 to 16, and a new Raptor's too;
   - level 2 refused without a Supply Tower (`Reject::Requires`), and for Supplies while short; with both, it queues; X refunds crystals and Supplies; the Arsenal's destruction refunds them;
   - under low Power the research runs at the speed ratio;
   - the Rocketman's area total rises by 4, its Target Lock missiles too; the Artillery Rig's total by 30;
   - the Twister's machine gun rises by 1, while its mines and the Drone Operator's drones stay unchanged;
   - a projectile in flight when a level completes keeps its launch damage;
   - a Rocketman inside a Bunker fires with its line's bonus;
   - a defeated GDO player's neutral Raptor keeps its bonus, and still does after a save and load.

   Client tests: the Arsenal's panel (the labels; the next level after one completes; "Requires …" greyed; the price with Supplies).
6. **Docs:** where `docs/architecture/*.md` lists what researches (the Research bullet of `production.md`). Cite design locations; never quote them.

## Goldens
`cargo test --workspace --test sim_golden`. A golden with an Arsenal may move only because the Arsenal now carries a research queue in its state. For such a golden:
- check its asserts still hold (the same events at the same ticks);
- re-bless it alone (`SC_BLESS=1 cargo test --workspace --test sim_golden <its test>`);
- name it in your commit's body and your report.

Any other move: stop and report its name and the first tick it differs.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-C** (armour by line): `ObjectDef` (`defs.rs`), `popup.rs`, `combat/targeting.rs`, `combat/step.rs`, `economy/defeat.rs`, `testing/invariants/augmentations.rs`, `ruleset/check.rs`' armour check. Keep out of those. Put no armour data on any unit (M10-H2).

## Commit
One commit, `M10-H1: the Arsenal's research: its three lines, its panel, and the GDO's weapons following Missile and Barrel Weapons`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope.** No armour data (M10-H2), no Career Campus (M10-J), no effect kinds of your own, no AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the techs and the Arsenal (its queue);
- the weapons given upgrades;
- the client;
- the tests (names), each with what it shows;
- goldens re-blessed and why;
- the checks (each, green or not).
