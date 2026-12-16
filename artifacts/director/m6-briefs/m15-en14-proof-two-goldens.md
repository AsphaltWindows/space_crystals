# Task M15-EN14: an idle unit making way steps out of the way; infantry ordered in together all go in: the proof, the two goldens whose asserts fail (the fourteenth of fifteen phases of M15-EN)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at its code) and build, in the background:
`git cherry-pick c607e1e89 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a543cdd36be26e785/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- Entering: `systems/controls/commands.md > Enter`; `systems/mechanics/garrisoning.md` (Door, Entering); boarding: `systems/mechanics/carrying.md > Loading`.
- The stuck rule: `systems/controls/command_behaviors.md > MovingToLocation > Failure` (24 frames without getting closer, three re-route attempts after waits, then the walk fails).
- Infantry's movement: `systems/units.md > StrideMovement` (Rules: the turn by the fastest sequence, curve or turn in place); `systems/units.md > UnitCollision` (Collision Response, Ground Collision: making way, the push-apart).
- `systems/controls/behaviors.md > Core principle: predictable, not optimal`.
- The make-way sidestep: `systems/units.md > UnitCollision > Ground Collision`, Friendly yielding (one short sidestep out of the way; its distance and the yielder's side left open), Which side; Collision Response (a blocked move keeps the part along what blocks it); `systems/controls/command_behaviors.md > MovingToLocation > Occupied target location`.

## What is done (commit `c607e1e89`, WIP; it builds; its goldens are master's)
- **The make-way sidestep's spot** (`movement/yielding.rs`: `spot`, `slid`, `apply`'s `leaving` list, `sidestep`, `can_yield`): the candidates in order (the asked step on the mover's way's side, the step straight across, the asked step slid along what blocks it: tiles and units that wouldn't yield; then the other side's two), the last resort a bisection of the asked step, or of the step slid along the tiles alone; a spot clear of tiles and of every unit but those that would yield, a unit taking its own sidestep counted where it ends; out of the mover's goal box; a request passed on along a walker's way to its sidestep's end; a unit in a doorway never asked. Its lib tests (`movement::yielding`, 6) green.
- **Infantry ordered in together all go in**: the Bunker's and the Bastion's tests green; the two golden scripts restored (`gdo_bunker`: its four Peacekeepers ordered in one tick; `cults_bastion`: its Recruits ordered aboard in one tick, `DRIVE` at `BOARD + 120`).
- **The tests the rule moved**, each with its cause in its doc: the eject test (its gap bound 24), the portal test (as master's), the corridor test (`reach_inset`'s `no_room.rs`: the last Peacekeeper, pushed beyond its acquisition reach by a contact step in ticks 295 to 298, idle from 299), a request passed on (new), the soak (its eight-seed totals: the Hands 186 arrived and 81 failed, the Seekers 181 and 278; master's 175 and 100, 185 and 278).
- **The doc's make-way part** (`docs/architecture/movement-and-collision.md`), fmt and clippy clean, `design_citations` green.
- **The last full run**: only 10 goldens (`cults_altar`, `cults_bastion`, `cults_opening`, `cults_vs_syndicate`, `colonists_vs_gdo`, `gdo_bunker`, `gdo_labs`, `gdo_opening`, `syndicate_null_chamber`, `syndicate_vs_gdo`) and the client's `replay::golden_games_play_back_in_the_client` fail.
- **The last phase's goldens run** (on a copy of this commit): the full run fails only the 10 goldens and the client's replay; 8 goldens re-recorded with their scripts' asserts holding, their first diverging checkpoints `cults_altar` 352, `gdo_labs` 416, `syndicate_null_chamber` 640, `cults_opening` 1952, `colonists_vs_gdo` 1984, `gdo_opening` 2272 (`gdo_bunker` and `cults_bastion`: their scripts changed), **their causes not checked**; two whose own asserts fail:
  - `cults_vs_syndicate` (`crates/sim/tests/golden/cults.rs` about 278): the Militants and Gunners destroy the Laser Turret but not the Tunnel (3 Militants die; 8 Militants and 3 Gunners made);
  - `syndicate_vs_gdo`: the game ends before its last tick, 3024 (`crates/sim/tests/golden/harness.rs` about 65: the client's playback runs to it).

## Goal, in this order (amend the commit after each; stop at the end of goal 2 unless goal 3's condition holds)
1. **The proof that the rule is the cause.** This commit changes behaviour only in `movement/yielding.rs` (`movement.rs` and `collide.rs` only pass data and share a helper). A throwaway at three places there puts master's sidestep back: in `apply`, `Some(request.steps[0])` in place of `spot(..)`; in `sidestep`, `way = step.dir` and no `+ 0.01`; in `can_yield`, no doorway check. With it, run every golden against master's recordings (`cargo test --workspace --test sim_golden 2>&1 | grep -E 'FAILED|diverges at tick|panicked' > target/proof.txt`): each should pass but `gdo_bunker` and `cults_bastion` (their scripts ordered in one tick). A golden that still moves with it: find what the throwaway doesn't undo, and report it. Keep the throwaway on a switch you can flip (a `const`) until goal 2 is done, then take it out.
2. **The two goldens whose own asserts fail**, each run with the throwaway and without, the two runs compared: one print per sidestep begun (tick, unit id and kind, from, to, the mover that asked) and per change of an attacker's target or order near the fight that decides the assert, to `target/`, read by grep:
   - `cults_vs_syndicate`: why the Tunnel survives: which attackers stop attacking it, from when, and what the make-way rule did to them (a sidestep that took one out of reach, a walk failing, a unit idle beyond its acquisition reach);
   - `syndicate_vs_gdo`: who is defeated before tick 3024, when, and where the rule changed the battle that decides it.
   For each, your finding: **a rule effect** (what the design's rules give: say which rule and how, from the trace) or **a fault** (the rule doing what the design doesn't say; fix it in `yielding.rs` with a lib test, and re-run goal 1's proof and both goldens). Don't change a golden's script, its units or its asserts: a rule effect that breaks a golden's story goes in your report, with its trace, for the Director to decide.
3. **Only if both goldens' asserts hold** (a fault fixed, or the run passing): re-record the goldens that move (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`, each among those goal 1 proved), the client's replay (`cargo test --workspace --test game replay`: green once the goldens are), and the checks below.

## Checks (goal 3 only), once each at the end
- `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED` (0) and `grep -c 'test result'`;
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --test game playtest_docs`.

## Running beside you
**M18-R1l** (Range from the attacker's centre, on top of this commit: `combat/`, `orders/`, `shape.rs`, `movement/stuck.rs`, the sim's tests but the goldens; it records no golden). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is `movement/yielding.rs` and its tests, the goldens, the client's replay.

## Commit
The cherry-picked commit is yours: amend it (the throwaway never in it); its subject stays `WIP M15-EN: an idle unit making way steps out of the way; infantry ordered in together all go in` until goal 3 is done, then without `WIP `. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, take the throwaway out, amend what you have and report what is left, as a map for the next agent.

## Don't
- **A golden's script, units or asserts**; **orders sent apart**; **the stuck rule's numbers**; **vehicles' and aircraft's movement**; **Range** (the other task's); **the client's code**; **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the proof (which goldens pass with the throwaway; any that don't, and why); `cults_vs_syndicate` (the trace in brief: who stops attacking the Tunnel, when, why; rule effect or fault); `syndicate_vs_gdo` (likewise); any fix (where, its test); goal 3 if done (the goldens re-recorded, the replay, the checks); any gap.
