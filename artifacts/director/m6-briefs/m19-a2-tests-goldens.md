# Task M19-A2: infantry toughness: the tests the values move, the goldens, the checks (finishing M19-A)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at its code) and run the tests (the goldens aside), in the background:
`git cherry-pick 3b6c660bd && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-acf27f361cf925478/target target && cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt; grep -c FAILED target/full_run.txt; grep FAILED target/full_run.txt | grep -v golden:: | head -40`

## The design (cite locations, never quote)
`systems/units.md > Infantry relationships > Toughness`; each unit's own doc (MaxHP, MaxShields, PointArmor, FullArmor, and its armour upgrade): `factions/gdo/units/peacekeeper.md`, `rocketman.md`; `factions/syndicate/units/agent.md`, `grenadier.md`, `guard.md`; `factions/colonists/units/legionnaire_sabre.md`, `legionnaire_rifle.md`, `slinger_missile.md`, `slinger_rifle.md`; `factions/cults/units/recruit.md`, `militant.md`, `gunner.md`. What a settled number is: `design/README.md` (Numbers are placeholders). Read only those lines (`grep -n 'MaxHP\|MaxShields\|Armor\|armour' <doc>`).

## The values (all settled: balance values to playtest; never change one to make a test pass)
| Unit | def | MaxHP | MaxShields | armour (Point / Full) |
|---|---|---|---|---|
| Peacekeeper | `crates/sim/src/defs/gdo/units/peacekeeper.rs` | 50 to **75** | none | 1 / 1 |
| Rocketman | `defs/gdo/units/rocketman.rs` | 45 to **55** | none | 1 / 1 to **0 / 0** |
| Agent | `defs/syndicate/units/agent.rs` | 75 to **100** | none | 1 / 1 to **0 / 0** |
| Grenadier | `defs/syndicate/units/grenadier.rs` | 70 to **100** | none | 1 / 1 to **0 / 0** |
| Guard | `defs/syndicate/units/guard.rs` | 80 to **120** | none | 1 / 1 |
| Legionnaire, both forms | `defs/colonists/units/sabre_legionnaire.rs`, `rifle_legionnaire.rs` | 70 to **80** | 10 to **15** | 0 / 0 |
| Slinger, both forms | `defs/colonists/units/slinger_missile.rs` (`SLINGER_DEF`; the Rifle's def takes it) | 40 to **80** | 20 to **15** | 0 / 0 |
| Recruit, Militant, Gunner | `defs/cults/units/` | 45 (as is) | none | 0 / 0 (as is) |
A def built from one of these (`grep -rn '\.\.PEACEKEEPER\|\.\.GUARD\|\.\.AGENT' crates/sim/src/defs | head`; say the Shielded Peacekeeper) takes its numbers as its doc says. The armour upgrades (`armor_upgrade`) of the units whose armour goes to 0: as each doc says now.

## What is done (commit `3b6c660bd`, WIP)
- The defs hold the table's numbers; the Rifle Slinger and the Shielded Peacekeeper take theirs; every `armor_upgrade` as it was (+1 / +1 a level, as the docs say); the defs' own tests moved; `docs/playtest/m5.md` (the Rocketman's 55).
- `crates/sim/tests/infantry_toughness.rs` (3 tests, green).
- About 35 expectations moved by hand (in `rules.rs`, `combat_damage.rs`, `combat_duel.rs`, `combat_phases.rs`, `shields.rs`, `colonists.rs`, `gunner.rs`, `cults_combat.rs`, `plasma_turret.rs`, `defense_system/turret.rs`, `shield_battery*.rs`, `transport/{main,network}.rs`, `air/strafing.rs`, `airstrip/combat.rs`, `augmentation/gate.rs`, `bunker/garrison.rs`, `game_end/defeat.rs`, `invariants_state.rs`, `drone_operator/explosion.rs`, `prerequisites/main.rs`); the lib tests green; **the integration tests not run since the last edits**.

## Goal, in this order (amend the commit after each)
1. **The tests left**: read your first command's list. For each failure but the goldens: its expectation moved, checked by hand (the HP over the damage a hit, the hits' ticks), its doc saying why. Known: `factory/raptor.rs` (the "fourth kills it" script, about 148, died at 142) and `raptor/close_range.rs` (more hits to kill now); `starting_exploration::an_old_replay...` (it waits on the `fog_chase` golden). A failure the values don't explain is a fault: report it.
   **The Shields test** (`shields.rs`): its point is overflow (`systems/combat.md > Shields`: Shields take a hit at full value, the overflow goes to HP through armour). The last phase made it 15 on 15 Shields, no HP lost, which tests no overflow. Keep that case and add one that overflows: a fresh Legionnaire (15 Shields over 80 HP, armour 0) takes a Guard's 18, so 15 to Shields and 3 to HP; or another hit above 15. Its doc says so.
   `docs/architecture/replays-and-golden-hashes.md` (about 151) names a golden "at 80 MaxHP": say what it holds now.
2. **The goldens** (`crates/sim/tests/golden/`, about 49, and `combat/projectiles/golden.rs`), in batches, not one by one:
   (a) One run without blessing lists each golden's first differing tick, as its harness names it.
   (b) A throwaway check, dropped before committing, prints for each golden the first tick a unit of the table appears or is hit. It must be at or before (a)'s tick.
   (c) Re-record them all in one run: `SC_BLESS=1 cargo test --workspace --test sim_golden`, and the projectiles golden the same way.
   (d) A script's assert that moves:
     - a tick-exact one goes to its new tick, its doc saying what happens then;
     - an outcome that is its scenario's point is kept by the least change of setup;
     - one beside its point takes the new outcome;
     - each with its reason;
     - a game's end goes as its `VERSUS_END` doc says.
   (e) The client's replays (`cargo test --workspace --test game replay`) as the goldens.
   A golden whose first differing tick comes before any unit of the table appears or is hit is a fault: report it, don't re-record it.

## Checks, once each at the end
- The full run, green: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M15-AP2b4** (the approach to a firing position: `orders/`, `tests/approach.rs`). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the infantry's numbers, the tests and the goldens they move.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M19-A: infantry toughness: the settled MaxHP, Shields and armour`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any other number** (speeds, damage, ranges, costs), **any rule**, **the movement**, **the approach to a firing position**, **the client's code**, **the computer players' code**. A settled number is never changed to make a test pass.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the tests you moved (each, why); the Shields test's cases; the goldens re-recorded (how many; any whose first differing tick came before a unit of the table: a fault); the scripts' asserts that moved (each, why); the checks (each, green or not); any gap.
