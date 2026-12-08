# Task MQ7d: the AI games' Colonists bank check fails (623, required under 500): a sim regression or not?

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs. Keep tool output short; read functions, not files (`grep -n` then `sed -n 'a,bp'`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|panicked|FAILED|test result|bank|colonists' -A3 | head -40`).

## Where things stand
Your worktree starts at origin/master: M7 whole, with MQ7c's fix (a unit evacuated in the tick it went in is new to the movement checks), which lets `ai_games` play every game to the end for the first time since before M7. Its games now all pass the invariants, but the run fails one of its strength checks after them (`crates/ai/tests/games.rs`, the asserts after the table): **"the Colonists' standard banks less than 500 Space Crystals on average from 3:00 to 10:00 in their mirror"**: on `maps/playtest.json` it averages **623**. MQ7c added a filter: `AI_GAMES_ONLY="playtest.json --factions colonists,colonists --ai 1:standard,2:standard" cargo test -p sc_ai --release --test ai games::ai_games -- --ignored --nocapture` runs that game alone in seconds (check the filter's syntax in `games.rs`; the label MQ7c used was `playtest.json --factions cults,cults --ai 1:standard,2:rush`).

The rule for the AI games (the user, 2026-11-28: "Don't bother working on making the AIs stronger. That's a very last mile priority"): we report their outcomes, and examine a changed outcome only for a regression in the sim. The same kind of check was made "wanted, not required" before, when its outcome changed for reasons other than a sim bug: commit `1f232aba` (`git show 1f232aba`).

## Goal
1. **All the Colonists' mirror rows:** run the full `ai_games` once and note every Colonists-mirror row's bank (the table's `bank 3-10` column), on every map: which fail, by how much.
2. **When it changed:** run the failing row(s) at M7's start, `ceec942a`, with MQ7c's commit applied (a temporary branch in your own worktree: `git switch -c probe ceec942a && git cherry-pick <MQ7c's commit>`, resolving only what the filter needs; switch back to your branch after, and delete the probe branch). If the bank there is also over 500, go back further only as far as finding out whether it ever passed (A2d, `0111cc8e`, made it pass). If it differs, bisect M7's commits (`git log --oneline ceec942a..origin/master -- crates/sim crates/ai`) to the one that raised it.
3. **Why:** read what that commit changed (its change entry under `artifacts/designer/changes/`, if any; read-only) and how it moves the Colonists' spending (a cost, a requirement, a production or upgrade rule, a refused command, a building the AI now waits on). Then decide:
   - **A sim bug** (the sim refuses or loses spending the design allows: e.g. a command refused wrongly, a production stuck): fix it if it's small and plainly against the design, with a regression test beside its mechanic's tests; else stop and report it with the design section.
   - **Not a sim bug** (a design change, or the AI's own play): make the check wanted, not required, as `1f232aba` did for the mirror outcome: the table keeps the bank, the report says whether it passed, the module doc's sentence says so. Change none of the AI's play.
4. **Run:** the full `ai_games` once more (green); `cargo test -p sc_ai`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; if you changed the sim: `cargo test --workspace --no-fail-fast` to the end, `cargo test --workspace --test sim_golden` (none may move unless your fix explains it: say which and why), the seed sweep (`cargo test -q -p sc_sim --test sim_game -- --ignored seed_sweep`), and `cargo test --workspace --test sim_game design_citations`.

## Commit
One commit, `MQ7d: <what you did, in a few words>`, amended as you go, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The AI's play:** change none (no strength work).
- **The design:** don't change its rules or numbers; a gap goes in your report.
- **Disk:** build only what you run; no extra profiles or target dirs.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report. Start no timers or sleeps of your own.

## Report
At most 8 lines: every Colonists-mirror row's bank; the bank at M7's start (and before, if you went); the commit that changed it and why; sim bug or not, and what you did; the runs; anything left.
