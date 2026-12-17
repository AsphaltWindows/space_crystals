# Task M21-S2c: finish the Arena's rules: the tests, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M21-S2's work in progress (one commit: the three flags; it builds, clippy clean), seed your build cache from M21-S2b's worktree, and build the test programs, in the background:
`git cherry-pick 59e4d9b09 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a66f5c57a68c822f7/target target && cargo fmt --all && cargo test --workspace --no-run 2>&1 | grep -E '^(error|warning)' -A7 | head -30`

## The design (cite locations, never quote)
Read `artifacts/designer/design/core/arena.md` whole (about 60 lines). Yours:
- `core/arena.md > Vision and energy` (Vision).
- `core/arena.md > The fight` (Hidden objects stay hidden).
- `core/arena.md > Setup` (What can be placed: complete and working, powered where power applies, Tunnel-bound Syndicate structures working without a Tunnel).
- `core/arena.md > After a fight` (When it ends).

The Arena is a test mode for fights; its scenario is built by `Scenario::arena` (`crates/sim/src/scenario/arena.rs`, already in master).

## What the Director decided (technical)
`S/` is `crates/sim/src/`. The line numbers come from a survey of the code and drift: code from them, don't trace first; trace only what then fails.
- Each rule is a **`SimConfig` flag**, usable alone, off by default, and hashed only while on. The precedent is `start_explored` (`S/sim.rs:44-51`; its hash, `S/hash.rs:297-305`). `Scenario::arena` turns all three on.
- **`full_vision`**: every player sees every tile, from the start to the end.
  - At the start, each player gets a permanent +1 on every tile: a `Vision::see_all` beside `explore_all` (`S/vision.rs:361-365`). Tiles are then Visible and Explored, and records form as they do in a game.
  - Re-apply it wherever vision is rebuilt: `vision::load` (`S/vision/save.rs:114-145`) and the V1 invariant (`S/vision/check.rs:27-45`).
  - Hidden objects stay capped at Explored as they are (`S/vision/player.rs:254-255`): underground, burrowed, cloaked and mines are revealed only by detection.
- **`power_free`**: every structure works with no power.
  - In `economy::power::summary` and `summaries` (`S/economy/power.rs:67-89`; `ratio`, 39-45), consumers count 0 and every ratio is full.
  - The readers follow: turrets (`S/combat/power.rs:25-44`), the economy (`S/economy.rs:74`), the producers (`S/sim/producers/step.rs:77`) and `Sim::power` (`S/sim/resources.rs:14-16`).
  - A Syndicate structure that needs a parent Tunnel works without one: the Laser Turret's activity (`popup::is_active` and `active_in`, `S/popup.rs:123-132`; `S/sim/popups.rs:45, 84`; `S/combat/targeting.rs:181-182`). Check the other expansions for the same need (`ExpansionDef`'s users), and list them in your report.
- **`defeat_when_nothing_left`**: it replaces the rule of the last structure lost.
  - A player is defeated when they own no unit and no structure, counting those on the map and those held (`Sim::held`, `S/sim/network.rs:35`, isn't passed to `defeat` today).
  - Mirage illusions (`illusion_of`), launched drones and mines (`Category::Mine`) don't count.
  - The owners at tick start (`S/economy/defeat.rs:89-112`, `S/sim/phase.rs:108`) and `defeat::step` (124-161, `phase.rs:399-407`) both count this way.
  - The outcome and the events stay as they are: `Outcome { tick, winners }` (47-55), `PlayerDefeated` and `GameOver` (`S/events.rs:158-166`); a defeated player's units turn neutral (186-206).
- **Not yours**: prices, the client, the computer players, the Arena part's types. Use `Scenario::arena` as it is; if a test needs more of it, say so in your report.

## What is done (M21-S2's and S2b's commit; it builds, clippy clean, no test run: code the tests from this map, trace only what then fails)
`S/` is `crates/sim/src/`.
- **The flags**: `SimConfig::{full_vision, power_free, defeat_when_nothing_left}` (`S/sim.rs` about 52 to 70), hashed in `S/hash.rs`' `impl StateHash for SimConfig` (tags 2, 3, 4, written only while on); `Scenario::arena` (`S/scenario/arena.rs` about 196) turns all three on. The `SimConfig` literals gained the fields: `crates/game/src/cli.rs` about 234 (`..scenario.setup.config`, so a scenario keeps its rules), `crates/game/src/cli/tests.rs`, `crates/game/tests/replay.rs`, `crates/sim/tests/command_gate.rs`.
- **full_vision**: `Vision::see_all` (`S/vision.rs` about 377) gives every tile a permanent +1 through `PlayerVision::see` and sets `Vision::all_seen` (about 177); called in `Sim::settle_start` (`S/sim/navigation.rs` about 39), in `vision::load` (a new `all_seen` argument, `S/vision/save.rs` about 124 and 143; `S/sim/load.rs` passes `config.full_vision`) and in the V1 rebuild (`S/vision/check.rs` about 44).
- **power_free**: consumers count 0 through `PowerSummary::add(power, free)` (`S/economy/power.rs` about 32); `summary` and `summaries` take `free`; `economy::step` and `combat::step` take `power_free` (`S/sim/phase.rs` passes `config.power_free`); `S/combat/power.rs` about 29 gives `None` while it is on; `S/sim/producers/step.rs` and `Sim::power` pass it. The Tunnel: `popup::is_active` and `active_in` take `untethered` (`S/popup.rs` about 129 and 137), passed from `S/sim/popups.rs` about 46 and 84. Of the Syndicate's expansions that need a Tunnel, only the Laser Turret is defensive; the others need it for their output (`S/network/produced.rs` about 67) and regeneration (`S/sim/expansions.rs` about 269), unchanged, and none can be placed in the Arena.
- **defeat_when_nothing_left**: `defeat::counts` (`S/economy/defeat.rs` about 114) leaves out illusions (`illusion_of`), launched drones (`tether.is_some()`) and mines; `owners_now` (about 124) counts `Sim::held` while the flag is on; `structure_owners` is now `owners` (about 96); `owners` and `defeat::step` take `held` and `nothing_left`; the calls in `S/sim/phase.rs` and `docs/architecture/tick-pipeline.md` follow. A drone placed in the Arena has no tether, so it counts as a unit (as built while the design question on it is open).

## The tests' map (M21-S2b's)
- **The Arena tests' helper is wrong**: `TestSim::new` puts `SimConfig::DEBUG` in place of the scenario's config, so every Arena test has run with the three flags off. In `crates/sim/tests/arena/main.rs` about 49, `started` calls `TestSim::with_config(scenario, SimConfig { debug: true, ..scenario.setup.config })`; add `started_without(scenario, |c| c.<flag> = false)` and the modules `full_vision`, `power_free`, `nothing_left`.
- **Full vision** (`full_vision.rs`): every tile Visible to both players at tick 0 and after a save and load (a `serde_json` round trip), by `sim.visibility(p, tile)`, the tiles as `tiles()` in `crates/sim/tests/starting_exploration.rs` about 76 gives them; the attack gate, `sim.validate(&PlayerCommand { .. Command::Order { kind: OrderKind::Attack(id), .. } })`, `Reject::NotVisible(id)` without the flag (the `attack()` pattern, `crates/sim/tests/detectors.rs` about 56); a `SubterraneanTransportBurrowed` stays hidden (`sim.hidden_from(o, P1) && !sim.is_visible(P1, o)`); the hash: a unit test in `crates/sim/src/hash.rs` (its tests module about 356, `hash_of` there): a config with the flags off hashes as `debug` alone, and each flag on hashes otherwise.
- **Power-free** (`power_free.rs`): a Missile Turret or a Laser Turret on tile (32, 32) and a GDO Peacekeeper on Hold at x 35 times 64, run with the flag and without; a turret has fired when a `SimEvent::Attacked` or `Hit` names it as the attacker. The design's check: a Bunker on (28, 32) with two `ArenaOccupant::new(Rocketman)`, a Laser Turret on (33, 32). The raised patch (`start.rs` about 172): drop the Generator spawn (about 206 to 216); from below, measured from `combat::object_box(turret).1.x`, a Peacekeeper (its Range from `Peacekeeper.def()`'s attack) at Range minus 1 grid units fires, and 1 su further doesn't.
- **Defeat** (`nothing_left.rs`): integration tests with `DebugCommand::Remove` and `defeated_at` and `game_events` as in `crates/sim/tests/game_end/defeat.rs` (its helpers about 88); mines are `ObjectKind::Mine`, placed with a debug Spawn. Illusions, launched drones and held units: unit tests of `owners_now` in `crates/sim/src/economy/defeat.rs` (its tests module about 284), objects built with `Object::new` and `illusion_of` or `tether` set (`tether::Tether { operator, battery_until }`), held units as `network::Held { object, place: Place::Building(..), since, entered, leaving: None, .. Default }`. A structure that falls lets its occupants out alive (`Place::Building`'s doc, `crates/sim/src/network.rs`): the case "the last units inside a Bunker stay in while they live" shows as the side still in after its Bunker falls and they come out; say in the test's doc what it shows.

## Goals, in this order (amend your commit after each)
1. **The helper**, then `cargo test --workspace --test sim_game arena` green with the flags on (S1's tests included).
2. **Full vision's tests**, by the map.
3. **Power-free's tests**, by the map, the raised patch's included.
4. **Defeat's tests**, each case: a side with only units loses when its last unit dies; a side whose last units are inside a Bunker stays in while they live; a side with only an illusion, a launched drone or a mine left has lost (the design's check: only mines); both sides' last objects lost in the same tick is a draw; without the flag, the rule of the last structure stands.

   A test that fails because a flag's code is wrong: trace it; a fix of a few lines is yours, said in your report; anything larger, report it with a map.
5. **The docs**: `docs/architecture/vision.md`, `docs/architecture/economy.md` (power, the defeat rule) and the Arena part of `docs/architecture/sim-scenarios-and-tests-setup.md` say what each flag does (that part's line on a turret needing a Generator's Power goes); `SimEvent::PlayerDefeated`'s doc (`crates/sim/src/events.rs` about 156) says what defeats a player under each rule.
6. **The checks** (below).

**No golden may move and no existing test's expectation may change**: with the flags off nothing changes, so a failure is a fault in the change.

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; again at the end, green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M21-S2: the Arena's rules: full vision, structures working without power or a Tunnel, defeat when nothing is left`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Prices**, **the client**, **the computer players**: other phases'. **Any number** in the defs. **Any rule** with its flag off.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the build: what needed fixing;
- the tests, each group green or not, and anything in the flags' code they found wrong;
- the docs;
- the checks, each green or not;
- any gap;
- what is left, if anything, as a map for the next agent.
