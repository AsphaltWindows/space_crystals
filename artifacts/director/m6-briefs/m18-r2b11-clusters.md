# Task M18-R2b11: round infantry, step 2 (cont.): the behavioural clusters, stuck or slower

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (part of it last built with two changes undone, so `sc_sim` rebuilds) and build, in the background:
`git cherry-pick 9bb645255 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac95016072c452857/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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

## What is done (commit `9bb645255`, WIP)
- **Done as in the earlier phases**: the defs, `Shape`, the measures, the ruleset and spawns (17 kinds round); the collision sees a circle; touching circles stand as touching boxes do; yielding sizes its steps by circles, checks a spot along its way, and passes a request up to `yield_chain_depth` (10) units deep, a unit beyond that reach counting as a blocker; the round sidestep's width (a small change in the parked contact step's file).
- **The checks pass**: fmt, clippy, `design_citations`, and `--lib movement` but for the turn pin (test-side). The doorway crowds pass.
- **The full run** (`target/full_out.txt`, regrouped in `target/groups.txt`; both came with your cache): 306 failed, 4412 passed.
  - **Test-side, for a later phase** (don't fix these): the goldens (33 at `golden/harness.rs` 166, re-recorded last); the 30 refused layouts (`sim.rs` 143); `movement_yield`'s missing objects (`testing.rs` 253); `damage_by_distance` (its old half widths); the tests' own `corners()` on a round target (`shape.rs` 576); the geometry pins; the stasis case's and the doorway test's refused spawns; the doorway check tied to a square; the ten Recruits' file.
  - **The rest are to classify**: about 200 sites. The largest: `agent_supplies/main.rs` 281 (12: "a Supply: not within # ticks", "the pick-up: not within # ticks"), `agent_gathering/main.rs` 137 (9: "it unloads" or "it delivers: not within # ticks"), `production/half_out.rs` 104 (3), `tunnel_network/eject.rs` 25 (3: "they file in"), `repair/main.rs` 220 (2: "repairers never all got to work"), `recruit_gathering/main.rs` 154 (2), `sonic_grenade/main.rs` 129 (2: "armed") and `sonic_grenade/vault.rs` 53 (2: "each thrower threw").
  - **A possible real overlap**: `recruit_gathering::rules::gathering_recruits_keep_their_collision`. At tick 18, Recruits 5 and 6 are 23.4 su apart, and 27 su circles shouldn't get that close.

## Goals, in this order (amend the commit after each; stop at the end of goal 3)
For each failing test, run it (with a longer bound or `--nocapture` where that shows more) and say whether it is **stuck** (never does it) or **slower or elsewhere** (does it, later or at another spot). **A bug the circle exposes is fixed in the code**, with a test where none covers it. **A test whose number or layout is the old square's** is listed for the test-side phase (file, test, what to change and why: the design's size), not fixed here. **A behaviour the design may not want** goes in your report with its numbers; leave that test failing.
1. **The overlap**: `gathering_recruits_keep_their_collision`. Find the code path that lets two round Recruits get 23.4 su apart (a gathering walk, a patch slot, or a push that sees a box), and fix it.
2. **The Agent's economy**: the `agent_supplies` (12) and `agent_gathering` (9) failures. Agents are round now, 41 su across, at a hatch square, a station and a Tunnel's hatch.
3. **The other clusters**: `tunnel_network::eject` (3), `production::half_out` (3), `sonic_grenade` (4), `repair` (2), `recruit_gathering` (2).

## Checks, at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --lib movement` (the turn pin the one failure expected); `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-AP2b22** (the approach to a firing position: `crates/sim/src/orders/approach*`, `orders/engage.rs`, `mover.rs` around `Mover::way`, `mover/`, `movement/follow.rs`, `movement/wheeled.rs`, `movement.rs` around `stopping`, `paths/checks.rs`, `tests/approach.rs`). Yours is the collision (`movement/space*`, `movement/collide*`, `movement/scratch.rs`). If a fix of yours falls in one of their files, keep it small and name it in your report. The contact step's work (`movement/collide/contact.rs`) is parked: there, only goal 2's small change. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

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
At most 12 lines: for each cluster, stuck or slower, its cause, and what you fixed (code, with its test) or what the test-side phase must change (file, test, what and why); the behaviours for the design, with their numbers; the checks.
