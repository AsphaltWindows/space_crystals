# Task M10-A: general technologies (a refactor): research for any faction's structure

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` beyond its core sections, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a66a364042dd100e5/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10 builds the GDO's research (design changes 0594 to 0598: the Arsenal's three level lines, the Career Campus's three one-off technologies) on the research the Cults' Temple has had since M4. Today that research is the Cults' alone. This phase makes it general **without changing any behaviour**. Later phases add the effect kinds (M10-B to F), the client's research panel (M10-G) and the GDO's technologies (M10-H, J). The milestone's plan is `/home/iv/dev/space_crystals/artifacts/director/m10-plan.md`: read its head (the Director's amendments) and its sections 2.1, 2.2 and 6 only.

## The design (cite locations, never quote)
- `core/tech_and_research.md > Research` (Shared Rules 1 to 8) and `> Research Prerequisites`.
- `factions/gdo/structures/arsenal.md > Research` and `factions/gdo/structures/career_campus.md > Research`, only to see what the data must hold later: a price in Space Crystals **and Supplies**, a time, the previous level and required structures, and one-off technologies that belong to no line.
- `factions/gdo/overview.md` (its power rules): every building with negative Power runs at the speed ratio. An unstaffed producer already advances at its owner's power speed (`Sim::step_production`, `crates/sim/src/sim/producers/step.rs`, about line 98), so GDO research will slow with low Power without new code. Confirm it, and say so in your report.

## The code today
- `crates/sim/src/defs/cults/research.rs`: `Tech` (four fieldless variants, hashed by their place in the list, saved by name), `ResearchLine`, `TechDef`, and `Tech::def()` reading `rules().factions.cults.techs` (`CultsRules::techs`, a `ruleset/table.rs` table).
- `crates/sim/src/defs/structures/research.rs`: `ResearchDef { techs, queue }` on `StructureDef::research`.
- `crates/sim/src/sim/producers/research.rs`: `plan_research` (the gate), `research_site`, `next_tech`, `complete_research`.
- `crates/sim/src/production/queue.rs`: `QueueEntry::Research`: its frames, cost, `supplies` (0 for research today), hash.
- `crates/sim/src/augmentation/levels.rs`: `Levels::of` reads a tech's line and level; the `Research` view.
- `crates/sim/src/ruleset/check.rs` (the ruleset's checks), `crates/sim/src/defs/tests/research.rs`, `crates/sim/src/testing/invariants/research.rs`, `crates/sim/tests/research/`.
- The client reads techs in `crates/game/src/command_ui/interface/templates/cults/temple.rs`, `templates/parts.rs` (the research part), `templates/offers.rs` and `conditions.rs`. The data export (`crates/game/src/data.rs`, `--export-data`) writes the rules.
- **Rulesets in tests:** the current ruleset is the process's (`crates/sim/src/ruleset.rs`, module docs). Only `crates/sim/tests/rules.rs` installs other rulesets, its tests serialized by its `one_at_a_time` lock. A test that needs a tech with other numbers goes there, or is a unit test of a function that takes the `TechDef` (or its numbers) as an argument. **No test-only `Tech` variants**: they would shift the discriminants between test and release builds.

## Goal, in this order (amend after each)
1. **One shared technology list.** Move `Tech`, `TechDef` and the line type (`ResearchLine`, renamed `Line` if that reads better) to `crates/sim/src/defs/research.rs`, re-exported where `defs::Tech` is used today. Move the table out of `CultsRules` into the shared rules, one table of all techs, with `Tech::def()` keeping its signature. `Tech` stays one fieldless enum, **append-only**. Add a test that pins the Cults' four at discriminants 0 to 3 and at their saved names.
2. **`TechDef` for any faction:**
   - `supplies`, a Supplies price (0 for the Cults');
   - `line: Option<…>` (a one-off technology has none), with its level;
   - lines that work for any faction: `next_tech` (a line's next level) and the line's list of techs return slices, not the Cults' fixed `[Tech; 2]`.

   **Don't add an effects field**: the first effect phase that needs one (M10-E) adds it. The Cults' Augmentation amounts keep following the line and level as they do now.
3. **Supplies in the gate.** `Sim::plan_research` checks the Supplies after the Space Crystals. It refuses as production refuses a unit whose Supplies the player lacks (find which `Reject` that is: `Reject::InsufficientSupplies` exists) and charges them when queued. `QueueEntry::supplies` returns the tech's, so cancelling (X) and the structure's destruction refund them through the queue engine, as for units.
4. **Checks.** `Ruleset::check` (`ruleset/check.rs`) refuses:
   - a `requires` that isn't the previous level of the same line;
   - a line whose levels are out of order;
   - a tech that no structure offers.

   Add whichever of these it doesn't already make, each with a test.
5. **Tests** of what's new, on test numbers (see "Rulesets in tests"):
   - a tech with a Supplies price is refused while the player's Supplies are short;
   - it is charged when queued, and refunded by X and by the structure's destruction;
   - a one-off tech (no line) queues and completes.

   If a research structure that holds no staff can't be made in a test today, say what's missing rather than building content.
6. **Docs:** where `docs/architecture/*.md` describes research (`grep -ln -i research docs/architecture`), bring it up to date. Cite design locations; never quote them.

## Behaviour: none changes
- No golden moves: `cargo test --workspace --test sim_golden`, all 61 passing **without re-blessing**.
- The Temple's panel and its snapshot are unchanged.
- The state hash of a game with Cults research is unchanged (the goldens show it).
- **Files:** if the moved table changes the layout of an exported rules file or of a saved ruleset, keep old files loading with serde aliases or defaults if that's cheap; else say what breaks.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
Nothing: M10-B and M10-G start from your commit.

## Commit
One commit, `M10-A: general technologies: research for any faction's structure (a refactor)`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design.** A gap goes in your report.
- **Scope.** No GDO technologies (M10-H, J), no effect kinds (M10-B to F), no client panel work beyond keeping the client compiling (M10-G), and no AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines:
- the shape: where the technologies, the lines and the table live now, and what `TechDef` holds;
- the Supplies gate and its refunds;
- the checks added;
- the tests (names);
- the power ratio on research, confirmed or not;
- any file layout that changed;
- the checks (each, green or not).
