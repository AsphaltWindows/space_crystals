# Task MC-2c: no history in the playtest guides or in names (finishing MC-2b)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in MC-2b's three WIP commits as one change, uncommitted, seed your build cache from its worktree (built at its code) and run the check, in the background:
`git cherry-pick -n 668a4514c b8dafe11b 4dd4ee13a && git commit -q -m 'WIP MC-2b: no history in the playtest guides or in names' && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a030fe4223b9efeb9/target target && cargo test --workspace --test sim_game design_citations 2>&1 | grep -E 'test result|FAILED|panicked' | head -8`

## Why
The codebase's rule (`ARCHITECTURE.md`, the Comments bullets): a comment or a doc quotes no design text and records no history. It cites the design's location (`path/file.md > Section`) instead. The history check enforces it (`crates/sim/tests/design_citations/history.rs`), in comments, markdown paragraphs and string literals. It doesn't read the things below.
- **`docs/playtest/`**, skipped whole as "generated". Only two parts are generated, each between the markers the playtest docs test writes (`<!-- generated: NAME, begin; ... -->` to `<!-- generated: NAME, end -->`): `controls.md` lines 35 to 1412 and `placeholders.md` lines 19 to 614. The guides `m2.md` to `m6.md` are written by hand and full of history. Examples:
  - headings: "## The Arsenal and the Rocketman (slices M5-K and M5-S8, design changes 0356 and 0445)";
  - sections that list answered questions by number, with their change entries and slices: "Q0049 is answered by design change 0198 (it replaces 0197), built by slice M3-T: ...". The sections are `m2.md` 51, `m3.md` 108, `m4.md` 260, `m5.md` 371 and `m6.md` 321.
  There are about 80 question numbers and 60 entry numbers in all.
- **Names.** Four identifiers carry a change entry's number:
  - `BEFORE_0205` (`crates/sim/src/movement/drag/tests.rs` 18);
  - `STOPPED_BEFORE_0205` (`crates/sim/tests/movement_drag/main.rs` 46);
  - `a_unit_that_never_gets_on_follows_the_schedule_of_0024` (`crates/sim/src/mover/tests.rs` 197);
  - `hidden_expansions_0240` (`crates/sim/tests/builds/rules.rs` 149).
  The drag tests' messages compare against the drag "before": "less drift than before" (`drag/tests.rs` about 188), "it brakes earlier with its new drag" (about 197), "less drift with the new drag" (`movement_drag/flight.rs` about 143).
- **Quoted passages in string literals**: about 28 that the double-quote rule would find. The rule doesn't apply to literals, because some quote the game's own text.

## What is done (MC-2b's commits, now your one commit)
- **The check** (`crates/sim/tests/design_citations/history.rs`, `rule.rs`):
  - `history_files` reads the playtest guides with their generated parts blanked (`without_generated`);
  - `identifiers_with_entry_numbers` reads the code's identifiers;
  - `ruled_files` still skips `docs/playtest/` for the copies rules;
  - two planted tests.
- **The renames**: `WEAKER_DRONE`, `WEAKER_DRONE_STOPS` (messages "than the weaker drag"), `a_unit_that_never_gets_on_gives_up_on_the_stuck_schedule`, `a_hidden_expansion_blocks_its_tiles`. That last name is a guess: read the test's body and name it for what it checks. **None of them compiled yet.**
- **The guides**:
  - rewritten as lists of what to check: `m2.md` from 51, `m3.md` from 108, `m4.md` 99 to 110 and 115 to the end, `m5.md` from 371;
  - a cleaner (`target/clean.py` in MC-2b's worktree) stripped slice and entry notes from `m5.md` to `m14.md`, `controls.md`, `README.md`, `game-flow.md` and the hand-written top of `placeholders.md`, and put the game's own quoted text (a button's reason) in code spans;
  - the generated parts weren't touched;
  - dropped, the behaviour today unknown: the Q0178 to Q0184 items and the Q0177 detail in `m5.md`; dropped as history: `m4.md`'s agent-jam tables.
- **Left failing in `design_citations`**:
  1. `every_cited_design_path_exists`: ten paths that no longer exist.
     - `systems/controls/selection_and_hud.md` is now `selection.md` (SelectionGroup, ActiveGroup) or `interface.md` (CommandPanel, Shift and rally points, AwaitingTarget[CommandType]). At `m2.md` 70 and 71 and `m3.md` 111, 112 and 120.
     - `factions/colonists/units.md` is now `factions/colonists/units/weapon_conversion.md`, `units/drone.md` or `systems/mechanics/gathering.md`. At `m3.md` 116, 140, 156 and 158.
     - `factions/gdo/units.md > Peacekeeper > Riot Shield` is now `factions/gdo/units/peacekeeper.md > Riot Shield (toggled ability)`. At `m3.md` 150.
  2. `every_citation_names_its_file`: a bare `> Section` after a wrap at `m3.md` 123 and 140 and `m4.md` 104. Write the whole citation on one line.
  3. The history check: the last fix (an unpaired quote at `m12.md` 67) was never run through it.
  Sections cited but not checked to exist: `behaviors.md > AttackingObject > Target inside MinRange`, `> Blocked by its own side`, `laser_turret.md > Pop-up rules`, `> Conversion`. Check each against the file's headings (`grep -n '^#'`) and cite one that exists.

## Goals, in this order (amend your commit after each; stop at the end of goal 3)
1. **Green and tidy.**
   - Fix the failures above and the renames' build.
   - Any paragraph the cleaner joined into a line over 120 columns gets re-flowed, words unchanged. Find them with `awk 'length > 120 {print FILENAME": "FNR}' docs/playtest/*.md`, the generated parts aside.
   - Every link to a heading in `docs/playtest/` (`grep -on '[a-z0-9-]*\.md#[a-z0-9-]*' docs/playtest/*.md`) must still find its heading. A heading's anchor is its text in lower case, punctuation dropped, spaces as hyphens.
   - Then run `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::` and `git diff --stat`: the generated parts must not move.
2. **Quoted passages in literals.**
   - List them with the double-quote rule applied to literals for one run, then take it off again.
   - Reword a literal that quotes the design: say what is expected and cite the location.
   - Keep a literal that quotes the game's own text: a button's label, or a reason shown to the player.
   - Report each count.
3. **The commit's subject** without WIP: `MC-2b: no history in the playtest guides or in names`.

## Checks, once each at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations` (green); `cargo test --workspace --test game playtest_docs::`; then the full run:
`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`.

## Running beside you
**M15-AP2b9** (the approach and the following of a handed way): `crates/sim/src/orders/`, `mover.rs`, `mover/`, `movement/follow.rs`, `paths/checks.rs`, `combat/turret.rs`, `tests/approach.rs`, `docs/movement.md`. Don't edit those. The one rename in `mover/tests.rs` stays. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
Your one commit; amend it. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Any behaviour**: no code but the check's and the renames; no number; no test's logic; no golden.
- **The generated parts** of `controls.md` and `placeholders.md`.
- **The design.** No question numbers outside placeholder marks, no change-entry numbers or paths to change entries in code or docs: cite design locations only. No design text quoted.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`. MC-2b's helper scripts are in its worktree's `target/`: read them there and copy any you need into yours.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the fixes (paths, citations, the renames' build and the guessed name); paragraphs re-flowed and links checked; the generated parts unchanged; the quoted literals (reworded, kept); the checks (each, green or not).
