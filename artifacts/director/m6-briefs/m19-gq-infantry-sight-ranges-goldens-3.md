# Task M19-Gq: finish M19-G (infantry sight 7 and the lowered range ladder): three golden scenes, the goldens, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M19-G's work in progress (one commit), seed your build cache from M19-Gp's worktree (`target/edits/sub.py` applies batched exact replacements, `target/edits/reflow.py <files>` re-wraps doc lines over 120 columns), and run the goldens' program whole, in the background:
`git cherry-pick ce1048f0d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a77a704f04d30ac1c/target target && cargo test --workspace --test sim_golden --no-fail-fast > target/golden_run.txt 2>&1; grep -E '^error' -A7 target/golden_run.txt | head -20; grep -E '^test .* FAILED|^test result' target/golden_run.txt`
Expected: `riot_shield`, `grenade` and `shroud` fail, the rest pass.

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

## What is done (M19-G's to M19-Gp's commit, coded from this map: don't trace first; trace only what then fails)
- **The values**, every one in the table, each def's own test and doc at the new number; Reinforced Barrels gives 4. Docs and playtest guides at the new numbers; the design's two checks as tests, green.
- **Green, each program whole**: every sim program but `sim_golden` and `sim_combat`'s `starting_exploration` (it replays a golden's recorded game); the library but `golden_area_attacks_with_test_throwers`; the client's `game` but `replay::golden_games_play_back_in_the_client`. No fault found in the whole chain: every failure was the values'.
- **`sim_golden`**: every golden re-recorded (`SC_BLESS=1`) but the three below, whose scripts fail. Scenes moved, each in `crates/sim/tests/golden/` (keep them, but for the docs below): `units.rs` `fog_chase` (the Guard on tile (6, 5), the chaser's bounds 8 to 44 grid units); `colonists.rs` (the Carrier dies and throws in tick 3092); `mirage.rs` (`DEATH` 1738); `anti_air.rs` (`locked_hits` 4); `artillery.rs` (the Peacekeeper at x 1520 su); `garrison.rs` (four Gunners inside, the Grenadiers from x 26); `prayer_mobile.rs` (on tile (8, 12), the Militants 1 tile ahead); `syndicate_vehicles.rs` (`FIRST_BLAST` 1378, two rounds, `END` 1580); `syndicate_transport.rs` (`DIES` 1361); `cults.rs` (`VERSUS_END` 2791, the Cults still win); `syndicate.rs` (`VERSUS_END` 4070, the GDO still wins).
- **`shrine.rs`, fixed and re-recorded** (by M19-Gp): with sight 7 the Militants notice the Agents while these still walk side by side, and each outer Militant, as near two Agents, took the lower id; the middle Agent now starts one tile ahead (about 103, `[(1, 7), (2, 9), (1, 11)]`), the nearest to all three; its docs (about 22 and 84) say why. M19-Go's three guesses are edited back.
- **The three that fail**, M19-Gp's map (each in `crates/sim/tests/golden/`):
  - `main.rs` `riot_shield` (the expect about 223, the doc about 184 to 188): the expect is `[1, 2, 3]`, "the Guard killed none", while the doc says the Guard "takes #2 with it"; with Range 4 the Guard kills #2.
  - `grenade.rs`: the third launch comes in tick `AGAIN` (250), not `AGAIN + 1`: where the Grenadier comes out of the Tunnel, the clump is already within the grenade's Range of 5.
  - `shroud.rs`: at tick 311 the clouds list is empty where `[[2]]` is asserted: `DRY_2` (about 39, now 289) is not Disciple 2's real drying tick; the narrative (about 80 to 96: ticks 178, 297, 321, 342, 393, 395) and `FINISH`, `TURN`, `END` are unchecked since.
- **Docs that tell history** (M19-Go's; each says why in the present, what the values make happen, or the clause goes): `colonists.rs` "(15 ticks earlier than before sight 7, …)"; `mirage.rs` "34 ticks sooner than before the Guard's Range of 4 and sight 7, …"; `syndicate_vehicles.rs` "(…; was 1572 before the Bikes' Range of 6)"; `units.rs` "(it was 4 before the Range came down)"; `artillery.rs` "(it stood 1650 su east, 4.3 away, before the sight of 7)". Docs that don't say why: `anti_air.rs`'s `locked_hits` 4 (what the Rocketman's Range and sight of 7 change in the count, measured); `prayer_mobile.rs`'s moved spots; `garrison.rs`'s Grenadiers "a way behind".

## Your goals, in this order (amend your commit after each)
1. **The three scenes**, each probed before any edit (a temporary `eprintln!` in the scene's `during` closure, run with `-- --nocapture`, its output grepped, never read whole; the `eprintln!` removed after), then re-recorded (`SC_BLESS=1 cargo test --workspace --test sim_golden <filter>`) and run without `SC_BLESS`:
   - `riot_shield`: confirm the Guard kills #2; the expect to `[1, 3]`, its message and the doc saying why in the present (the Guard's Range of 4);
   - `grenade`: the expect's `AGAIN + 1` (about 193) to `AGAIN`, its message and the doc (about 87 to 88) saying why (the clump within the Range of 5 where the Grenadier comes out);
   - `shroud`: print Disciple 2's energy and `clouds(sim)` each tick from 236 to 320; `DRY_2` to the tick its cloud really dries; then each tick the narrative and the constants name, checked against the probe, its doc saying why.
   A guess that doesn't help is edited back at once.
2. **The docs that tell history or don't say why**, above.
3. **The goldens whole**: `SC_BLESS=1 cargo test --workspace --test sim_golden`, then without it, green; then `starting_exploration::an_old_replay_without_the_option_replays_to_its_recorded_hash` and the library's `golden_area_attacks_with_test_throwers`, each re-recorded as its doc says; then the client's playback (`cargo test --workspace --test game golden_games_play_back_in_the_client`).
4. **The docs**:
   - `docs/architecture/combat.md` about 949 and `docs/playtest/m5.md` about 159 to 161 say the Rocketman's sight 6 is below its lock 7: now both are 7; settle them against `crates/sim/tests/rocketman/anti_air.rs`, whose docs (about 83 and 124) give Range 6 and sight 6: bring those to 7 too;
   - `docs/architecture/replays-and-golden-hashes.md` about 175 and 237 (the goldens' narratives): what each says that the new values change;
   - `target/edits/reflow.py` on every file you or M19-Go touched (`artillery.rs` about 16 and `garrison.rs` about 28 are over 120 columns).
5. **The commit message**: amend the one commit, its subject `M19-G: infantry sight 7 and the lowered range ladder` (no `WIP `); a body of short paragraphs: the values; the docs and playtest guides; the design's two checks as tests; the tests the values moved, by program, with the patterns used (the swaps of Guard and Peacekeeper, the Field Engineer as a body, the Gunner or the Rocketman as a long-ranged shooter, the Transporter as a still air target); the goldens, all re-recorded since sight 7 changes the exploration from tick 0, and the scenes whose setup moved; no fault found. It ends with the trailer below.
6. **The checks** (below), each once at the end.

For each test the values move:
- its expectation moves, checked by hand against the new numbers, its doc saying why;
- a scene's setup moves only to keep what the scene shows, its doc saying so;
- a failure the values don't explain is a fault: report it.

Stop when goal 6 is done, or at the Director's context message.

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
At most 12 lines: the three scenes (what the values changed in each, what moved); the goldens whole; the docs; the checks, each green or not; any fault found; what is left, if anything, as a map for the next agent.
