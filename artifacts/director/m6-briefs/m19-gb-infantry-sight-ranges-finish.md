# Task M19-Gb: finish M19-G (infantry sight 7 and the lowered range ladder): compile, the moved tests, the design's checks, the goldens

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M19-G's work in progress (one commit, never compiled), seed your build cache from its worktree, and build, in the background:
`git cherry-pick 76722e297 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab64948725e3a5355/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -60`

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

## What is done (M19-G's commit, coded from this map: don't trace first; trace only what then fails)
- **The values**, every one in the table, in `crates/sim/src/defs/`, each def's own test and doc comment at the new number (the Peacekeeper, Rocketman, Guard, Agent, Grenadier, Assault Bike, Militant, Gunner, the shared Cults check `cults/tests.rs` about 39, both Legionnaires, the Slinger (Missile)); the Rocketman's test pins LockRange equal to Range, and a missile at Range taking 9 frames; Reinforced Barrels gives 4 (`gdo/mechanics_research.rs` about 150).
- **Docs updated**: `docs/architecture/object-model-types.md` about 87, `movement.md` about 96, `sim-scenarios-and-tests-factions.md` about 165; playtest guides `m11.md` about 145 and `m12.md` about 190 (grenades thrown within the unit's ground weapon's Range, `orders/throw_grenade.rs` about 54), `m5.md` about 130 (Guards and Militants swapped: Militants no longer out-range Sparrows), `m3.md` about 79 (the attack from the fog uses a Rocketman from 7).
- **Tests moved for sight 7, never run**: `crates/sim/tests/vision.rs` (`the_edge_of_sight_is_exact`, 149 tiles: the lone Peacekeeper's check; `high_ground_…`, its map widened to 26; `explored_tiles_stay_explored`, map 40 by 16; `an_object_is_seen_…`, the Peacekeeper 2 tiles west); `crates/sim/tests/colonists.rs` about 152 (the Legionnaires' sight 7).
- **Not compiled, nothing run.**

## Goals, in this order (amend your commit after each)
1. **Compile**, then `cargo test --workspace --lib defs::`, `--test sim_combat combat_range`, `--test sim_game vision`; fix what fails. Known: `crates/sim/tests/combat_range.rs` about 65 and 85 assume the Peacekeeper's Range 4 (256 su) and the Guard's 3 (192 su): now 192 and 256. `recruit.rs` about 109's doc still gives SightRange 5: 7.
2. **The design's checks as tests** (M19-G's plan, yours to follow: one table test in `combat_range.rs`: each attacker alone on Hold, the target's edge at its Range fires and at Range plus 1 su doesn't, counting `SimEvent::Attacked` or `ProjectileLaunched` over about 64 ticks; a Guard as the target, a Dragonfly for the Slinger (Missile), as `crates/sim/tests/slinger.rs` about 37 does; aligned so the target's tile is in sight):
   - each unit in the table opens fire at its Range, and not before;
   - **a Rocketman out-ranges a Slinger (Missile) by 1 grid unit and a Grenadier by 2**: the ladder gives 7, 6 and 5 (the change's own wording, "by 1 each", is with the Designer);
   - a lone Rocketman sees and fires at an enemy 7 grid units away (the lone Peacekeeper's 7 is `the_edge_of_sight_is_exact`);
   - a Target Lock 7 grid units off completes, and one whose target moves beyond 7 breaks;
   - a Gunner with Long Barrels fires from 6, a Peacekeeper with Reinforced Barrels from 4;
   - on level ground, with vision, a Demolisher burns a Bunker holding Rocketmen without taking a hit (8 against 8, won through the footprints' edges).
3. **The rest**: the full run (below). For each test the values move (an engagement's range, a unit that now notices an enemy 6 grid units away and walks to it, a fight's winner):
   - its expectation moves, checked by hand against the new numbers, its doc saying why;
   - a scene's setup moves only to keep what the scene shows, its doc saying so;
   - a failure the values don't explain is a fault: report it.

   Three docs wait on the run: `docs/architecture/combat.md` about 949 and `docs/playtest/m5.md` about 159 to 161 (the Rocketman's sight was below its lock; now equal; the Sparrow-strafing claim stands on `crates/sim/tests/rocketman/anti_air.rs`), and `docs/architecture/replays-and-golden-hashes.md` about 175 and 237 (golden narratives).

   **The goldens** move with nearly every fight:
   - for each, find the first tick an infantry unit's sight or range touches it (a first engagement), against the tick where it first differs;
   - re-record it (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`), each listed in your commit message with what moves it;
   - a script's assert that moves: a tick-exact one goes to its new tick, its doc saying why;
   - then the client's playback (`cargo test --workspace --test game golden_games_play_back_in_the_client`).

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`; again at the end, green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: in `recruit.rs` change only the sight's line and its doc. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit: amend the one you cherry-picked, its subject `M19-G: infantry sight 7 and the lowered range ladder` (drop the `WIP `). Its message ends with:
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
At most 12 lines:
- the values, and what `docs/` held;
- the design's checks, each green or not;
- the tests the values moved, each with why;
- the goldens re-recorded, each with its first touched tick against its first changed one;
- the computer players' games, what moved;
- the checks, each green or not;
- any gap.
