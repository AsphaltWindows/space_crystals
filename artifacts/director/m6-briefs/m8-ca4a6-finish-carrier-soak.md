# Task M8-CA4a6: finish the Carrier's soak arm: compile, one unit test, the delivery aboard, the soak green, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md`, the plans or other briefs.

**Context: three agents on this arm filled 140k.** `crates/sim/tests/pairings/soak/fight.rs` is about 700 lines: never read it whole. Read functions by `grep -n` then `sed -n 'A,Bp'`, 40 lines at most. Cut long lines (`| cut -c1-200`). Grep a run's output, never read it whole, and filter every cargo run (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next. **The machine is loaded: wait for a build and don't edit meanwhile.** Start no timers or sleeps of your own. Amend after each step that works. **Write files only by paths inside your own worktree** (a write outside it is refused).

## Your first command
Your worktree starts at origin/master (the Carrier's golden may have merged; it doesn't touch your files). Bring in the work in progress (one commit, `3be224c0`), seed your build cache from M8-CA4a4's worktree (idle, release-built just before its last edits), and compile, in the background:
`git cherry-pick 3be224c0 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a36dbfc73e74c4f79/target target && cargo test --workspace --release --test sim_game --no-run -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Where the work stands
- **The arm**: `Fight::carriers` and `Fight::carriers_after` in `fight.rs`, on a 40 s cycle:
  - Enters at 0, 20 and 28 s;
  - the Star Portal's rally on the first Carrier and a Talon trained at 1 s (the `x == second` arm), with `Fight::paid` keeping the books;
  - Stasis on a loaded Carrier in odd cycles;
  - launches at 16 s (at an enemy), 26 s (at a point) and 34 s (Shift-queued behind a Move);
  - a loaded Carrier's `Remove` in even cycles.
- **Ten counters** in `Tally`, printed on the soak's "games in" line (`grep 'games in' | grep -o 'Carriers: [^;]*;[^;]*;'`). Totals of the last run (84 games, before the last fix): boardings 3112, delivered aboard **0**, launches 736, Talons launched 2304, launches stopped 62, left Charged 958, overcharged 1091, thrown out 528, refused empty 296, refused in stasis 88.
- **Fixed (compiled, tested)**: invariant N2 (`crates/sim/src/testing/invariants/fields.rs`, `check`) now takes the aura's bonus by the object's owner at either check. A defeat in the Defeat phase, after the Shields phase, made the objects neutral by the tick's end. Its test: `a_defeat_after_the_shields_phase_keeps_n2`.
- **Fixed (committed, not compiled)**: the pairings' check (`crates/sim/tests/pairings/main.rs`, `check`) flagged "#84 names held unit #97" in 4 games on `maps/playtest.json` (ticks 4747 to 4750). The cause: a Carrier with a Launch Talons Shift-queued on an enemy Talon that then boarded its own Carrier. A Launch Talons keeps its target and judges it at its own step (`orders::Order::outlives_target`). The fix: a new `testing::binding_references(sim, o)`, split out of `dangling_references` in `crates/sim/src/testing/references.rs` and exported from `crates/sim/src/testing.rs`; the pairings' check uses it.

## Goal, in this order (amend after each)
1. **Compile** (your first command), and fix what doesn't.
2. **A unit test for `binding_references`** (beside `dangling_references`' tests): P1's Carrier with Talons aboard and a Launch Talons Shift-queued behind a Move, on P2's Talon; that Talon then Enters P2's own Carrier and is held. `binding_references` leaves the queued launch's target out; the order's own judging still drops the launch when it comes to it (0590).
3. **Delivered aboard above zero.** A Talon takes 400 frames (25 s): trained at 1 s, it comes out at about 26 s, when the first Carrier may be full from the 20 s Enter; or the bank never reaches the price plus the reserve.
   - First count whether training happens at all (`Fight::paid`, or a counter of Talons trained).
   - Then time it so the Talon comes out while the rallied Carrier has room: train at the cycle's second that makes it come out just after a launch empties that Carrier, or keep the rallied Carrier out of the Enter that follows. Keep every other counter above zero.
4. **The Colonists' soak** (`SOAK_ONLY=colonists cargo test --workspace --release --test sim_game pairings::soak -- --ignored --nocapture`): green, every Carrier counter above zero. An invariant failure is a finding: diagnose it per phase as N2 was, fix the check if the check is wrong (with a test), and report it if the sim is (with a failing test). **Don't weaken the arm.**

## Checks, once each at the end
The Colonists' soak; `cargo test --workspace --no-fail-fast` to the end; `cargo test --workspace --test sim_golden` (none may move); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M8-CA4b** (the Carrier's QA scenes: `qa/walkthrough/m8/`). Keep out of it.

## Commit
Amend M8-CA4a3's commit as you go, its subject at the end `M8-CA4a3: the Carrier's arm in the Colonists' soak`, its body saying the two checks fixed (N2's owner; the pairings' held reference via `binding_references`), ` WIP` dropped only when every check is green, its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left.

## Don't
- **The design** (a gap goes in your report), **the sim's code** (a bug goes in your report with a failing test), the goldens, the client, the AI.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash` (a generated file regenerated by mistake: regenerate it again or leave it, and say so), no interactive git; amend only M8-CA4a3's commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the delivery's fix (what was wrong); each counter's value from the final run; anything the soak found; the checks (each, green or not); design gaps.
