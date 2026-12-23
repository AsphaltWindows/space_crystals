# Task L4b: the Agents' jam test to the design's best effort

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The 32 fps line, a chain of commits on master's `80ef6f056` not yet merged, leaves one layout of the Agents' jam test locked up: six Agents whose patch lies 1 grid unit to the side of a Tunnel's hatch. From about 85 s, four of them stand in a 2 × 2 block at the hatch, each wanting the cell across and walled in by the others, so that none can take its contact step; the hatch then brings 2.13 Space Crystals per second.

The design settles it (`factions/syndicate/units/agent.md > Gathering rules`, Hatch jams, and `> Close patches and traffic`):
- the 90° body-width sidestep with its 1 s side switch (`systems/units.md > Ground Collision`) is the best effort to get unstuck;
- a lock-up it can't clear is accepted and left to the player, who orders an Agent away or moves the Tunnel;
- no gathering Agent is pushed aside like an idle unit, Agents never pass through each other, and gathering has no other unsticking rule.

You re-scope the test to that, add a test of the player's way out, and bring the module's docs and the playtest guide's item to it. **Tests and docs only**: no code under `crates/*/src` changes.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line on it, seed your build cache from the line's last pass, then run the Agents' tests, the ignored one included, in the background:
`git cherry-pick 80ef6f056..7c0365be2 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a48049c88f5cc1732/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_economy agent_gathering --no-fail-fast -- --include-ignored 2>&1 | grep -E '^test |^test result|panicked' > target/l4b_base.txt`
(If a cherry-pick stops on a conflict, stop and report it; don't resolve it.)

## The test (`crates/sim/tests/agent_gathering/jam.rs`)
`the_income_never_stops_and_no_agent_goes_a_minute_without_delivering` (ignored) measures 30 layouts for ten minutes each: 4, 5 and 6 Agents, the patch 1 to 5 grid units from the hatch, to its side (`north_west`) and facing it (`field`). It asserts:
- the income never stops for 60 s;
- no Agent goes 60 s without delivering, except in the layouts of `WAITS` (an oversaturated hatch), whose income must stay at `OVERSATURATED` (10.6 per second) at least.

The layout `(true, 1, 6)` is in `WAITS` and brings 2.13.

## Your goals, in this order (one commit of your own on top of the line, `L4b: the Agents' jam test to the design's best effort`, amended after each)
1. **The base**: your first command's list.
2. **The lock-ups accepted**:
   - The layouts where the hatch locks up after the sidestep has had its chance go in a list of their own (`LOCKS`): `(true, 1, 6)`, taken out of `WAITS`. For them no check applies to the income or to an Agent's wait; the test prints their measurements as it does the others'.
   - Every other layout keeps its checks as they are. If one of them fails, settle it by re-deriving or re-measuring its bound (a bound no design doc gives is a measure, pinned with its margin and its doc comment saying so), or list it.
   - Un-ignore the test, and rename it if its name no longer says what it checks. Its doc comment says what it checks and cites the design above.
3. **The player's way out, a new test** in `jam.rs`:
   - The layout `(true, 1, 6)`, run until the lock-up holds: no load delivered for 30 s with crystals left (find the tick).
   - Then one of the Agents in the block is ordered away: a move order a few grid units off, clear of the patch and the hatch.
   - The others deliver again within a bound you measure, pinned with its margin, the doc comment saying it is a measure.
   - Over the whole run, assert that no two Agents' Silhouettes overlap at any tick, and that no Agent is ever asked aside by the friendly yield for idle units (`Mover::sidestep` never set on an Agent; check how that field is set before relying on it).
   - If either of those fails, it is a fault: list it with its trace, and change no code.
4. **The docs**:
   - `jam.rs`' module docs: the paragraph saying that no existing rule resolves the jam gives way to what the design says (above), cited.
   - `docs/playtest/m4.md > Known issues and accepted behaviour`, the item **An oversaturated hatch**: the hatch can lock up when Agents crowd round it from the side (six with the patch 1 grid unit to the side); the sidestep is the best effort; ordering one Agent away, or moving the Tunnel, frees the rest. Cite the design, and keep the layouts the item lists true to the test's measurements.
   - In the next item, **What the sideways step costs**, the first sentence says the rule without history words ("used to", "now").
5. **The checks**, once each at the end:
   - `cargo test --workspace --test sim_economy --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: green, except the faults you list;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | awk 'length > 121'` prints nothing.

## Running beside you
Two fix passes change vehicle code and vehicle tests in their own worktrees: leave every test but the Agents' jam tests. Your cargo runs wait for the build lock while theirs run.

## Commit
One commit of your own on top of the line, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Never amend the line's commits. Commit as soon as your first goal is done, and amend after each goal. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond the goals**: no code under `crates/*/src`, no defs, no docs but the two named above; no golden or recorded hash.
- **Comments and docs**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to", "at 16"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the base;
- the re-scoped test: its lists and checks, any layout that moved and how it was settled;
- the new test: the lock-up's tick, the Agent ordered away, the bound measured and pinned, and the two assertions over the run;
- the docs changed;
- any fault listed, with its trace;
- the checks;
- your commit's hash.
