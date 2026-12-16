# Task M18-R2b10: round infantry, step 2 (cont.): a yield chain that reaches the crowd, the checks, and the full run

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (built at its code, tests included) and build, in the background:
`git cherry-pick 8c45dddcd && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1f1eb7921461f1c8/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design
- `systems/units.md > Infantry by faction`: infantry Silhouettes are near-circles, LightInfantry 27 su across (radius 13.5), HeavyInfantry 41 su across (radius 20.5). Each infantry unit's design file gives its own (`grep -n -i 'silhouette' FILE`):
  - the Peacekeeper, Rocketman, Field Engineer and Drone Operator (`factions/gdo/units/`), and the Drone Operator's drone, 27 su (`drone_operator.md`);
  - the Recruit, Militant, Gunner and Disciple (`factions/cults/units/`);
  - the Agent, Guard and Grenadier (`factions/syndicate/units/`);
  - the Legionnaire in both forms, the Slinger in both forms (the Rifle form's Physical profile is the Missile form's) and the Psion (`factions/colonists/units/`).
  The design files are the list.
- The Director's call: a true circle.
- A round Silhouette is the same at every facing (`systems/units.md > UnitCollision > Silhouette Rotation`). Collision, crushing, range measurement and proximity use it (`systems/combat.md > AttackAttributes > Range Measurement`). Area damage (`systems/combat.md > AoEDamage`): a unit's damage share = Attack Damage × (unit overlap area / AoE area); effective armor = FullArmor × (unit overlap area / unit total area); the overlap fraction = unit overlap area / unit total area.

- `systems/units.md > UnitCollision > Ground Collision`, Friendly yielding: a moving unit blocked by one of its owner's idle units has the idle unit take one short sidestep out of the way.

## What is done (commit `8c45dddcd`, WIP)
- **Done as in the earlier phases**: the defs, `Shape`, the measures, the ruleset and spawns (17 kinds round); the collision sees a circle; touching circles stand as touching boxes do; yielding sizes its steps by circles and checks a spot along its way; the round sidestep's width, with its test (`collide/contact.rs` about 253: a small change in the parked contact step's file).
- **`--lib movement`**: 103 pass, 1 fails, the turn test's geometry pin (test-side, below).
- **The eject stream passes.**
- **The go-round** (`holding::entering::ejected_recruits_go_round_to_side_b_and_back_in`) **still fails** at `entering.rs` 129 ("all ejected"). The last phase's trace:
  - With no rally point, each ejected Recruit walks only to x 434.5, just clear of the wall in front of the door. The next one asks it to yield, and the first step offered is 45° to the south-west, so the stream builds a line of touching circles along that diagonal. Each blocked sidestep passes the request down the line (`yielding.rs` `sidestep`, about 396).
  - At tick 208 the chain is 7, 10, 3, 6, 4, 5: six long. **`yield_chain_depth` is 4** (`tuning/movement.rs` about 102, a Placeholder), so unit 4 can't ask unit 5, nothing moves, and unit 9 stands in the doorway from tick 218 (73 ticks at 289).
  - With the depth at 10, the whole test passes (tried, then reverted).
  - **A bug beside it**: `spot` and `clear_of` (`yielding.rs` about 537) count a unit that would yield as passable even at the depth limit, where `sidestep` can never ask it. That is how unit 4 holds a step into unit 5's place. Squares can hit it too.
- **Test-side, for the next phase** (don't fix these): the 30 refused layouts (`target/spawn_by_prog.txt`); the stasis case's and the doorway test's refused spawns; the doorway check tied to a square; the file of ten Recruits at 27 su (6.75 ticks a Recruit); `movement_yield`'s missing objects; the tests' own `corners()` on a round target; `damage_by_distance` (its `scene` spawns at the old half widths, 12 and 18 su, so the two overlap at `TOUCHING`); the geometry pins (`shape::tests`, and `turn/tests.rs` 355: the Guards' circles leave a 43 su gap, so the first tick turns the full 15°).

## Your calls, made (the Director's; technical)
- **The chain's depth is a limit on cost, not a rule of play**: the design has every idle unit in the way step aside, and the chain is how the code does it in a dense group. Set `yield_chain_depth` to 10, keep its Placeholder mark, and say in its doc that it bounds the cost and that a crowd of seven from one doorway makes a chain of six.

## Goals, in this order (amend the commit after each; stop at the end of goal 3)
1. **A unit beyond the chain's reach is a blocker.** `spot` and `clear_of` count a unit that would yield as passable only where `sidestep` could still ask it (its depth within the limit). Add a lib test: at the depth limit, a spot held by an idle unit that can't be asked is not taken.
2. **The chain's depth** as above. Run `--lib yielding`, the go-round and the eject stream; report the go-round's ticks.
3. **The checks and the full run.**
   - The checks: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --lib movement` (the turn pin is the one failure expected); `cargo test --workspace --test sim_game design_citations`.
   - The full run: `cargo test --workspace --no-fail-fast > target/full_out.txt 2>&1`, regrouped with `python3 /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/group_failures.py target/full_out.txt > target/groups.txt`. Report the count by program and the ten largest sites, and say which of them the test-side list above covers.

## Running beside you
**M15-AP2b21** (the approach to a firing position: `crates/sim/src/orders/approach*`, `orders/engage.rs`, `mover.rs` around `Mover::way`, `mover/`, `movement/follow.rs`, `movement/wheeled.rs`, `movement.rs` around `stopping`, `paths/checks.rs`, `tests/approach.rs`). Yours is the collision (`movement/space*`, `movement/collide*`, `movement/scratch.rs`). If a fix of yours falls in one of their files, keep it small and name it in your report. The contact step's work (`movement/collide/contact.rs`) is parked: there, only goal 2's small change. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M18-R2b: the infantry round` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Re-record a golden** (a later phase), **respace a test's layout** (a later phase), **the client** beyond what compiling needs, **any number but the Silhouettes**, **the contact step's rules** (goal 2's width alone).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the blocker beyond the chain's reach (its fix and test); the chain's depth and the go-round's ticks; the checks; the full run's count by program, its ten largest sites, and which of them the test-side list covers.
