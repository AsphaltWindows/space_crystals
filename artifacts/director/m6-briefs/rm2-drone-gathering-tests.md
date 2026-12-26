# Task RM2: the corner-first Drone's set-aside gathering tests claim the measured numbers

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
Three gathering tests were set aside (`#[ignore]`) when the Colonists' Drone became corner first: a Drone going round another Drone that isn't gathering loses most of its pace. The design accepts this behaviour as it is (`factions/colonists/units/drone.md > Gathering Drones pass through each other`, its sub-bullet "Meeting a Drone that isn't gathering"; read it). Rewrite the three tests to claim what the build does and the design records, and run them again (no `#[ignore]`). **No code outside the tests changes.**

All three are in `crates/sim/tests/gathering_pass_through.rs` (the `sim_economy` program; `crates/sim` has `autotests = false`):
1. `gathering_drones_keep_delivering_round_an_idle_drone_parked_in_the_strip` (~183): set aside as "measures 9 loads a minute". Claim: the gatherer keeps delivering round an enemy's Drone parked half across its way, at **8 loads a minute or more** (it measured 9; the free strip gives 12). Its doc says the same, with the measured 9.
2. `a_gathering_drone_gets_round_an_idle_drone_parked_dead_in_its_way_on_every_trip` (~205): set aside as "measures 4, 6, 3, 6, 4, 5, 4 and 6 loads a minute at the offsets in `OFFSETS`' order". Claim: at every offset it keeps delivering, **3 loads a minute or more** (the design records 3 to 6 against 12 with nothing in the way). Its doc gives the measured range. Rename it if its name no longer says what it claims (for example `…keeps_delivering_round_an_idle_drone_parked_dead_in_its_way`).
3. `sent_back_through_a_mining_drone_it_goes_round_it` (~329): set aside as "measures Drone 4 never beside Drone 3 while Drone 3 mines, and its Move failing 521 ticks after it was given, 3.7 su from its point". The design: a Drone on a Move through a miner may shove it or fail to get past. Claim: Drone 4 **never enters** Drone 3's shape, and its Move **ends** (arrived or failed) within a bound that leaves room over the measured 521 ticks (say 640). Drop the "not shoved" and "went round" claims. Rename it to say that (for example `sent_back_through_a_mining_drone_it_never_enters_it_and_its_move_ends`), and rewrite its doc.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the file's tests as they are, the ignored ones included, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1e7ccab685550906/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none --run-ignored all -E 'binary(sim_economy) & test(/gathering_pass_through/)' > target/rm2_base.txt 2>&1`

## Your goals, in this order (one commit of your own, `RM2: the corner-first Drone's set-aside gathering tests claim the measured numbers`, amended after each)
1. **The base**: your first command's output. The three set-aside tests fail with the numbers above, and the rest pass.
2. **The three tests**, rewritten as above, passing without `--run-ignored`, with no `#[ignore]` left on them.
3. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none -E 'binary(sim_economy)' 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line;
   - `git diff HEAD~1 -- crates | grep '^+' | grep -nE '\bQ[0-9]{4}\b|\bslices? [A-Z][0-9]'` finds nothing.

## Running beside you
Other agents work on master in their own worktrees: CH1 (the Supply Chopper's numbers, weighted cargo, landing and the free one at the cap). The Director merges. Builds run one at a time on this machine, so expect `lane.sh` to wait. Run only the tests you touch. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

The message gives each test's claim and the numbers measured.

If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**: any code outside `crates/sim/tests/gathering_pass_through.rs`; the other tests in that file; the design, `artifacts/`, `art/`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 6 lines: the base; each test's claim and measured numbers; the checks.
