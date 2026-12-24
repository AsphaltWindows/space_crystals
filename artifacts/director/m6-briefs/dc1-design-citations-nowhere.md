# Task DC1: design citations found nowhere

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
Comments and docs cite design sections as `path/file.md > Section`. The `design_citations` tests (`crates/sim/tests/design_citations/`, in the `sim_game` program) gate that every cited file exists and that `docs/architecture/` references name headings. A cited section that is no heading of its file at all passes: only the ignored report `report_cited_sections_that_are_not_headings` (`main.rs`) shows it, marking `(nowhere)` the 58 sections whose text appears nowhere in the cited file. Most cite a section the design renamed or moved, some quote a stat in the section's name (`SightRange - 5 grid units`).

Fix those citations, make "nowhere" a gate, and tidy two playtest guides.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the citation tests and the report, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6fed1424b2e1f529/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock sh -c 'cargo test --workspace --test sim_game design_citations 2>&1; cargo test --workspace --test sim_game design_citations -- --ignored --nocapture 2>&1' > target/dc1_base.txt; grep -c '(nowhere)' target/dc1_base.txt`

## The map
- `crates/sim/tests/design_citations/main.rs`: `citations`, `sections`, `headings`, `names`, `scanned_files`, the gates `every_cited_design_path_exists` and `architecture_references_name_headings` with their planted tests, and the report (~385). `rule.rs`, `history.rs` and `copies.rs` are the other gates (no history words, no quotes of the design).
- The design: `artifacts/designer/design/**/*.md`, its index `artifacts/designer/design/README.md`. Find where a section lives with `grep -rn` on its words, never by reading whole files.
- The two guides: `docs/playtest/m5*.md` (the Hand of Heaven's "A thing to watch" note, ~354, saying it ends its Attack about 6.8 grid units off, which disagrees with the Hand of Heaven's own verification test: find it with `grep -rln "Hand of Heaven" crates/sim/tests`) and `docs/playtest/m7.md` (lines 78, 190, 191, 193 and 196 run over 120 characters).

## Your goals, in this order (one commit of your own, `DC1: design citations found nowhere fixed and gated; two playtest guides`, amended after each)
1. **The base**: your first command's output, the count of `(nowhere)` lines.
2. **Each nowhere citation fixed**, by the design as it stands:
   - the section's present heading, in its file or in the file the design moved it to (then the path changes too);
   - a stat in a section's name goes: cite the heading that holds the stat (`> Placeholder stats`, say);
   - where the design has nothing like it any more, cite the file alone, keep the comment's claim, and list it in your report (file, line, the old citation), so the Director can check whether the claim still holds.
   Comments only: no code, no test's behaviour changes. Each comment you touch keeps to the rules below.
3. **The gate**: a test in `main.rs` that fails on a cited section found nowhere in its file, naming each with its file and line, as the other gates do, and a planted test beside it as theirs. The report stays for sections that are text of their file but no heading.
4. **The guides**: the m5 note says what the Hand of Heaven's test pins (its numbers from the test, in grid units as the guide writes them); m7.md's long lines reflowed to 120 characters at most, their words unchanged.
5. **The checks**, once each at the end:
   - `cargo test --workspace --test sim_game design_citations` and the report again: the gate green, `0` nowhere;
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: MV1 (every unit's way back after a shove: movement and paths), WT1 (the Warden's rounded trapezoid: the footprints and the Warden), and the doorway rule's fix, merging. **Don't edit these files**, which they are changing (none of them holds a nowhere citation today): `crates/sim/src/movement/{follow,scratch,turns}.rs`, `movement/turns/tests.rs`, `mover.rs`, `mover/hash.rs`, `paths/checks.rs`, `paths/checks/tests.rs`, `paths/serve.rs`, `sim/tests/hash.rs`, `testing.rs`, `tuning/movement.rs`, `defs.rs`, `defs/tests.rs`, `defs/colonists/units/warden.rs`, `scenario/{validate,generate}.rs`, `shape.rs`, `shape/tests/polygon.rs`, `production/exit.rs`, `production/exit/tests.rs`, `sim/producers/tests.rs` (all under `crates/sim/src/`); `crates/sim/tests/{agent_gathering/jam,golden/cults,golden/colonists,movement_deviation,recruit_gathering/crowds,warden}.rs`; `crates/game/src/editor/objects.rs`; `docs/movement.md`, `docs/architecture/replays-and-golden-hashes.md`, `docs/architecture/movement-and-collision.md`. If a nowhere citation turns up in one of them, list it and leave it. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal after it. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond the citations, the gate and the two guides**: code, tests' behaviour, goldens, the design.
- **Comments and docs**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote, and restate none of the design's numbers in a citation.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the base (the nowhere count);
- how many citations you fixed, and how (renamed, moved, a stat dropped);
- each one cited by its file alone, with its file, line and old citation;
- the gate and its planted test;
- the two guides;
- the checks;
- your commit's hash.
