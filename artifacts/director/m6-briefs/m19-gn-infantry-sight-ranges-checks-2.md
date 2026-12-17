# Task M19-Gn: finish M19-G (infantry sight 7 and the lowered range ladder): the design's two checks as tests

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Take M19-G's work in progress (one commit), seed your build cache from M19-Gm's worktree (`target/edits/sub.py` applies batched exact replacements, `target/edits/reflow.py <files>` re-wraps doc lines over 120 columns), and run the table test as it stands, in the background:
`git cherry-pick fb00331e7 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a265b8cc427138240/target target && cargo test --workspace --test sim_combat each_unit_opens_fire_at_its_range_and_not_further 2>&1 | grep -E '^error|panicked|FAILED|test result' -A5 | head -30`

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

## What is done (M19-G's to M19-Gm's commit, coded from this map: don't trace first; trace only what then fails)
- **The values**, every one in the table, each def's own test and doc at the new number; Reinforced Barrels gives 4. Docs and playtest guides at the new numbers.
- **Green**: the library (but one golden), every sim test program (but `sim_golden` and `sim_combat`'s `starting_exploration`, which replays a golden), `reach_inset` whole by name (its two tests un-ignored and green: the Sabres', the step-down's on a Gunner with Long Barrels), and the client's `game` program (but its golden playback). The goldens are a later batch's. No fault found in the whole chain.
- **The table test, written and failing** (`crates/sim/tests/combat_range.rs` about 190 to 275: `opens_fire` and `each_unit_opens_fire_at_its_range_and_not_further`; the target an unarmed Drone, a Dragonfly for the air rows): green so far for the Peacekeeper at 3, at 4 with Reinforced Barrels, and the Rocketman at 7 on a Drone. Failing: an extra Rocketman row on a Dragonfly, which fires at Range plus 1 su too, because an idle Dragonfly circles (it moved from x 576 to 482, a loop of about 70 su, despite Hold); the Slinger (Missile)'s row on a Dragonfly fails the same way; the rows after it never ran.
- **The Demolisher against a Bunker of Rocketmen, planned, not started**: the `siege` scene (`crates/sim/tests/demolisher.rs` about 141) sets player 2 to the Cults (`field`); the garrison helpers (`crates/sim/tests/bunker/garrison.rs` about 17, 51, 59) are private and tied to player 1's Bunker as `ObjectId(3)` on tile (12, 10). Both files are in `sim_gdo_colonists`. M19-Gm's plan: a scene in `demolisher.rs` with player 2 the GDO and its Bunker on tile (column, 6), its door on the west side; four Rocketmen enter it; then player 2's Field Engineer spotter goes 2 grid units west of the Demolisher, on Hold; then the Demolisher (80 by 56 su: half-length 40 against the Bunker's 64) is ordered to attack; step, with a bound, until the Bunker falls, and assert no `Hit` on the Demolisher.

## Your goals, in this order (amend your commit after each)
1. **The table test green**:
   - the air rows need a target that holds still: check whether the Transporter (`crates/sim/src/defs/colonists/units/transporter.rs`, an unarmed hovering aircraft) stays put on Hold; if it does, it is the air target; if no aircraft holds still, measure the gap from the shooter's centre to the target's edge at each launch's tick instead, and assert every launch is within Range and the first comes once the gap reaches it;
   - drop the extra Rocketman row on an aircraft: the ladder (the Rocketman out-ranges the Slinger (Missile) by 1 grid unit and the Grenadier by 2) is checked on the rows' own Ranges, each row verified by its own run;
   - run the remaining rows (the Guard 4, Agent 2, Grenadier 5, Militant 3, the Gunner 5 and 6 with Long Barrels, the Rifle Legionnaire 4, the Slinger (Missile) 6, the Slinger (Rifle) 4, the Assault Bike 6, the Demolisher 8); a row that fails is checked by hand against its def before anything moves, and a unit that can't be tested this way (a MinRange, a shot that needs a lock) is said so in the test's doc.
2. **The Demolisher against a Bunker of Rocketmen**, by M19-Gm's plan: on level ground, with vision, it burns the Bunker without taking a hit (`factions/colonists/units/demolisher.md`'s and the Rocketman's Ranges, 8 against 8 with the Bunker's bonus, won through the footprints' edges). If it takes a hit, measure the gaps (its centre to the Bunker's edge, the Bunker's centre to its edge) at the first hit, and report it as a finding against the design's check rather than bend the scene.
3. **The programs you touched, each whole**: `sim_combat`, `sim_gdo_colonists`, `reach_inset`, `sim_cults`; then `cargo fmt --all` and `target/edits/reflow.py` on the files touched by M19-Gm and you (`crates/sim/tests/combat_range.rs`, `demolisher.rs`, `reach_inset/attack_behind_friends/no_room.rs`, `reach_inset/attack_move_reach.rs`).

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
At most 12 lines: the table test (its air target, each row green or not); the Demolisher's test, green or its finding with the measured gaps; any fault found; what is left, as a map for the next agent; the checks run.
