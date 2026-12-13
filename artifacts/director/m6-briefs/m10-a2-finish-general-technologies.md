# Task M10-A2: finish M10-A (general technologies, a refactor): compile, the tests, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in M10-A's work in progress (one commit, `cdedbd3b`), seed your build cache from its worktree (idle, built just before its last edits), and build, in the background:
`git cherry-pick cdedbd3b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a47695402a5a1c7f6/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where M10-A stopped
**Done and checked:**
- One shared technology list in `crates/sim/src/defs/research.rs` (`Tech`, `ResearchLine`, `TechDef`, `Techs`, `TECHS`), re-exported from `crate::defs`, the table as `Ruleset::techs`.
- `TechDef { name, line: Option<ResearchLine>, level (0 for a one-off), cost, supplies, frames, requires, requires_structures }`.
- `ResearchLine::techs()` returns a slice; `Tech::line_techs()`; `next_tech` from the slice; `Level::of_number`; `Levels::of` and `complete_research` skip a one-off.
- Tests `saved_names_and_hashes_stay` and `lines_list_their_levels_in_order`.
- The data export's new `defs/techs/<tech>.json`.
- The workspace built and `ruleset::tests` passed **before** the steps below were written.

**Written, never compiled:**
- **The Supplies gate:** `Sim::plan_research` (`crates/sim/src/sim/producers/research.rs`) refuses with `Reject::InsufficientSupplies` after the crystals check, and `QueueEntry::supplies` (`crates/sim/src/production/queue.rs`) returns the tech's. The queue engine's charge, cancel and destruction already move an entry's Supplies.
- **`tech_bounds`** (`crates/sim/src/ruleset/check.rs`, called from `bounds`) refuses: a tech whose `line` isn't the line that lists it; a level that isn't its place in its line (0 for a one-off); a `requires` that isn't the previous level; a tech no structure type offers.

The phase's design locations: `core/tech_and_research.md > Research` (Shared Rules 2, 4, 5, 6, 7) and `> Research Prerequisites`. Cite them; never quote them.

## Goal, in this order (amend after each)
1. **Compile** the steps above and fix what fails, without changing what they do.
2. **`tech_bounds`' tests** in `crates/sim/src/ruleset/check/tests.rs`, with its `checked(&|r| ...)` helper: one per refusal. Mention the four checks in `check.rs`' module docs (about line 12).
3. **The Supplies tests** in `crates/sim/tests/rules.rs`, under its `one_at_a_time` lock. Use a `DebugCommand::SetRules` whose ruleset gives `Tech::EnhancedConstitutionL1` a Supplies price (`rules.techs.get_mut(..).supplies = N`), on a Cults Temple. Set the player's Supplies with `DebugCommand::SetResources`. Show:
   - the refusal while the Supplies are short;
   - the charge when queued;
   - the full refund by X (Cancel Upgrade);
   - the full refund by the Temple's destruction.

   No staff is needed to queue or refund.
4. **A one-off technology** can't be made in a test today: `line` is structure, so `SetRules` refuses `line: None`, and a type can't gain `research`. Unit-test what you can without one: `Levels::of` skipping a tech with no line, and `complete_research` changing no unit for one, if either takes its inputs as arguments. Otherwise say so; the GDO's one-offs (M10-J) will test them end to end.
5. **Docs** (cite design locations, never quote):
   - `docs/architecture/production.md`, about lines 308 to 330: the shared list, a tech's Supplies, the gate, the checks;
   - `docs/architecture/tunables.md`, lines 13 and 17: the table moved from the Cults' faction rules to `Ruleset::techs`;
   - `docs/architecture/commands-events-replays.md`, lines 94 and 95: research's `InsufficientSupplies`;
   - the data files' docs (`crates/game/src/data.rs` and `data/layout.rs` module docs, and `docs/tuning.md` if it names where the techs' numbers live): the new `defs/techs/<tech>.json`, with its `supplies`.
6. **The checks**, below.

## Behaviour: none changes
- No golden moves: `cargo test --workspace --test sim_golden`, all 61 passing **without re-blessing**. If one moves, stop and report its name and the first tick it differs.
- The Temple's panel and its snapshot stay as they are.
- **Known and accepted (the Director):** the rules JSON's layout changed (techs at the top level). A tuning directory with techs in `defs/cults.json`, and a save of a tuned game (its embedded ruleset), no longer load. Built-in saves and the goldens are unaffected.

## Checks, once each at the end
`cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
Nothing.

## Commit
Amend M10-A's commit as you go. Its subject at the end: `M10-A: general technologies: research for any faction's structure (a refactor)`, with ` WIP` dropped only when every check is green. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design**; GDO technologies (M10-H, J); effect kinds (M10-B to F); client panel work beyond keeping it compiling (M10-G); AI work beyond keeping `crates/ai` compiling.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so). To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only M10-A's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the compile fixes, if any;
- the tests added (names), each with what it shows;
- the one-off's fate;
- the docs changed;
- the checks (each, green or not);
- anything left.
