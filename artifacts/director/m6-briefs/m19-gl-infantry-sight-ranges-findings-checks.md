# Task M19-Gl: finish M19-G (infantry sight 7 and the lowered range ladder): the client's last tests, `reach_inset`'s two findings, the design's two checks

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M19-G's work in progress (one commit), seed your build cache from M19-Gk's worktree (`target/edits/sub.py` applies batched exact replacements, `target/edits/reflow.py <files>` re-wraps doc lines over 120 columns), and run the client's failing test, in the background:
`git cherry-pick 18df42b2d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aada8db3369311644/target target && cargo test --workspace --test game the_ghost_is_green_or_red_tile_by_tile_by_the_placement_rules 2>&1 | grep -E '^error|panicked|FAILED|test result' -A5 | head -30`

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

## What is done (M19-G's to M19-Gk's commit, coded from this map: don't trace first; trace only what then fails)
- **The values**, every one in the table, each def's own test and doc at the new number; Reinforced Barrels gives 4. Docs and playtest guides at the new numbers.
- **Green**: the library (but one golden), every sim test program (but `sim_golden`, and `sim_combat`'s `starting_exploration`, which replays a golden: a later batch's; and `reach_inset`'s two `#[ignore]`d findings, yours below), and the client's `game` program but the four below (and its golden playback, a later batch's).
- **How scenes were kept** (the patterns so far): where a scene counts on a Range-3 Guard, a Peacekeeper (now Range 3) stands in, and the reverse; every infantry unit now sees 7, so it notices enemies 6 grid units away (the larger of sight less 1 and Range), and no infantry weapon out-reaches it but the Rocketman's 7: a scene shot from the fog has a Field Engineer (sight 5, unarmed) for its victim; a shooter that must out-reach a sight of 7 is a Gunner (Range 5, 6 with Long Barrels) or a Rocketman (7; its missile is an area shot that misses a walking target); a bound or tick that moves is checked by a hand count or a measurement before it is written, and its doc gives the new figure.
- **The client's last ones**:
  - `commands::construction::ghost_and_overlay::the_ghost_is_green_or_red_tile_by_tile_by_the_placement_rules` panics "the ghost" about 48: the case `at(28, 4)` shows no ghost (the dark tiles moved to (28, 4) to (29, 5) for sight 7; the overlay test on the same tiles passes): check the hover, the camera, or whether the tile is in the build area;
  - `combat::shroud` (Militants at 9 and 3.2 grid units) and `commands::riot_shield::target` (the enemy at (975, 950)) were edited and never run alone;
  - `cargo fmt --all` and `target/edits/reflow.py` were not run on `crates/game/tests/fog_memory/main.rs`, `shots.rs`, `area_attacks.rs`, `fog.rs`, `combat/shroud.rs`, `commands/construction.rs`, `ghost_and_overlay.rs`, `commands/riot_shield/target.rs`, nor on `crates/sim/tests/mirage/illusions.rs` (its long assertion message); the `VICTIM` const's doc in `fog_memory/main.rs` reads clumsily.
- **`reach_inset`'s two findings** (`crates/sim/tests/reach_inset/`, its scenes copies of `sim_combat`'s with the acquisition reach's sight inset at 0, so the reach is the unbuffed sight, now 7):
  - `eight_sabres_on_a_deployment_center…` (`attack_behind_friends/no_room.rs` about 407, `#[ignore]`d): in the layout `Column 64 250` a Sabre retakes the structure on its attack-move out of its weapon's reach and never strikes. Possibly a fault, not the values';
  - `a_firing_position_just_before_a_step_down…` (`attack_move_reach.rs` about 135, `#[ignore]`d): the scene needs a shooter whose Range plus the high ground's 1 equals its sight; M19-Gi put an Assault Bike in, which never fires in 100 ticks (not traced). A Gunner with Long Barrels (Range 6, sight 7) is the infantry that fits, as the scene's first shooter was infantry.

## Your goals, in this order (amend your commit after each)
1. **The client** (your first command): the ghost's case, then `combat::shroud` and `commands::riot_shield::target` alone, then the `game` program whole (`cargo test --workspace --test game --no-fail-fast > target/game_run.txt 2>&1`; grep it), green but `replay::golden_games_play_back_in_the_client`; `cargo fmt --all`, the re-wraps and the `VICTIM` doc.
2. **`reach_inset`'s two findings**, each traced once:
   - the Sabres: find why the Sabre takes the structure again out of reach and never strikes. If it is a rule as built with the reach at sight 7 (`systems/controls/behaviors.md > BaseAutoTargeting`), keep the scene's point with the least change, its doc saying why; if it is a fault, fix it only if the fix is small and plainly in the rule's spirit (a test of its own beside the fix), else leave the test `#[ignore]`d with the finding and report it;
   - the step-down: a Gunner with `Tech::LongBarrels` in the Bike's place (or say why it can't be), the test green, its doc saying why that unit.
3. **The design's two checks as tests** (M19-Gb's plan):
   - **One table test in `combat_range.rs`**, its helper `opens_fire`: each attacker stands at (96, 96), a tile's centre, the target's edge at `gu(Range)` and then `gu(Range) + 1`; set each player's faction from its unit's def; count `Attacked { attacker }` and `ProjectileLaunched { shooter }` over 64 ticks, and assert the attacker sees the target. Rows: the Peacekeeper 3, and 4 with `Tech::ReinforcedBarrels` (`t.grant_at(1, P1, tech)`); the Rocketman 7, Guard 4, Agent 2, Grenadier 5, Militant 3; the Gunner 5, and 6 with `Tech::LongBarrels`; the Rifle Legionnaire 4, the Slinger (Missile) 6 against a Dragonfly, the Slinger (Rifle) 4, the Assault Bike 6, the Demolisher 8. Then the ladder: the Rocketman out-ranges the Slinger (Missile) by 1 grid unit and the Grenadier by 2.
   - **The Demolisher against a Bunker holding Rocketmen**: on level ground, with vision, it burns the Bunker without taking a hit (8 against 8, won through the footprints' edges), on the `siege` scene in `crates/sim/tests/demolisher.rs` (about 141) with the garrison helpers `bunker`, `fill` and `target` in `crates/sim/tests/bunker/garrison.rs` (about 17, 51, 59); occupants fire from the Bunker's centre with a +1 Range bonus.


Run each program whole and green after your edits to it. For each test the values move:
- its expectation moves, checked by hand against the new numbers, its doc saying why;
- a scene's setup moves only to keep what the scene shows, its doc saying so;
- a failure the values don't explain is a fault: report it.

Stop when goal 3 is done, or at the Director's context message. A later batch takes the goldens (with `starting_exploration`, the library's golden and the client's playback), the three docs and the commit message: touch none of them.

## Checks, once each at the end
Each program you took, whole, green; `cargo fmt --all`; doc lines within 120 columns (`target/edits/reflow.py` on the files you touched). The full run and the other checks come at the chain's end.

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
At most 12 lines: the client's result; each finding, what the trace found and what you did; the two check tests, each green or not; any fault found; what is left, as a map for the next agent; the checks run.
