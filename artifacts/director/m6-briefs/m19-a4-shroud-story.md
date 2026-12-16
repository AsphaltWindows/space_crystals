# Task M19-A4: infantry toughness: the Shroud golden's story as it now plays (finishing M19-A)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in M19-A's commit, seed your build cache from its worktree (built at its code) and run the Shroud golden, in the background:
`git cherry-pick c2337815b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac1c68fac34c243c1/target target && cargo test --workspace --test sim_golden cults_shroud 2>&1 | grep -E 'test result|FAILED|panicked' | head -5`

## The goal
M19-A raised the Guards' MaxHP to 120 (`factions/syndicate/units/guard.md`) and re-recorded the golden games. In `crates/sim/tests/golden/shroud.rs`, `cults_shroud` no longer plays as its story says, and the three accounts disagree:
- `END`'s doc (about 49) says the last Guard falls in tick 395;
- the asserts (about 191 to 196) say Disciple 1 fell with its Militants 4 and 5, and that Disciples 2 and 3 and Militants 6 to 9 are left;
- the function's doc (about 91 to 94) still tells the old outcome: two Guards fall under the clouds, the third kills Militant 4 and falls with it, and the Grenadier falls last, once 6, 7 and 9 attack-move onto it;
- `docs/architecture/replays-and-golden-hashes.md` (about 159 to 160) tells it a third way.

1. **Find what happens.** Add a throwaway print to the golden's `during`, dropped before committing: each tick, the ids of the units still on the map. Run it with `-- --nocapture`, its output redirected into `target/`. List each death's tick, id and kind.
2. **Tell it so**, in the function's doc, in `END`'s doc and in the replays doc's account: who falls when, in the game's own terms (ids, the named ticks), and what ends the game. Keep the asserts if they match; if not, say why in your report and change nothing else. Each change says only what happens now, no history.
3. Drop the print. Then run `cargo fmt --all -- --check`, `cargo test --workspace --test sim_golden cults_shroud` (green, with no re-recording: comments don't move the hash) and `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-AP2b6** (the approach to a firing position: `orders/`, `tests/approach.rs`). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is `golden/shroud.rs`'s docs and that account in the replays doc.

## Commit
The cherry-picked commit is yours: amend it, its subject unchanged: `M19-A: infantry toughness: the settled MaxHP, Shields and armour`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- **Any code but the throwaway print**, **any other golden**, **any number**, **re-recording**.
- **The design.** No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the deaths (tick, id, kind), what ends the game, what you changed in each of the three places, the checks.
