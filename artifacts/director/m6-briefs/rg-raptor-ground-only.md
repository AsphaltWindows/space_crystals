# Task RG: the Raptor's missiles hit ground only

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree, then run the GDO kinds' tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac0027370c4be39ec/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test gdo_kinds 2>&1 | grep -E '^error|FAILED|test result' | head -20`

## The design (cite locations, never quote)
`factions/gdo/units/raptor.md` (its intro, AttackAttributes and role note): the Raptor's homing missiles hit ground only (TargetDomain Ground). It can no longer target or acquire air units; everything else is unchanged.

## The map
- **The def**: `crates/sim/src/defs/gdo/units/raptor.rs` (`target_domain`, about 51; its def test, about 112–117).
- **The gate**: an attack order on what a weapon can't hit is refused (`crates/sim/src/sim/gate/reject.rs`: `NotAttackable(ObjectId)`, `CannotAttack`, about 43–51: find which the gate gives for a weapon's domain, by its code, and use it).
- **Tests with a Raptor**: `crates/sim/tests/` (`gdo_kinds.rs`, `landing/burst.rs`, `factory/`, `arsenal_research/`, `mechanics_research/plating.rs`, `emp_grenade/main.rs`, `chopper_transport/main.rs`, `psion.rs`, `robustness.rs`, `vehicles_perf.rs`, and the golden games' scenes in `golden/colonists.rs`, `golden/factory.rs`, `golden/research.rs`).
- **The golden games**: re-recorded by `SC_BLESS=1 cargo test --workspace --test sim_golden golden_<name>`; each has scene checks in its `golden/<faction>.rs` that must still hold (never open a `.json`). The client plays them back (`cargo test --workspace --test game replay::`).

## Your goals, in this order (one commit of your own, `RG: the Raptor's missiles hit ground only`, amended after each)
1. **The def**: the Raptor's TargetDomain Ground; its def test.
2. **The design's checks** as tests (`crates/sim/tests/gdo_kinds.rs` or beside the Raptor's other tests): an order to attack an aircraft is refused as an invalid target; an idle Raptor ignores an enemy aircraft flying overhead within its range (it never acquires or fires, over a time from the defs).
3. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. For each failing test: a test where a Raptor fired at aircraft, re-derive it by the rule (another anti-air unit only where the test is about anti-air fire and not about the Raptor; else the Raptor ignoring the aircraft); a golden game, re-record it, then make sure its scene checks hold or re-derive the one that rested on a Raptor's shots at aircraft (say which). Any other failure: report it.
4. **Docs**: any doc that gives the Raptor anti-air (`grep -rn Raptor docs/`), the playtest guides included: say it hits ground only.
5. **The checks**, once each at the end: the whole workspace green (the command above); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work in their own worktrees: the Arena's setup screen and in-fight purchases, and walkers' and gatherers' tests on another base. Your cargo runs wait for the lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Anything beyond the goals**: any other value in the defs, any other unit, the AI, the design. A golden game only by its re-recording (goal 3), never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the def; the two checks' tests; every test that moved, its cause and what you did; the goldens re-recorded and their scene checks; the docs; the checks; your commit's hash.
