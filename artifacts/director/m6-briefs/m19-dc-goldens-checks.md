# Task M19-Dc: the Peacekeeper's price, three build times, two projectile speeds (finishing M19-D: the goldens and the checks)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phases' commit, seed your build cache from its worktree (built at its code) and run the goldens, in the background:
`git cherry-pick d361edc84 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a253c3924d69061be/target target && cargo test --workspace --test sim_golden 2>&1 | grep -E '^test .* FAILED|^test result|panicked|^error' -A3 > target/goldens.txt`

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

## What is done (commit `d361edc84`, WIP)
- **The five values**, the defs' own tests, three playtest guides; the design's checks as tests (a Rocketman out 7 s after it is queued, a Guard out of a Hideout in 160 frames, a grenade at 4 grid units landing 8 frames after it leaves; the flights over the Range).
- **Every test the values moved, passing** (each target run alone): `sim_construction`, `sim_syndicate`, `sim_gdo_colonists`, `sim_combat`'s grenade test, the game's `commands::production` and two combat tests; the game lib's `hud::info_panel::activity` re-timed, not re-run. The Rocketman's anti-air test (`tests/rocketman/anti_air.rs`) now shows a circling Sparrow hit by every normal missile (6 frames of flight across 280 su, where it took 17; its doc works it by hand): it stays so (that a reacting unit can dodge it at the Range is checked with the new infantry speeds, later).
- **Failing**: 9 goldens and the client's playback. The last phase's map of them:
  - `cults_shroud` (`tests/golden/shroud.rs`): fails at 317, "a buffer holds fire": the Grenadier's grenades land at 286 and 326 (one landed at 310), so at `DRY_2_GONE` = 317 the buffer is empty. Moving `REJOIN` to 160 and `DRY_2` to 304 failed at 160 (put back to 149 and 293). Print the buffers over ticks 140 to 180 to choose a `REJOIN` where one holds fire at its start and `DRY_2_GONE` falls in 326 to 333, its doc's ticks to match.
  - `colonists_carrier` (`colonists.rs` about 1525): the Carrier's death and the thrown tick set to 3107 from a run, not yet re-run; its doc to say why (the missiles about 19 frames sooner).
  - `gdo_anti_air` (`anti_air.rs`): `PRODUCED` is TRAIN + 111, 223 and 335; its `expect` asserts the Sparrows dodge (normal hits at most 1): at 832 su/s they don't (as in the sim test above): what it checks becomes that locked missiles never miss, its doc saying why.
  - `cults_vs_syndicate` (`cults.rs` about 278: the turret and the Tunnel both destroyed, now (1, 0)) and `syndicate_vs_gdo` (`syndicate.rs` about 347: Tunnel 18 lost second, now missing): scene asserts to trace (a Guard 160 frames, a Peacekeeper 112).
  - `gdo_opening` and `colonists_vs_gdo` first differ at tick 960; `syndicate_grenade` at 32 (a grenade 8 frames); `cults_garrison` at 256: their asserts checked, then re-recorded.
- **Left besides**: leftovers of the old numbers in tests and comments (`grep -rn` 50 crystals, 80, 160 and 120 frames for the three units, 8 su a frame for the grenade, in `crates/*/tests` and the defs); `crates/game/tests/commands/production.rs` 269 and 277 say 925, another unit's, right as they are.

## Goal, in this order (amend your commit after each; stop at the end of goal 2)

1. **The goldens**: for each that moves, the first tick a value of the table touches it (a Peacekeeper, Rocketman or Guard queued, a missile or grenade fired), against the tick where it first differs; re-record (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`), each listed in your commit message with what moves it; the client's playback (`cargo test --workspace --test game golden_games_play_back_in_the_client`). A golden's scene assert that moves (a tick, a count) moves only with its cause worked out (which value reaches it, and how), its doc saying why; tick-exact ones to their new tick.
2. **The checks** (below: the full run first, then the rest), and the subject without WIP. The leftovers above.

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
At most 12 lines: the goldens (each: what moved it, the first touched tick against the first changed one, any scene assert moved and why); the playback; the full run; the checks (each, green or not); any fault or gap.
