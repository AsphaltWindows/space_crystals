# Task MC-1: the comment rules reject a change entry's path, and the three left go

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 30 lines at a time); cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7ddd4e0e59b005ec/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The user's rule: comments cite the design by its location (`path/file.md > Section`) and never record history, and a design change entry's number is history. The test that enforces it, `design_citations` (in the `sim_game` program), rejects a bare number such as "0502" in a comment, but it blanks code spans before it looks, so a change entry's path in backticks (`artifacts/designer/changes/0645-last-resort.md`, or `changes/0625-pressurized-tanks.md`) passes. Three such paths are left on master.

## The map (on master)
- **The rule:** `crates/sim/tests/design_citations/history.rs`: a function blanks each code span (and each `Placeholder (Qnnnn ...)` mark, which stays allowed) in a comment's text (about lines 30 to 60), and `history_marks` (about line 121) finds the marks in what is left, each with a description. Its tests: `grep -n '#\[test\]' crates/sim/tests/design_citations/*.rs`.
- **The three paths:** `crates/sim/tests/tech_buildings.rs` (about lines 20 to 21), `crates/sim/tests/bastion/main.rs` (lines 1 to 2), `crates/sim/tests/sludge/pressurized.rs` (lines 1 to 2).

## Goal, in this order (commit after the first passing step, amend after each)
1. **The rule:** a change entry's path, `changes/` followed by four digits, anywhere in a comment, inside a code span or not, is reported as history ("a change entry's path", or the like, in the form the other marks take). Look for it before the code spans are blanked. A unit test beside the module's tests: such a path in backticks and outside them is reported; a design location (`factions/cults/units/seeker.md > Last Resort (ability)`) and a `Placeholder (Q0269)` mark are not.
2. **The three:** each path goes; where it gave the numbers' source, cite the design location instead (`tech_buildings.rs`: the change entry `/home/iv/dev/space_crystals/artifacts/designer/changes/0548-colonists-tech-building-placeholders.md` lists the design sections it changed: read only its Docs lines). Rewrap each paragraph you edit at 120 columns. Then `cargo test --workspace --test sim_game design_citations`: green, and it fails if you put one path back (try it, then undo it by editing).

## Checks, once each at the end
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --no-fail-fast` to the end;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
- **M13-B2**'s merge gate (the Cults' Blight Payload in the client), then **M14-R2**'s (the Colonists research panels' client tests); none of your files.
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `Comments: the history rule rejects a change entry's path`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The other rules** of `design_citations` (quotes, citations, slice names): unchanged. **Any other comment.**
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 5 lines: the rule (where, how it finds a path); the unit test; the three comments, each with what it cites now; the checks (each, green or not).
