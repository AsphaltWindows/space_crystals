# Task M17-GA: the switch to 32 frames a second gathered and run whole

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Gather the switch's commits, in this order, in four steps (run each, check it ends clean, then the next):
1. `git cherry-pick 23c492b63 bca4da538 cace9ef9a && git log -1 --format=%B | sed '1s/^WIP //' | git commit -q --amend -F -` (the switch, the GDO's and the Colonists' tests, the sim library's tests' first part, its subject's `WIP ` dropped);
2. `git cherry-pick a6b299fe1 <T1H> 68c8d95eb dd49a75d4 aae0c8624 <T6E> ba8070885 3dbe08a94 <T9>` (the values the switch missed, then the library's last part and each target's re-timed tests);
3. `git cherry-pick 8a725cf37` (the client's tests): it stops on `crates/game/tests/tuning.rs`, re-timed by the movement commit before it; keep that side whole: `git show HEAD:crates/game/tests/tuning.rs > crates/game/tests/tuning.rs && git add crates/game/tests/tuning.rs && GIT_EDITOR=true git cherry-pick --continue`;
4. seed your build cache and run everything, in the background: `cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a883ad44f8f69f3b4/target target && cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt; grep -c FAILED target/full_run.txt`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`): a test that checks a time checks the same seconds at 32.

## What you do
The commits were each made and run on their own; together, on the last version of the values the switch missed, some tests may move. The rules for any test you touch: ticks meaning time double, amounts a tick halve, amounts a tick² quarter (through `secs`, `per_sec`, `per_sec2` where a test means seconds); an arrival or a hit may land a tick either side of double; each value derived from the rule the test checks, never copied from a run; never loosen a test; a failure that is not a tick is `#[ignore = "fails at 32 frames a second: <what differs>"]` and goes in your report. Shared helpers (`crates/sim/src/testing.rs`, `crates/sim/src/testing/`, the client's test harness) and the code under test are not yours, but for the comments and docs named below.

## Goals, in this order (one commit of your own on top of the gathered ones, `M17-GA: <what you changed>`, amended after each goal)
1. **The whole run's failures.** Expected, and left failing: the goldens (the `sim_golden` target; the library's `combat::projectiles::golden::golden_area_attacks_with_test_throwers`; the client's `replay.rs` `golden_games_play_back_in_the_client`; `starting_exploration::an_old_replay_without_the_option_replays_to_its_recorded_hash`; any other test that replays a recording made at 16 to its hash): another phase re-records them. Any other failure is yours: most likely a test re-timed on an earlier version of the values' commit (the Cults', the Syndicate's, the construction and the client's commits were): re-derive it from the rule.
2. **Un-ignore** `crates/sim/tests/cults_combat.rs`' two Gunner back-off tests (`a_gunner_backs_off_from_a_target_inside_its_min_range_then_fires`, `a_gunner_backs_off_from_a_location_inside_its_min_range_then_fires`): ignored for a turn's rounding that the values' commit fixed. Green, keep; failing on a tick, re-time; else ignore again with what differs.
3. **Reviews** of the construction commit's tests (`crates/sim/tests/`): `construction/gate.rs`'s test now running 24000 ticks: where its scene draws a random chance a tick, the same seconds want half the chance a tick over twice the ticks, not more ticks at the old chance; the four-builder tests and `a_hall_shift_placed_over_a_builders_spot...`: each value against the rule.
4. **Docs and comments at 16** (each the value at 32, from the code; cite design locations only): `docs/architecture/movement-and-collision.md` (about line 281), `docs/architecture/replays-and-golden-hashes.md` (about lines 220, 228, 232), the comment in `crates/sim/src/movement/separate.rs` giving 18 ticks at 2 su a tick (36 at 1 at 32); `crates/sim/tests/recruitment/main.rs` and `timing.rs`: each citation names a design location, with no frame count at 16 beside it.
5. **The checks**, once each at the end: the whole run again (`cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt`, then `grep FAILED target/full_run.txt`: the goldens only); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
Two investigations of the tests still ignored at 32 run in their own worktrees, on the same commits: leave every ignored test as it is but goal 2's. The goldens are a later phase's. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
The gathered commits keep their own messages; never amend one of them but step 1's subject. Your own changes go in one commit on top, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Code under test**: your target's test files are yours; nothing under `crates/*/src/` is. **The defs**, any number in them. **The goldens.** **Tests outside your list.**
- **The design.** A gap goes in your report. No question numbers, change-entry numbers or phase names in code or comments: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the gathered chain (its last commit's hash; each step clean or how you resolved it); the whole run's failures and what each was; the two Gunner tests; the reviews; the docs and comments; the checks, each green or not.
