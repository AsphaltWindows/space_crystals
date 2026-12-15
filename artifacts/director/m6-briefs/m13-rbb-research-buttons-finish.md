# Task M13-RBb: research buttons: the build, the tests, the generated files, the checks (finishing M13-RB)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase's builds were stopped by the system before anything compiled: you have its map below, so read only the lines each fix needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time); let the compiler and the tests tell you what is wrong; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is short of memory: one cargo command at a time, never two, and wait for a build without editing meanwhile.** Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit (already rebased on master), seed your build cache from an idle one, and build, in the background:
`git cherry-pick 3f0c9e9ab && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/director-dylib/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

## Why
One rule for every faction's research buttons: a line shows its first level neither completed nor under way, greyed by the gate while the one before it is under way (its reason reads `Requires <previous level>`: the sim answers `Reject::RequiresTech(previous)`, `requires_tech_text` in `crates/game/src/command_ui/feedback.rs`), pressable once that one completes; a one-off, or a line whose levels are all completed or under way, shows nothing; cancelling brings it back. The earlier phase (M13-RB, commit `3f0c9e9ab`, now yours) wrote it all; **none of it has been compiled**:
- **The rule:** `Conditions::key` (`crates/game/src/command_ui/interface/conditions.rs`). `PanelCommand::Researching` removed everywhere (`commands.rs`, its row in `commands/table.rs`, the arms in `templates/offers.rs`, the `WhyUnavailable` arm in `conditions.rs`); `IN_PROGRESS_TEXT` stays (the gate's `ResearchUnderWay` still maps to it in `reject_text`).
- **Tests edited:** `crates/game/src/command_ui/interface/tests/{temple,arsenal,career_campus,propulsion_labs,cults,syndicate}.rs`: `a_key_shows_its_lines_next_level_after_the_one_under_way`, `a_one_offs_key_is_gone_once_it_is_queued_or_researched` (a second Campus, the key back on cancelling), the Propulsion Labs' keys test and `x_takes_the_queued_level_off_with_its_full_refund` (Q shows Level 2 greyed), the Scrap Hangar's one-off gone at two Hangars and back on cancelling, `a_queued_one_off_leaves_every_optics_labs_panel_and_a_line_shows_its_next_level`; `crates/game/tests/commands/temple.rs` and its line in `main.rs` (after Q, Level 2 greyed, `Requires Enhanced Constitution Level 1`).
- **Docs edited:** the research templates' module docs, `Conditions::key`'s, `names.rs`, `docs/architecture/client-architecture-command-ui.md`. Not yet: `docs/architecture/sim-scenarios-and-tests-systems.md` (about line 277, Q's research "In progress").
- **Likely build errors:** unused imports and variables: `Disabled` and `Common` in `career_campus.rs`, `w` and `e` in the Propulsion Labs test, `Selection` and `id` in the new tests, maybe `Tech` in `commands.rs`; a leftover reference to `Researching`.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `core/tech_and_research.md > Research > Research buttons`. The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0666-q0265-research-buttons.md`.

## Goal, in this order (amend the commit after each step)
1. **The build passes.**
2. **The tests pass**, each showing what its name says: `cargo test -p space_crystals --lib -- interface::tests`, then `cargo test -p space_crystals --test commands`. Where a test is wrong, fix the test; where the code is wrong, fix the code and say so.
3. **Generated files:** the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`), if they move: check with `git diff --stat` and a grep of the diff that only research keys' lines moved.
4. **Docs:** the line in `sim-scenarios-and-tests-systems.md`. Cite design locations; never quote them.
5. **The commit:** amend it, its subject `M13-RB: research buttons: a queued one-off or last level leaves the panel, a line shows the level after the one under way` (without `WIP`), its message ending as it does.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M14-R1b**, finishing the Colonists' research: `crates/sim` (`defs/research.rs`, `defs/colonists/`), `tech_label`'s arms in `commands/table.rs`, a client test of the Colonists' tech buildings, the panels' snapshot and `docs/playtest/controls.md` (the six Colonists research buildings gain their keys). Generated files merge when each phase regenerates its own lines: regenerate yours, never edit them by hand.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit (the cherry-picked one, amended: it is yours now). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The sim** (the gate's answers stay as they are), **other panels' commands**, the computer player.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- what the build needed, and any fault the tests found in the code (with its fix);
- the tests (names), each with what it shows;
- the generated files (moved or not);
- the checks (each, green or not).
