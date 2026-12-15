# Task M13-RB: research buttons, one rule for every faction: a queued one-off or last level leaves the panel

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); read only the design section named below; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad819a79c296df8af/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
A research building's panel shows each level line's next level, and each one-off, on its key. Today, while that level or one-off is queued or in progress at any of the player's buildings, the key shows it as `In progress` (`PanelCommand::Researching`, greyed). The design now has one rule for every faction:
- **A line with levels left** shows its next level **after** the one under way, greyed while that one is queued or in progress (the gate's reason), pressable once it completes: Level 1 completed and Level 2 queued, the key shows Level 3, greyed; Level 2 completes, Level 3 can be queued.
- **A one-off, or a line's last level, leaves the panel once queued**, and stays gone once completed; **cancelling it brings it back**.
- Unmet requirements still grey with their reason. The same at every building of the type, since research under way counts at any of the player's buildings.

## The design (cite locations, never quote)
Design root: `/home/iv/dev/space_crystals/artifacts/designer/design/`: `core/tech_and_research.md > Research > Research buttons` (the rule; the buildings' panel lines were reworded to match). The change entry's Verification: `/home/iv/dev/space_crystals/artifacts/designer/changes/0666-q0265-research-buttons.md`.

## The map (on master)
- **The key:** `Conditions::key` (`crates/game/src/command_ui/interface/conditions.rs`, about lines 538 to 563): it finds the line's first technology the gate doesn't refuse as completed (`Reject::Researched`), and shows `PanelCommand::Researching` while the gate refuses it as `Reject::ResearchUnderWay`. The new rule: the first technology neither completed nor under way, and nothing when there is none. Check what the gate answers for a level whose previous level is under way, and that its greyed reason reads well (`crates/game/src/command_ui/feedback.rs`, `requires_tech_text` and its kin); say what it shows in your report.
- **`PanelCommand::Researching`** (`commands.rs`, `commands/table.rs`, `templates/offers.rs`, the `WhyUnavailable` arm in `conditions.rs` about line 697): if nothing shows it any more, remove it and its arms.
- **Docs that describe the old display:** the templates' module docs (`templates/cults/temple.rs` and the other research templates: `grep -rln -E 'In progress|Researching' crates/game/src`), `docs/playtest/controls.md` (generated: regenerate it), `docs/architecture/client-architecture-command-ui.md`.
- **Tests that expect the old display:** `grep -rln -E 'Researching|In progress' crates/game/src --include=*.rs | grep tests` (the GDO's Arsenal, Career Campus and Propulsion Labs, the Cults' Temple and Scrap Hangar, the Syndicate's research buildings).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The rule** in `Conditions::key`, and `Researching` removed if unused.
2. **Tests:** every test that expected `In progress` now expects the rule (change each one's name and doc to what it shows); a test per the Verification, at a GDO, a Syndicate and a Cults building: a one-off queued leaves the panel at that building and at another of the same type, cancelled it returns; a line with Level 1 completed and Level 2 queued shows Level 3 greyed with its reason, pressable once Level 2 completes, gone once Level 3 is queued.
3. **Generated files:** the panels' snapshot (`SC_BLESS=1 cargo test -p space_crystals --lib -- snapshot`) and the playtest docs (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs`), if they move: check with `git diff --stat` and a grep of the diff that only research keys' lines moved.
4. **Docs** as in the map. Cite design locations; never quote them.

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` to the end (the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M14-R1** (the Colonists' research techs and their buildings' lists): `Tech`'s end, `crates/sim/src/defs/colonists/`, its `tech_label` arms in `commands/table.rs`, a client test of the Colonists' tech buildings, the panels' snapshot and `docs/playtest/controls.md` (the six Colonists research buildings gain their keys). Generated files merge when each phase regenerates its own lines.
- **M12-O2**, being merged by the Director: the sim only.

## Commit
One commit, `M13-RB: research buttons: a queued one-off or last level leaves the panel, a line shows the level after the one under way`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The sim** (the gate's answers stay as they are), **other panels' commands**, the computer player.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 7 lines:
- the rule's code, and whether `Researching` went;
- what a greyed next level's reason reads;
- the tests changed and added (names), each with what it shows;
- the checks (each, green or not).
