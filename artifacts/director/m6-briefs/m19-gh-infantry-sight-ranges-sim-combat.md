# Task M19-Gh: finish M19-G (infantry sight 7 and the lowered range ladder): the tests the values move in `sim_combat`

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M19-G's work in progress (one commit), seed your build cache from M19-Gg's worktree (its `target/combat_run4.txt` holds `sim_combat`'s panic lines; `target/edits/sub.py` applies batched exact replacements, `target/edits/reflow.py <files>` re-wraps doc lines over 120 columns), and run `sim_combat`, in the background:
`git cherry-pick aba40dc8c && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a87815b1b5e179db7/target target && cargo test --workspace --test sim_combat --no-fail-fast > target/combat_run5.txt 2>&1; grep -E '^error' -A7 target/combat_run5.txt | head -40; grep -E '^test .* FAILED|^test result' target/combat_run5.txt | head -60`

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

## What is done (M19-G's to M19-Gg's commit, coded from this map: don't trace first; trace only what then fails)
- **The values**, every one in the table, each def's own test and doc at the new number; Reinforced Barrels gives 4. Docs and playtest guides at the new numbers. The library is green but one golden (a later batch's).
- **Green in `sim_combat`**: `combat_phases`, `assault_bike_min_range`, `attack_reveal`, `target_priority`, `combat_damage`, `behaviours_attack`, `behaviours_gate`, `attack_behind_friends`, `attack_move_own_movement`, `attack_move_reach`. No fault found: every failure so far is explained by the new values.
- **How scenes were kept** (the patterns so far):
  - where a scene counts on a Range-3 Guard, a Peacekeeper (now Range 3) stands in (a const `PK`, the test renamed, as in `attack_move_reach/scene.rs`); where one counts on a Range-4 Peacekeeper, a Guard (now 4). Mind the widths: a Peacekeeper is 24 su wide, a Guard 36, and a blocked unit that strays over 32 su from where it planned (`SAME_ROUTE_SU`, `orders/reach.rs` about 181) plans again and clears its rejections: where that matters, keep the Guard and move the target, as `attack_move_own_movement`'s corridor test does;
  - both now see 7, so they notice enemies 6 grid units away (the larger of sight less 1 and Range): check what each now notices;
  - a body whose numbers a test counts on is a Field Engineer (sight 5, unarmed); a shooter that must out-reach a sight of 7 is a Gunner (Range 5, 6 with Long Barrels) or a Rocketman (7);
  - a bound or tick that moves is checked by a hand count or a measurement before it is written, and its doc gives the new figure; a figure that can't be measured again goes from the doc.
- **Left in `sim_combat` (17)**, their panic lines in `target/combat_run4.txt`, in this order:
  1. `attack_move_leash.rs` about 73: spawn `PK` instead of `GUARD` for unit 1 in `after_a_fight…` only (the detour test about 159 keeps `GUARD`): with Range 4 a firing position on the Drone, its edge at y 802, falls inside the 584 leash line; with Range 3 it doesn't. The comment about 114 ("SightRange 5 less 1") and its assert's `gu(4.0)` become 6.
  2. `behaviours_idle` (5), `behaviours_travel` (3; for one, unit 2 walks into the Guards' range), `behaviours_patrol` (1), `fog_delay` (2), `shroud/reveals` (2, below), `remembered_targets` (1: the units stop earlier, at sight 7), `starting_exploration` (1: an old replay's recorded hash, re-recorded as its doc says), `target_lost` (1).
- **`shot_into_the_cloud`'s map** (`shroud/reveals.rs` about 52): the Militant now sees the Peacekeeper on (14, 4), which can't reach it; any sight-7 attacker on (14, 4) also sees the Disciple on (7, 4) (8 grid units down). Take (b) if the Cloud's radius covers it (`CLOUD.radius`, `defs/cults/units/disciple.rs` about 131): a Gunner on (14, 4), the Militant at x 532, the Disciple on (5, 4) with the plate on (7, 5) moving with it; else (a): a Gunner with `Tech::LongBarrels` on (16, 4), its player's faction the Cults, the buffered damage asserted at the Gunner's 16.

## Your goal: `sim_combat` green, and stop there
Work down the list above, amending your commit after each file. Move a test, then run it by name before the next (`cargo test --workspace --test sim_combat <name> 2>&1 | grep -E 'panicked|FAILED|test result' -A3 | head -30`): a hand count is checked by its run, never carried forward unrun. For each test the values move:
- its expectation moves, checked by hand against the new numbers, its doc saying why;
- a scene's setup moves only to keep what the scene shows, its doc saying so;
- a failure the values don't explain is a fault: report it, `#[ignore]` the test with the finding in its attribute, and go on.

When the list is done, run `sim_combat` whole, green, then stop and report. Later batches take the other programs, the three docs, the goldens and the design's two check tests: touch none of them.

## Checks, once each at the end
`sim_combat` whole, green; `cargo fmt --all`; doc lines within 120 columns (`target/edits/reflow.py` on the files you touched). The full run and the other checks come at the chain's end.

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
At most 12 lines: `sim_combat`'s result; what you moved (by file, the reason in a few words); any fault found (the test, the finding); what is left, as a map for the next agent; the checks run.
