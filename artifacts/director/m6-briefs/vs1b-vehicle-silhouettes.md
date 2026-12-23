# Task VS1b: the light vehicles' silhouettes, collision by the polygon

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache from another agent's idle worktree (built at master), then run the shape's and the blast's lib tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-af3a3b0c2bc494d2e/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib -- shape combat::area 2>&1 | grep -E '^error|FAILED|test result' | head -20`

## The design (cite locations, never quote)
Three change entries, each short (`artifacts/designer/changes/`): `0861-assault-bike-trapezoid-silhouette.md` (an isosceles trapezoid, the narrow end forward, 24 su wide at the front, 36 at the rear, 72 long; its centre the middle of its 72 × 36 box), `0862-seeker-raptor-silhouettes.md` (rectangles: the Seeker 88 × 60, the Raptor 96 × 52, the longer side the length), `0863-lancer-oval-silhouette.md` (a near-ellipse 84 long, 64 wide, its long axis along its facing). Each says collision, crowding and blast overlap use the Silhouette. Two checks from others: `0890-*.md` (a blast wholly covering a Seeker is reduced by its FullArmor) and `0900-armour-upgrades-pointarmor-only.md` (a Raptor with one level of Vehicle Plating, a blast covering it entirely). The docs: `systems/units.md > Unit > Silhouette`, `systems/units.md` (the FullArmor rule), `systems/combat.md > AoEDamage`.

## The map
- **The polygon form** is built (`crates/sim/src/shape.rs`, `shape/polygon.rs`: `Form::Polygon`, every query exact; `Shape::area`; `Footprint::trapezoid(length, front, rear)`, `Footprint::oval(length, width)`, built at compile time; `ObjectDef::outline`). The blast measures every shape exactly (`combat/area.rs`, `covered`).
- **The defs**: `footprint` in `crates/sim/src/defs/syndicate/units/assault_bike.rs`, `cults/units/seeker.rs`, `gdo/units/raptor.rs`, `colonists/units/lancer.rs` (`Footprint::Silhouette { w, h }`: `w` the length along the facing), each def test.
- **Collision and crowding**: `crates/sim/src/movement/space.rs` and `movement/space/body.rs` (`Body`, `Oriented`: a unit whose Silhouette turns collides as its turned box), `movement/scratch.rs` (where `Oriented` is made), `movement/collide/`.
- **The Shroud's release**: `crates/sim/src/combat/damage.rs`, `release`: it counts the lattice points of the target's bounding box under the cloud, and its armour from the box's area.
- **The debug view**: `crates/game/src/path_overlay.rs`, `draw_paths`: a frame round each unit from its axis-aligned box (`half_extents`).
- **The goldens** are re-recorded by `SC_BLESS=1 cargo test --workspace --test sim_golden golden_<name>`; each has scene checks in its `golden/<faction>.rs` that must still hold (never open a `.json`); the client plays them back (`cargo test --workspace --test game replay::`).

## Decided (technical: the Director's)
1. **Collision and crowding by the Silhouette**: a unit whose Silhouette is a polygon collides, crowds, yields and sweeps as that polygon, turned with its facing, through `Shape`'s queries, not as its turned bounding box. Rectangles and circles collide exactly as they do: bit for bit, so that no test without a polygon unit moves. How `Body` carries the outline (`Oriented` holding the vertices, or a `Shape`) is yours.
2. **Placement keeps the box**: where a unit is put when it is made or unloaded, and the path search's clearance, stay by its box (it contains the polygon: a placement is never worse than now).
3. **The Shroud's release by the shape**: it counts the lattice points under the cloud inside the target's shape (`Shape::covers`), not inside its box, and its armour comes from the shape's area (`Shape::area`) by the fraction under it.
4. **The debug view's frame follows the outline**: the path overlay's frame round each unit is its Silhouette as the sim shapes it (turned with its facing for a unit whose Silhouette turns; a trapezoid, an oval, a circle as they are), a margin out, not its axis-aligned box.
5. **The light infantry area stays the sim's**: the sim's light infantry Silhouette is a 24 su square until round infantry is built, so the FullArmor reference is 576 su² (`LIGHT_INFANTRY_AREA`); the design's figures are against the 27 su circle (about 572.6 su²): expect values from the sim's reference, and say in the comment that the design's about-figure is within 1%.

## Your goals, in this order (one commit of your own, `VS1b: the light vehicles' silhouettes`, amended after each)
1. **The four Silhouettes** in the defs: the Assault Bike `Footprint::trapezoid(72.0, 24.0, 36.0)`, the Seeker 88 × 60, the Raptor 96 × 52, the Lancer `Footprint::oval(84.0, 64.0)`; each def test.
2. **Decisions 1 to 4**, each with lib tests: two Bikes meeting nose to nose touch where their front edges meet, not where their boxes would (and side by side at the rear's width); a Bike and a Lancer at an angle; a polygon unit swept against a rectangle and a circle unit; the Shroud's release on a turned Seeker and on a Bike against its box; the overlay's frame for a Bike (four corners, the narrow end along its facing) and for the Lancer (84 × 64, the long axis along its facing). Each expected value from the geometry, its terms in the comment.
3. **The design's checks as tests**: a Bike drives through a gap 40 su wide between two units on Hold Position (so neither steps aside) without touching either, and can't pass through one 34 su wide without contact; a Raptor is 1.5 grid units long; a blast wholly covering a Seeker is reduced by 5280 ÷ 576 (the design's about 9.22); a Raptor with one level of Vehicle Plating, under a blast covering it entirely, is reduced by 2 × 4992 ÷ 576 (the design's about 17.4); a centred Rocketman missile on a Bike, on a Seeker and on a Raptor deals the share the exact overlap gives (0861's and 0862's designer figures: about 57, 98 and 91 of 100), and a grenade's (about 22, 53 and 49 of 75): within 2% of each figure, or say which is not and why.
4. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: bigger vehicles and exact collision move scenes with these four: re-derive each moved test from the geometry (its terms in the comment); re-record a moved golden, its scene checks holding, or re-derive the one that rested on an old size (say which); any other failure, report it. The light vehicles' numbers rest on the old footprints in places: `crates/sim/tests/light_vehicle_numbers.rs` and the Raptor's def test (its plated FullArmor, 2 × its area ÷ 576) move with the silhouettes, so re-derive them to goal 3's figures.
5. **Docs**: `docs/movement.md` (collision and crowding by the Silhouette, polygons included), the shape module's doc if it says otherwise, `docs/playtest/` lines giving an old size.
6. **The checks**, once each at the end: the workspace green (goal 4's command); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend (no `WIP` if green) and report.

## Running beside you
Other agents work on the walkers' movement and the vehicles' turns (another base), and gates run. Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
If the Director asks you to stop, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.

## Don't
- **Anything beyond the goals**: any other value in the defs, any other unit's Silhouette (the other vehicles are not re-scaled), round infantry, the path searches, the steering, the AI, the design. A golden game only by its re-recording, never its script.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase or task names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 14 lines: the Silhouettes; decisions 1 to 4 (files, functions; how `Body` carries the outline); the lib tests; the design's checks (each figure against the design's, and any off by more than 2%); every test that moved, its cause and what you did; the goldens re-recorded and their scene checks; the docs; the checks; your commit's hash.

## Decided later by message (these stand over anything above)
- **Size class by width**: `ceil(min(w, h) / 64)` (`docs/movement.md > 3`; `systems/units.md > Ground Collision`, Vehicles through one-tile gaps). The Lancer is `Footprint::oval(84.0, 60.0)`, its FullArmor by the code's area rule as it stands (6.794; the reference area is fixed in another task).
- **A start anchor** among the blocks covering the unit's tile, and **an approach goes on to contact**: kept only where still needed.
- **A turn blocked by contact moves the unit out of the contact**, for every oriented shape. A Bike map-edge test, and the syndicate golden re-recorded with its third Bike firing.
- **After such a back-off the unit makes the rest of its tick's move as usual**, only its blocked part dropped (`systems/units.md > Collision Response (Un-sticking)`). The back-off is the turn's geometric correction, not counted against the move's travel. It applies to contacts with units too.
- **Planning stays by width, with room to turn as a preference**: in the planner, a tile the unit fits by its width but not by its longest side costs more, never closed. Its value is picked so that every gap test still routes through the gap, and stated with its reason in `docs/movement.md`. The oriented soak's Seekers must arrive, not be relaxed.
- **Parking searches without a fixed radius.** The exit bound of 450 and the perf spacing of 100 stand; `vehicles_perf.rs`'s stale doc numbers are fixed.
- **The one-tile gap's checks**: each of the four vehicles through a one-tile gap between two buildings, straight and round a right angle, each reported as clean, scraped (its contact ticks) or stalled. Measured again after the two fixes above, plus the Seeker and the Lancer at 56 su wide (a temporary change, not committed). The Lancer's right-angle stall is a fault unless the geometry rules the turn out.
- **The polygon overlap**: say whether its two orders differed only for shapes that just touch or also for shapes that truly overlap; in the latter case fix the test's axes rather than ordering the call.
- **The Prayer-mobile's** `Placeholder (Q0323)` comment becomes a citation of `factions/cults/units/prayer_mobile.md`, its Placeholder stats.
- Re-derive tests and re-record goldens only once both fixes are in.
- **Accepted**: DragMovement's cut turn backs off like the others; a pressed unit passes a waypoint on its way that its Silhouette covers; I3's allowance of 2 × |turn| × half-diagonal; the cramped cost 5; the overlap asked from the shape with the lesser centre (the orders differ only for shapes that just touch).
- **Stuck while turning**: while a unit's turn is cut by contact, its heading coming round toward its next waypoint counts as getting closer. The stuck clock keeps the best distance to its target and the smallest angle between its heading and that waypoint's bearing, both best-so-far; either improving resets it (`systems/controls/command_behaviors.md > MovingToLocation`, Stuck; `systems/units.md > Collision Response (Un-sticking)`).
- **Parking reachable without a loop**: for a vehicle that can't turn in place, a released vehicle's parking spot lies outside both of its turning circles at its pose once out of the doorway (`core/entities.md > Object Type` 7).
- **The right-angle test** asserts the Bike and the Lancer. The Raptor's and the Seeker's runs are a separate `#[ignore]` test whose reason names the cause: the gap's waypoints inside their turning circles at full speed, with no waypoints through a vehicle's turns (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`). The right-angle bound is back to its value.

## Round 3, decided by message (stands over anything above)
- **The Bike's right-angle bound** comes from its terms: the clean run plus the creep's time for the quarter turn it scrapes, each term in the comment.
- **Stuck while turning, narrowed**: the heading's progress counts only while terrain or a structure cuts the turn. Against units the distance clock alone runs, so a jam of vehicles re-routes and gives up.
- **Your commit goes onto the 32 fps line, not master.** The line is seven commits on master, `80ef6f056..72dccd9a1` (`git log --oneline 80ef6f056..72dccd9a1`; their messages and `docs/movement.md` say what each does): M17-TR3 (the stuck rule's take-over), ST0 (infantry and Drone numbers), ST1 (infantry turn between strides), ST2 (re-planning on deviation), ST3 (the rejoin point), ST4 (waypoints along a wheeled or tracked unit's turns, `movement::turns`), ST5 (arrival before the loop; a braking FixedTurnRadius unit coasts straight; the rejoin's end; hash tags 29 and 30, the next free one 31).
  1. Finish the 56 su runs (their numbers in your report) and your cleanup. No full run on master, no golden re-recorded.
  2. Take your re-recorded goldens out of your commit: each `.json` you changed back to your base's (`git show HEAD~1:<path> > <path>`), then amend, `WIP` dropped from the subject.
  3. `git rebase --onto 72dccd9a1 HEAD~1`. In each conflict keep both rules, the line's and yours; `git add`, `git rebase --continue`. Never `--skip` or `--abort` without telling the Director. A hash tag you added that the line also uses moves to the next free one.
  4. Build, and run the lib and the vehicle programs.
  5. Settle on the combined code, each re-derived from its terms or, if it's a fault, fixed with its test:
     - your own tests;
     - the oriented soak (never re-pinned: a jam left in one-tile passages, where moving units don't yield, is reported with its trace);
     - the factory parking;
     - the Bike's right angle;
     - the Raptor's and Seeker's right-angle test, un-ignored if it passes;
     - the line's vehicle failures: the lib's `movement::drag::tests::the_lancer_tops_out_at_320_su_a_second_forward_and_about_21_sideways`, `movement::follow::tests::a_bike_handed_a_way_that_turns_round_at_its_radius_drives_it_as_planned_and_arrives`, `movement::follow::tests::a_drone_creeping_along_a_wall_makes_progress_and_never_gives_up`, `orders::turret::tests::a_move_s_own_lock_is_dropped_the_tick_the_enemy_is_inside_min_range`, `orders::turret::tests::an_attack_s_lock_is_kept_through_the_back_off_from_its_target_and_another_enemy_in_reach_is_ignored`, `sim::stasis::tests::untouched::a_crusher_driving_into_light_infantry_in_stasis_crushes_nothing`;
     - `sim_combat`'s `approach::a_lancer_with_a_target_ahead_and_aside_out_of_range_drives_straight_at_it_and_fires_facing_it`, `approach::a_hand_of_heaven_ordered_to_attack_the_ground_round_a_building_drives_to_a_firing_position_and_launches` and the ignored `approach.rs` `an_assault_bike_beside_its_target_turns_one_way_only`;
     - `sim_cults`' `bastion::ride::infantry_board_it_while_it_drives`, `hand_of_heaven::hull::its_own_infantryman_in_the_way_of_its_hull_stops_it_then_steps_aside`;
     - `sim_air`'s `transport::boarding::a_guard_walks_after_a_transport_driving_away_and_boards_it_on_its_way`, `transport::surfacing::while_it_surfaces_its_spot_holds_a_guard_back_until_it_is_up`;
     - `sim_gdo_colonists`' `factory::raptor::its_turret_holds_its_target_while_the_hull_drives_and_turns_under_it`, `factory::raptor::it_hits_a_running_peacekeeper_from_range_5_every_1_75_seconds`, `factory::parking::five_raptors_and_five_twisters_park_round_the_default_rally_point`;
     - `sim_movement`'s ignored `oriented/soak.rs` Hands of Heaven test.
  6. The checks: fmt, clippy, comment lines at most 120, and a workspace run whose failures outside the vehicles are listed, not touched (other agents settle those on the line). The goldens are recorded once at the end of the line: never re-record one.
- **Report** (at most 15 lines): the 56 su numbers; the rebase's conflicts and how each was kept; each vehicle test settled (re-derived, fixed, un-ignored) or left and why; the soak's trace if it still jams; the checks; your commit's hash.

## Round 4, decided by message (stands over anything above)
On the combined code (your commit rebased onto the line), in this order:
1. Commit the rebased state at once (`WIP VS1b: …` until done), then amend after each step.
2. The Bike's right-angle bound.
3. The two scrape regressions, every angle and the cliff corner. They passed before the rebase, so the combination broke them. Check first the `stuck` last-resort line dropped from `follow.rs` in the rebase, then the line's turn waypoints meeting your back-off.
4. `factory::exit`'s Raptor 4, then `junkyard::parking`'s Seeker 4.
5. The re-derivations (`hand_of_heaven::hull`, the approach tests, `transport::surfacing`), as far as you get.
**Out of your scope**, each traced in your report: the soak's jams, the mixed groups' destinations, the airfield's hover unit, and the infantry's and the Drone's failures. The line's slices and a fix pass take them. If your context runs short, amend what you have and report the rest as a map.
