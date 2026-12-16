# Task M18-R1o: the golden scenarios whose asserts the Range change moves: each traced to its cause, each script fixed with its reason (finishing M18-R1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the Range work's commit (30 of its goldens re-recorded), seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 29a371e52 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-acc6fb4e3aa6bb9f8/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`
The commit is yours: amend it. Its subject keeps `WIP ` until the checks at the end are green.

## What the Range change does (the design: `systems/combat.md > Range Measurement`)
An attack's Range is measured from the attacker's centre to the target's edge (it was edge to edge): an attacker closes in by up to half its own size more before it fires. The acquisition reach is the Range alone (`systems/controls/behaviors.md > BaseAutoTargeting`); a spawned object's leash runs from its creator's centre; the garrisons' range bonuses apply to their occupants' fire; damage by distance is full up to half the attacker's shorter side.

## What is done
The 30 goldens whose state hash moved were checked (each first differs at or after its first combat event, an attack or an acquisition) and re-recorded, and the lib golden. Left: 14 goldens whose scripts' asserts fail before the harness compares (so neither checked nor re-recorded), and the client's replay test (`replay::golden_games_play_back_in_the_client`, which plays every golden file: green once the 14 are re-recorded).

## The 14 and what fails (the previous run; the scripts are in `crates/sim/tests/golden/<faction>.rs`)
Tick-exact asserts:
- `colonists_carrier`: `boarded` (1446, 6), (1454, 7) run as (1465, 6), (1507, 7), the rest later too;
- `cults_mirage`: the death and the recast, 1773, run as 1772;
- `syndicate_grenade`: `AGAIN`, the left 251, the right 250;
- `syndicate_specter`: the bomb (25, 49) runs as (28, 52);
- `syndicate_vehicles`: `FIRST_BLAST` 1375 runs as 1374;
- `syndicate_transport`: 1339 runs as 1355.
Outcome asserts:
- `colonists_shield_battery`: "the Peacekeeper stands";
- `cults_air`: the three Sparrows fall, but an Airstrip and a Sparrow survive;
- `cults_shroud`: in tick 148, "a buffer holds fire";
- `cults_vehicles`: "the Seekers killed the Militants and the Guards" (1 left, 0 expected);
- `hand_of_heaven`: "revealed as the missile lands";
- `syndicate_lasers`: "the first Factory is destroyed";
- `syndicate_vs_gdo`: "Guards and Peacekeepers died";
- `cults_vs_syndicate`: the game ends in tick 2779, before its `VERSUS_END`, 2789.

## For each, in the order above (amend your commit after each)
1. **Where it first differs**: with the failing assert set aside for one run (a throwaway edit), the harness names the tick where the game first differs from the recorded file; find the scenario's first combat event (an attack or an acquisition; a throwaway print). The difference comes at or after it; one that comes before it is a fault: report it, and go on to the next.
2. **Why the assert moves**: trace the event the assert checks back to the Range change, in a line or two for your report: whose Range, reach or leash now runs from its centre, and what follows (it closes in farther, fires later, a shot lands in another tick, a target dies elsewhere...). A move the Range change doesn't explain is a fault: report it, don't fix it.
3. **The fix**:
   - a tick-exact assert: the new tick or value, its doc saying what happens then (a fact; never "was", "now", "moved", "used to");
   - an outcome assert: read the scenario's doc for its point. If the outcome is its point, change the setup as little as you can (a unit's place, an order, the run's length) so that it holds again, its doc saying why it is set so; if the outcome is beside its point, the assert takes the new outcome, its doc saying what happens and why. Never drop or loosen an assert without that reason;
   - `cults_vs_syndicate`: its `VERSUS_END` as its doc says, the doc's tick and clock with it.
4. **Re-record it**: `SC_BLESS=1 cargo test --workspace --test sim_golden golden_<name>`, then once more without `SC_BLESS`: green. Your edits must not move another golden; if one does, say which and why.

## Then (stop at the end of this)
- the client's replay: `cargo test --workspace --test game replay`: green;
- the full run: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`: no failures;
- `cargo test --workspace --test sim_golden` once more: green;
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --test game playtest_docs`;
- then the subject without `WIP `: `M18-R1: Range from the attacker's centre; the garrisons' range bonuses`.

## Running beside you
**M15-AP2a2** (the approach planner: a new module in `crates/sim/src/orders/` and its lib tests; no goldens). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the 14 scripts and their golden files.

## Commit
Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The Range code** (the measure, the acquisition, the leashes, the garrisons, point-blank) and **any code under `crates/sim/src/`**: a fault goes in your report.
- **The 30 goldens re-recorded**, unless one of your edits moves one (say which).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 16 lines: each of the 14 (its first differing tick and first combat event; the cause; the fix); the client's replay; the checks (each, green or not); any fault.
