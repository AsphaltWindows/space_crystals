# Task M19-Gp: finish M19-G (infantry sight 7 and the lowered range ladder): four golden scenes, the goldens, the docs, the checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M19-G's work in progress (one commit), seed your build cache from M19-Go's worktree (`target/edits/sub.py` applies batched exact replacements, `target/edits/reflow.py <files>` re-wraps doc lines over 120 columns), and build the goldens' program, in the background:
`git cherry-pick 080033eed && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ae9f1c62cf52a13ab/target target && cargo test --workspace --test sim_golden --no-run 2>&1 | grep -E '^error' -A7 | head -20`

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

## What is done (M19-G's to M19-Go's commit, coded from this map: don't trace first; trace only what then fails)
- **The values**, every one in the table, each def's own test and doc at the new number; Reinforced Barrels gives 4. Docs and playtest guides at the new numbers; the design's two checks as tests, green.
- **Green, each program whole**: every sim program but `sim_golden` and `sim_combat`'s `starting_exploration` (it replays a golden's recorded game); the library but `golden_area_attacks_with_test_throwers`; the client's `game` but `replay::golden_games_play_back_in_the_client`. No fault found in the whole chain: every failure was the values'.
- **`sim_golden`**: every golden re-recorded (`SC_BLESS=1`) but four, whose scripts fail; 63 of its 67 tests green. Scenes moved, each in `crates/sim/tests/golden/` (keep them, but for the docs below): `units.rs` `fog_chase` (the Guard on tile (6, 5), the chaser's bounds 8 to 44 grid units); `colonists.rs` (the Carrier dies and throws in tick 3092); `mirage.rs` (`DEATH` 1738); `anti_air.rs` (`locked_hits` 4); `artillery.rs` (the Peacekeeper at x 1520 su); `garrison.rs` (four Gunners inside, the Grenadiers from x 26); `prayer_mobile.rs` (on tile (8, 12), the Militants 1 tile ahead); `syndicate_vehicles.rs` (`FIRST_BLAST` 1378, two rounds, `END` 1580); `syndicate_transport.rs` (`DIES` 1361); `cults.rs` (`VERSUS_END` 2791, the Cults still win); `syndicate.rs` (`VERSUS_END` 4070, the GDO still wins).
- **The four that fail**, M19-Go's findings (a probe of each failing tick first, then the fix):
  - `shrine.rs`: Militant 12 dies, so the alive list is [10] where [10, 12] is asserted. The Shrine's 75 energy is what lets `HEAL` (680) through.
  - `shroud.rs`: `JOIN` 55 and `REJOIN` 156 hold (were 67 and 163); at tick 311 the clouds list is empty where [[2]] is asserted, so `DRY_2` (now 289, was 308) is not the cloud's real drying tick. Its doc's narrative (about lines 80 to 96) and constants are stale.
  - `main.rs` `riot_shield` (about 189; its doc about 180 to 188; `SHIELDS_DOWN` about 233): the Guard (Range 4) now kills #2.
  - `grenade.rs`: the throw after the Tunnel launches in tick 250, not 251: from where the Grenadier comes out, its target is already within the grenade's Range of 5.
- **Tried and not helping, to edit back first** (each to M19-Gn's value): `shrine.rs` `ATTACK` 480 back to 520 and `FOCUS` 550 back to 590; `grenade.rs` the Tunnel on tile (13, 10) back to (12, 10); `main.rs` `riot_shield`'s Peacekeepers `at(4, y)` back to `at(3, y)`.
- **Docs that tell history** (M19-Go's; each says why in the present, what the values make happen, or the clause goes): `colonists.rs` "(15 ticks earlier than before sight 7, …)"; `mirage.rs` "34 ticks sooner than before the Guard's Range of 4 and sight 7, …"; `syndicate_vehicles.rs` "(…; was 1572 before the Bikes' Range of 6)"; `units.rs` "(it was 4 before the Range came down)"; `artillery.rs` "(it stood 1650 su east, 4.3 away, before the sight of 7)". Docs that don't say why: `anti_air.rs`'s `locked_hits` 4 (what the Rocketman's Range and sight of 7 change in the count, measured); `prayer_mobile.rs`'s moved spots; `garrison.rs`'s Grenadiers "a way behind".

## Your goals, in this order (amend your commit after each)
1. **The four scenes**, after the edits back above. For each: read its doc first, for what the scene shows; then probe the failing tick (print the ticks around it: the units' positions, targets and hits), find what the values changed, and take the least change: a tick-exact assert goes to its new tick, its doc saying why; an outcome that is the scene's point is kept by the least change of setup, its doc saying why. Re-record that one golden (`SC_BLESS=1 cargo test --workspace --test sim_golden <its test>`), then run it without `SC_BLESS`. Guesses that don't help are edited back at once.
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
At most 12 lines: the four scenes (what the values changed in each, what moved); the goldens whole; the docs; the checks, each green or not; any fault found; what is left, if anything, as a map for the next agent.
