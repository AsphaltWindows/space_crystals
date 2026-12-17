# Task M19-Db: the Peacekeeper's price, three build times, two projectile speeds (finishing M19-D: the tests the values move, the goldens, the checks)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phase's commit, seed your build cache from its worktree (built at its code) and start the full run, in the background:
`git cherry-pick 58f831974 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4a06e1cafa1ea942/target target && cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result|^error' > target/full_run.txt`
Then `grep -c FAILED target/full_run.txt`, `grep '^error' target/full_run.txt | head`, `grep FAILED target/full_run.txt`: your map of what is left.

## The design (cite locations, never quote)
- `factions/gdo/structures/barracks.md` (Produces; Q: Build Peacekeeper; W: Build Rocketman); `factions/gdo/units/rocketman.md > Placeholder stats` (Cost; Normal attack); `factions/syndicate/structures/hideout.md` (Produces); `factions/syndicate/units/guard.md` (Not spammable); `factions/syndicate/units/grenadier.md > AttackAttributes` (ProjectileSpeed); `systems/units.md > Infantry relationships > Projectile speeds`.

## The values (balance values to playtest; never change one to make a test pass)
| What | Build | Design |
|---|---|---|
| Peacekeeper (Barracks recipe, `defs/gdo/structures/barracks.rs` about 33) | 50 Space Crystals, 5 s | **70 Space Crystals, 7 s** (its Shielded form is the same unit: no recipe of its own) |
| Rocketman (Barracks recipe, about 40) | 100, 10 s | 100, **7 s** |
| Guard (Hideout recipe, `defs/syndicate/structures/hideout.rs` about 48) | 125, 7.5 s | 125 (kept), **10 s** |
| The Rocketman's missile (`defs/gdo/units/rocketman.rs` about 58: `projectile_speed`); its Target Lock missiles take it from there (`combat::target_lock::attrs`: the weapon's own, homing; the def's test about 140 checks they match) | 256 su/s | **832 su/s** |
| The Grenadier's grenade (`defs/syndicate/units/grenadier.rs` about 62, and the Sonic Grenade's `projectile_speed` about 103, "its attack's grenade") | 128 su/s | **512 su/s** |

## What is done (commit `58f831974`, WIP)
- **The five values** in the defs (`barracks.rs`, `hideout.rs`, `rocketman.rs`, `grenadier.rs`), their doc comments and the defs' own tests (`hideout.rs` about 132, `defs/tests/serde.rs` 37; the Rocketman's: its missile's flight over its Range 8 frames, a locked one's over its LockRange 9; the Grenadier's: 4 grid units 8 frames, 5 grid units 10); `docs/playtest/m2.md`, `m4.md`, `m5.md`; `crates/ai/` holds none of the old numbers (its "two Barracks spend 20 a second" still holds at 70 and 7 s).
- **New tests, not yet run**: `tests/rocketman/prerequisites.rs` (a Rocketman out 7 s after it is queued), `tests/syndicate_kinds.rs` (a Guard out of a Hideout, 160 frames); moved, not yet run: `tests/grenadier.rs` (a grenade at 4 grid units lands 8 frames after it leaves), `air_doors/main.rs` (`GUARD_FRAMES` 160), `prerequisites/main.rs` (`GUARD_TICKS` 160). The Peacekeeper's arrival test at the Barracks: check it is there (70 taken, out 7 s later); write it if not.
- **The production tests** (`tests/production/{queue,capacity,exit,rally,stalls}.rs`, target `sim_construction`), mostly re-timed to 70 crystals and 112 frames (`run_checked`, `run_until` and `at` take absolute ticks: a Train given at tick T comes out at T + 111); `exit.rs`'s `under_fire` orders the attack at tick 50, so the Barracks outlives the production. **Failing at the last run**: `exit::a_unit_that_is_out_cannot_go_back_in`, `rally::a_rally_on_a_neutral_station…` and `rally::a_rally_on_an_own_unit…` (a panic at `testing.rs` 112: an old tick left, or a unit not yet out); `stalls::a_finished_unit_waiting_inside_is_refunded_with_the_queue` (about 86: the wait for 4 units); `stalls::a_save_in_the_middle_of_an_exit_plays_on_alike` (about 172: a unit in the doorway at 113, 226 and 339); `stalls::a_random_game…` (about 319: no tick with a unit held: its bank or its game's length).
- **Failing at an earlier run, not yet looked at**: `sim_combat` `shroud::absorption::a_grenade_is_judged_by_where_it_was_thrown_from`; `sim_gdo_colonists` `drone_operator::training::the_drone_operator_costs_100_crystals_and_a_supply`, `riot_shield::toggle::the_barracks_trains_the_peacekeeper`, `rocketman::anti_air::a_circling_sparrow_dodges…`; `sim_syndicate` `null_chamber::turns` (2) and `sonic_grenade` (3); the game crate's lib `hud/info_panel/activity/tests.rs` (2: "Training Peacekeeper: 50%" about 68); the game's `combat` grenade and Rocketman tests, `commands::production` (5), `replay::golden_games_play_back_in_the_client`; 9 goldens (`cults_garrison`, `colonists_carrier`, `cults_shroud`, `gdo_anti_air`, `syndicate_grenade`, `colonists_vs_gdo`, `gdo_opening`, `cults_vs_syndicate`, `syndicate_vs_gdo`).
- **Worked by hand**: a Peacekeeper 80 → 112 frames, 50 → 70 crystals (a queue of 5 is 350); a Rocketman 160 → 112 frames; a Guard 120 → 160; a grenade 8 → 32 su a frame (4 times as fast); a missile 16 → 52 su a frame (3.25 times).

## Goal, in this order (amend your commit after each; stop at the end of goal 3)
1. **The tests** (coded from this map: don't trace first; trace only what then fails): each failure of the full run moved by its cause in the values, worked by hand (the new time or price against the old), its doc saying why; a scene's setup (a bank, an order's tick) moves only to keep what the scene shows, its doc saying so; a random game's threshold moves only with its cause worked out, never to what a run prints; a failure the values don't explain is a fault: report it. `sim_construction` first, then `sim_combat`, `sim_gdo_colonists`, `sim_syndicate`, the game crate.
2. **The goldens**: for each that moves, the first tick a value of the table touches it (a Peacekeeper, Rocketman or Guard queued, a missile or grenade fired), against the tick where it first differs; re-record (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`), each listed in your commit message with what moves it; the client's playback (`cargo test --workspace --test game golden_games_play_back_in_the_client`).
3. **The checks** (below), and the subject without WIP.

## Checks, once each at the end
- The full run (your first command), again at the end: `grep -c FAILED target/full_run.txt` 0.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the five values, their tests and the goldens they move.

## Commit
One commit, subject `M19-D: the Peacekeeper's price, three build times, two projectile speeds`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any other number** (MaxSpeed, damage, ranges, timings, upgrade bonuses: other phases'), **any rule**, **the movement**, **the client's code** beyond what its tests need, **the computer players' code** (they read the prices; their timing moves: report it).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the tests the values moved (each, why; a group in a line); any fault; the goldens re-recorded (each, the first touched tick against the first changed one); the checks (each, green or not); what is left, if anything.
