# Task FC1: the architecture docs' last frame counts

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
Docs only. The game runs at 32 ticks a second. A few counts left in `docs/architecture/` are from an earlier rate or an earlier def, so they mislead whoever reads them. Re-derive each from the def or the test it describes, and write it as the def gives it: in seconds where the def gives seconds (`secs(…)`), in ticks at 32 a second where a test counts ticks.
- `production.md` ~150: the Seeker's recipe, "60 Space Crystals and 160 frames" (find its def: `grep -rn 'kind: ObjectKind::Seeker' crates/sim/src/defs`); and its "every 30 frames (an Aim of 2)" (~217, or wherever it is now);
- `sim-scenarios-and-tests-systems.md` ~66: "680 ticks at 30/51" (the plate scenario; find its test);
- `sim-scenarios-and-tests-factions.md` ~179: the Phantoms "one every 8 ticks";
- `front-end.md` ~114: "at 16 frames a second";
- `combat.md`: its "1 to 4 frames later" conversion line.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). List the lines:
`grep -nE '160 frames|every 30 frames|680 ticks|every 8 ticks|16 frames a second|1 to 4 frames' docs/architecture/*.md`

## The map
- `crates/sim/src/defs/` holds each def; `crates/sim/src/units.rs` has `secs`, `per_sec` and the tick rate.
- Tests: `crates/sim/tests/` (its programs are the `[[test]]` entries of `crates/sim/Cargo.toml`); find a scenario's test with `grep -rn`.
- To measure a count no def or test states, run the test that shows it, through `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo test --workspace …`, seeding your build cache first: `cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1e3aa324eb535db8/target target`. Don't build if no count needs it.

## Your goals, in this order (one commit of your own, `FC1: the architecture docs' last frame counts`, amended after each)
1. **Each line**: what it says, what the def or test gives, what you wrote. A line whose count no longer matches anything in the code: say so, and write what the code does.
2. **Nothing else in those paragraphs changes**, except to keep a sentence true around a corrected number. Rewrap a changed paragraph to the file's width (at most 120 characters a line).
3. **The check**: `git diff -U0 HEAD~1 -- docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing; no history words in what you add ("now", "was", "before", "no longer", "used to", "earlier").

## Running beside you
Other agents work on master in their own worktrees: RI1 (round infantry), RV1 (the Reverse order and the push of a blocked turn; it edits movement.md and docs/architecture movement-and-collision.md and combat.md) and EU1 (a unit's Essence cost). The Director merges. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond those lines**: other docs, code, tests, the design.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: one per line changed (file, old, new, its source in the code), the check, your commit's hash.
