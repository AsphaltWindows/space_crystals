# Task M10-J2t: the shield's gate and Cancel Upgrade in the client, with the real data (tests only)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs. Read functions, not files (`grep -n`, then `sed -n 'A,Bp'`, 40 lines at most at a time); cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **The machine is loaded: wait for a build and don't edit meanwhile. While a build runs, read only what your next edit needs, then end your turn and wait for its notification.** Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a15d5263f68375477/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
M10-J2 turned on the Riot Shield's tech gate:
- a Peacekeeper raises its shield only once its owner has Shield Training;
- the client greys R and names the technology on a press, through its refusal probe;
- the research panels' X (the Temple's, the Arsenal's, the Career Campus's) is named Cancel Upgrade.

The client's tests in `crates/game/tests/commands/` set their games up with Shield Training granted (`main.rs`' `game()` calls `trained_game_of`), and `grant_shield_training(app, player)` grants it mid-test. What no client test shows yet, with the real data: a press without the technology, and the new name on hover. This phase adds those tests only: **no code changes**. If a test shows the code wrong, stop and report it.

## The design (cite locations, never quote)
`factions/gdo/units/peacekeeper.md > Riot Shield`; `factions/gdo/structures/career_campus.md > Research > Shield Training`; `core/tech_and_research.md > Tech Gates`, and its Shared Rules 6 (the X: Cancel Upgrade slot); change entry 0595's Verification (`/home/iv/dev/space_crystals/artifacts/designer/changes/0595-shield-training.md`).

## Goal
1. In `crates/game/tests/commands/riot_shield.rs`, one test, in this order:
   - start with `game_of(scenario())` (no grant) and select the Peacekeepers;
   - R is Disabled (read its `CommandButton`);
   - a tap of R shows the feedback "Requires Shield Training" (the `TargetFeedback` resource, as `production.rs`' `feedback()` reads it), and sends no ability (`abilities(&app)` is empty);
   - then `grant_shield_training(&mut app, P1)`: a tap of R sends the Raise, and the shield ends Raised.
2. Hovering X reads "X: Cancel Upgrade" on the Temple's, the Arsenal's and the Career Campus's panels. Extend each one's existing client test (`temple.rs` has its own `hint_over`; find the Arsenal's and the Campus's tests with grep).

Commit after the first test passes, then amend.

## Checks, once each at the end
`cargo test --workspace --test game commands::`; `cargo test --workspace --no-fail-fast` to the end; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M10-K** (Advanced Mechanics' research): `defs/research.rs`, `defs/gdo/`, the client's panel templates and a new client test of the Advanced Mechanics panel, the panel snapshot, `docs/playtest/`, `crates/sim/tests/mechanics_research/`. Keep out of their files.

## Commit
One commit, `M10-J2t: the shield's gate and Cancel Upgrade in the client, with the real data`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **Code.** Tests only. A wrong behaviour in the code: stop and report it, with the test that shows it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To see a test fail without a change, run it before you make the change, or undo the change by editing. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 5 lines:
- the tests (names), each with what it shows;
- anything the tests found wrong in the code;
- the checks (each, green or not).
