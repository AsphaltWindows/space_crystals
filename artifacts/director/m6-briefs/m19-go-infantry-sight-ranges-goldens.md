# Task M19-Go: finish M19-G (infantry sight 7 and the lowered range ladder): the programs whole, the goldens, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M19-G's work in progress (one commit), seed your build cache from M19-Gn's worktree (`target/edits/sub.py` applies batched exact replacements, `target/edits/reflow.py <files>` re-wraps doc lines over 120 columns), and run `sim_combat` whole, in the background:
`git cherry-pick 05aecefd5 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6e63558ef659f166/target target && cargo test --workspace --test sim_combat --no-fail-fast > target/combat_run.txt 2>&1; grep -E '^error' -A7 target/combat_run.txt | head -30; grep -E '^test .* FAILED|^test result' target/combat_run.txt | head -20`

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

## What is done (M19-G's to M19-Gn's commit, coded from this map: don't trace first; trace only what then fails)
- **The values**, every one in the table, each def's own test and doc at the new number; Reinforced Barrels gives 4. Docs and playtest guides at the new numbers.
- **Every test program green when last run** (each file by name, most programs whole), but `sim_golden` (all 56 goldens), `sim_combat`'s `starting_exploration` (it replays a golden's recorded game), the library's `golden_area_attacks_with_test_throwers` and the client's `replay::golden_games_play_back_in_the_client`: yours. No fault found in the whole chain: every failure was the values'.
- **The design's two checks, green by name**: `each_unit_opens_fire_at_its_range_and_not_further` (`crates/sim/tests/combat_range.rs` about 246; the air target a Transporter, which holds still) and `it_burns_a_bunker_of_rocketmen_down_from_beyond_their_reach` (`crates/sim/tests/demolisher.rs` about 265). Never run whole after them: `sim_combat`, `sim_gdo_colonists`, `reach_inset`, `sim_cults`; never run on them: `cargo fmt --all` and `target/edits/reflow.py` (`combat_range.rs` about 271 and `demolisher.rs` about 186 and 333 are over 120 columns).
- **The golden `fog_chase`'s scene must move first**: `SC_BLESS=1 cargo test --workspace --test sim_golden golden_fog_chase` panics in its builder (`crates/sim/tests/golden/units.rs` about 139: "the chaser hit it before it got away"): with sight 7 the chase goes otherwise.
- **A doc fault**: `crates/sim/src/combat/occupants.rs`' module doc (about 14) says occupants measure Range and MinRange from the footprint's edge; the code measures from the structure's centre (`Shooter::reaches`, `range_distance`, `Shape::range_to`), as `systems/mechanics/garrisoning.md` says; only the point the shots leave from is the edge.

## Your goals, in this order (amend your commit after each)
1. **The programs whole** (your first command): `sim_combat` (green but `starting_exploration`), `sim_gdo_colonists`, `reach_inset`, `sim_cults`; then `cargo fmt --all` and `target/edits/reflow.py` on `combat_range.rs`, `demolisher.rs`, `reach_inset/attack_behind_friends/no_room.rs` and `reach_inset/attack_move_reach.rs`; then the `occupants.rs` doc, said right.
2. **The goldens**: sight 7 changes what every player has explored from tick 0, so every golden differs from its start.
   - First `fog_chase`'s scene (above): keep what it shows with the least change of setup, its doc saying why.
   - Then re-record them all (`SC_BLESS=1 cargo test --workspace --test sim_golden`), and run `sim_golden` again without it, green. A script's assert that then fails: a tick-exact one goes to its new tick, its doc saying why; an outcome assert that is its scenario's point is kept by the least change of setup, its doc saying why.
   - Then `starting_exploration::an_old_replay_without_the_option_replays_to_its_recorded_hash` and the library's `golden_area_attacks_with_test_throwers`, each re-recorded as its doc says; then the client's playback (`cargo test --workspace --test game golden_games_play_back_in_the_client`).
3. **The three docs**:
   - `docs/architecture/combat.md` about 949 and `docs/playtest/m5.md` about 159 to 161 say the Rocketman's sight 6 is below its lock 7: now both are 7; settle them against `crates/sim/tests/rocketman/anti_air.rs`, whose docs (about 83 and 124) give Range 6 and sight 6: bring those to 7 too;
   - `docs/architecture/replays-and-golden-hashes.md` about 175 and 237 (the goldens' narratives): what each says that the new values change.
4. **The commit message**: amend the one commit, its subject `M19-G: infantry sight 7 and the lowered range ladder` (no `WIP `); a body of short paragraphs: the values; the docs and playtest guides; the design's two checks as tests; the tests the values moved, by program, with the patterns used (the swaps of Guard and Peacekeeper, the Field Engineer as a body, the Gunner or the Rocketman as a long-ranged shooter, the Transporter as a still air target); the goldens, all re-recorded since sight 7 changes the exploration from tick 0, and the scenes whose setup moved; no fault found. It ends with the trailer below.
5. **The checks** (below), each once at the end.

For each test the values move:
- its expectation moves, checked by hand against the new numbers, its doc saying why;
- a scene's setup moves only to keep what the scene shows, its doc saying so;
- a failure the values don't explain is a fault: report it.

Stop when goal 5 is done, or at the Director's context message.

## Checks, once each at the end
- The full run, first: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`: green.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).

## Running beside you
**M18-R2** (round infantry and the Recruit's reach: the movement, the Cults' unit defs, gathering, sim tests across `crates/sim/tests/`) is paused on its own branch: in `recruit.rs` change only the sight's line and its doc. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit: amend the one you cherry-picked, its subject `M19-G: infantry sight 7 and the lowered range ladder` (drop the `WIP `), its message's state paragraph rewritten to what the commit holds. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Amend as `git add -A && git commit -q --amend --no-edit` (a new message: `git commit -q --amend -F target/msg.txt`), never `commit -a --amend`.
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Any other number**: speeds, damage, MinRanges, timings, prices, and any unit not in the table. **Any rule**: acquisition reach, targeting or movement stay as built.
- **The computer players' code.** Their games move; report how.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the programs whole; the goldens (the scenes whose setup moved, the asserts that moved and why); the docs; the checks, each green or not; any fault found; what is left, if anything, as a map for the next agent.
