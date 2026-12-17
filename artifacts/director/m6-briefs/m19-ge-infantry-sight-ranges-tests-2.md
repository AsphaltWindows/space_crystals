# Task M19-Ge: finish M19-G (infantry sight 7 and the lowered range ladder): the tests the values move, batch 2

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M19-G's work in progress (one commit; its last edits never compiled), seed your build cache from M19-Gd's worktree (its `target/full_run.txt`, the first full run's failures, and `target/edits/sub.py`, a helper that applies batched exact replacements, come with it), and run `sim_combat`, in the background:
`git cherry-pick 9176aff5d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ae6c2ea4c132e34e8/target target && cargo test --workspace --test sim_combat --no-fail-fast > target/combat_run2.txt 2>&1; grep -E '^error' -A7 target/combat_run2.txt | head -40; grep -E '^test .* FAILED|^test result' target/combat_run2.txt | head -60`

## The design (cite locations, never quote)
- `systems/units.md > Infantry relationships > Base range and speed tiers` (Ranges; the sights), the Range and SightRange lines of each unit's doc (`factions/gdo/units/{peacekeeper,rocketman}.md`, `factions/syndicate/units/{guard,agent,grenadier,assault_bike}.md`, `factions/cults/units/{militant,gunner,recruit}.md`, `factions/colonists/units/{legionnaire_rifle,legionnaire_sabre,slinger_missile}.md`), `factions/cults/structures/gunworks.md > Long Barrels`, and the Peacekeeper's Reinforced Barrels in its doc.
- `systems/controls/behaviors.md > Acquisition reach`: the larger of the base sight minus 1 and the weapon's Range. With sight 7, infantry notice enemies 6 grid units away (it was 4), so idle and attack-moving infantry engage from further.

## The values (balance values to playtest; never change one to make a test pass)
Ranges are in grid units, from the shooter's centre to the target's edge. MinRanges don't change.

| Unit (its def under `crates/sim/src/defs/`) | SightRange, build → design | Range, build → design |
|---|---|---|
| Peacekeeper (`gdo/units/peacekeeper.rs` about 77, 108) | 5 → **7** | 4 → **3** (4 with Reinforced Barrels, `REINFORCED_BARRELS`, `gdo/mechanics_research.rs` about 82: its def's test `base + range == 5.0` becomes 4.0) |
| Rocketman (`gdo/units/rocketman.rs` about 27, 56; LockRange about 74) | 6 → **7** | 6 → **7**; LockRange 7, kept equal to Range |
| Guard (`syndicate/units/guard.rs` about 28, 56) | 5 → **7** | 3 → **4** |
| Agent (`syndicate/units/agent.rs` about 26) | 5 → **7** | 2, kept |
| Grenadier (`syndicate/units/grenadier.rs` about 32, 61) | 5 → **7** | 4 → **5** |
| Militant (`grep -rn 'ObjectKind::Militant' crates/sim/src/defs/cults/units`) | 5 → **7** | 4 → **3** |
| Gunner (`cults/units/gunner.rs` about 25, 47) | 5 → **7** | 5, kept (6 with Long Barrels, `LONG_BARRELS`, `cults/research.rs` about 150) |
| Recruit (`cults/units/recruit.rs` about 25) | 5 → **7** | melee, kept |
| Legionnaire, Rifle and Sabre (`colonists/units/rifle_legionnaire.rs` about 46, `sabre_legionnaire.rs` about 28) | 5 → **7** | Rifle 4, kept; Sabre melee |
| Slinger, Missile and Rifle (`colonists/units/slinger_missile.rs` about 44, 65; the Rifle form shares the sight) | 5 → **7** | Missile 4 → **6**; Rifle 4, kept |
| Assault Bike (`syndicate/units/assault_bike.rs` about 61) | 7, kept | 5 → **6** (a placeholder value in the design) |
| Demolisher (`colonists/units/demolisher.rs`) | 8, kept | 8, kept |

Not changed: the Field Engineer, the Drone Operator, the Disciple, the Psion, the Drone, other vehicles, aircraft and structures.

## What is done (M19-G's to M19-Gd's commit, coded from this map: don't trace first; trace only what then fails)
- **The values**, every one in the table, each def's own test and doc at the new number; Reinforced Barrels gives 4. Docs and playtest guides at the new numbers.
- **The first full run: 194 failures across 23 test programs** (`target/full_run.txt`). Every one examined so far is explained by the new values; no fault found.
- **The library is green**, but `golden_area_attacks_with_test_throwers` (goal 4). Among its fixes: the Stasis scene's body is a Field Engineer, frozen 120 ticks (`sim/stasis/tests/untouched.rs` about 276: the cap is 128); the queued cast's scene removes the enemy and the hidden units first (`sim/cast_on/tests.rs` about 303); the Bike's "ahead" Drone at tile (19, 9) (`orders/approach/tests.rs` about 339). Where a test used an infantry unit as a body whose numbers it counts on, a Field Engineer (sight 5, unarmed) stands in.
- **`sim_combat`: 46 failures** in the first run of it. **Moved by M19-Gd, never compiled or run, check these first**:
  - `combat_phases.rs`: the cadence test's target is a Field Engineer at (380, 250), the stops 64 su further on, the attack ticks [15, 32] and [10, 27, 44] counted by hand;
  - `target_priority.rs`: the longest range is `gu(3)`;
  - `combat_damage.rs`: Field Engineers stand in for the Guards that must never fire back (a Guard's Range 4 now beats a Peacekeeper's 3); hits of 10, ticks 52 to 55; removal ticks 19, 20, 21, 22, 28;
  - `behaviours_attack.rs`: Ranges 3 and 4; its note on two Guards trading hits until both fall shortly before tick 200 is unchecked.
- **Still failing in `sim_combat`, not looked at**: `assault_bike_min_range` (it hard-codes `gu(5.0)` about 86: the Bike's Range is 6), `attack_behind_friends` (5), `attack_move_own_movement` (5), `attack_move_leash`, `attack_move_reach` (6), `attack_reveal` (4: its setup's "out of player 1's sight" assert about 59), `behaviours_gate`, `behaviours_idle` (5), `behaviours_travel` (3), `behaviours_patrol`, `fog_delay` (2), `shroud::reveals` (2), `starting_exploration` (an old replay's recorded hash: re-record it as its doc says), `remembered_targets`, `target_lost`.
- **The other programs, not looked at** (from the first run): the Bunker's 6 more (`mechanics_research::barrels` expects 4.5 grid units, 312 su: now Range 4; `riot_shield`, 3); the air Shroud (1) and the Cults' `garrison::fire` (4: the Militant's Range is 3); two `cults_research` tests and `structures::a_peacekeeper_walks_around_a_generator`; the Bastion's ride and the Mirage's illusions (2); `oriented::range` (the Militant at 4 grid units), paths and replanning (5); the Null Chamber's buffs and `sonic_grenade` (6); the client (15: fog, fog_memory, riot_shield, the construction overlay, the Shroud, and `golden_games_play_back_in_the_client`); all 56 goldens in `sim_golden`.

## Goals, in this order (amend your commit after each)
A later agent takes what you leave: work down the list, commit as you go, and stop cleanly at the Director's context message.
1. **`sim_combat`** (your first command): the four files M19-Gd moved first, then its other failures, as goal 2 says; run it again green.
2. **The integration programs**, one at a time, in this order: the Bunker's; the Cults' and the Shroud's; the rest of the sim's; then the client's `game` program (but its golden playback, which waits for the goldens). Run a program by its name (`cargo test --workspace --test sim_combat --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' | head -60`), fix its failures, run it again green, then the next. For each test the values move:
   - its expectation moves, checked by hand against the new numbers, its doc saying why;
   - a scene's setup moves only to keep what the scene shows, its doc saying so; where a test uses an infantry unit only as a generic body whose sight or range the test counts on, a unit whose numbers didn't change (the Field Engineer, sight 5, as Gc did) keeps the test about what it tests;
   - a failure the values don't explain is a fault: report it, `#[ignore]` the test with the finding in its attribute, and go on.
3. **The three docs**: `docs/architecture/combat.md` about 949 and `docs/playtest/m5.md` about 159 to 161 say the Rocketman's sight 6 is below its lock 7: now equal; settle them against `crates/sim/tests/rocketman/anti_air.rs` (its docs about 83 and 124 give Range 6 and sight 6). `docs/architecture/replays-and-golden-hashes.md` about 175 and 237 (golden narratives).
4. **The goldens**: sight 7 changes what every player has explored from tick 0, so every golden differs from its start: re-record them all (`SC_BLESS=1 cargo test --workspace --test sim_golden`), and say so once in your commit message. A script's assert that then fails: a tick-exact one goes to its new tick, its doc saying why; an outcome assert that is its scenario's point is kept by the least change of setup, its doc saying why. Then the library's `golden_area_attacks_with_test_throwers` (re-record it as its doc says) and the client's playback (`cargo test --workspace --test game golden_games_play_back_in_the_client`).
5. **The design's checks as tests**, as M19-Gb planned:
   - **One table test in `combat_range.rs`**, its helper `opens_fire`: each attacker stands at (96, 96), a tile's centre, the target's edge at `gu(Range)` and then `gu(Range) + 1`; set each player's faction from its unit's def; count `Attacked { attacker }` and `ProjectileLaunched { shooter }` over 64 ticks, and assert the attacker sees the target. Rows: the Peacekeeper 3, and 4 with `Tech::ReinforcedBarrels` (`t.grant_at(1, P1, tech)`); the Rocketman 7, Guard 4, Agent 2, Grenadier 5, Militant 3; the Gunner 5, and 6 with `Tech::LongBarrels`; the Rifle Legionnaire 4, the Slinger (Missile) 6 against a Dragonfly, the Slinger (Rifle) 4, the Assault Bike 6, the Demolisher 8. Then the ladder: the Rocketman out-ranges the Slinger (Missile) by 1 grid unit and the Grenadier by 2.
   - **The Demolisher against a Bunker holding Rocketmen**: on level ground, with vision, it burns the Bunker without taking a hit (8 against 8, won through the footprints' edges), on the `siege` scene in `crates/sim/tests/demolisher.rs` (about 141) with the garrison helpers `bunker`, `fill` and `target` in `crates/sim/tests/bunker/garrison.rs` (about 17, 51, 59); occupants fire from the Bunker's centre with a +1 Range bonus.

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; again at the end, green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: in `recruit.rs` change only the sight's line and its doc. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit: amend the one you cherry-picked, its subject `M19-G: infantry sight 7 and the lowered range ladder` (drop the `WIP `), its message's state paragraph rewritten to what the commit holds. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any other number**: speeds, damage, MinRanges, timings, prices, and any unit not in the table. **Any rule**: acquisition reach, targeting or movement stay as built.
- **The computer players' code.** Their games move; report how.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: what is green (each program); what you moved (by program, with the reason in a few words); any fault found (the test, the finding); what is left, as a map for the next agent (programs not yet green, each with its failing tests; the goals not started); the checks run.
