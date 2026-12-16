# Round infantry: the test-side list

Tests that fail because their layout or a number is the old square's. Each is fixed in the test, to the design's sizes (`systems/units.md > Infantry by faction`: LightInfantry 27 su across, radius 13.5; HeavyInfantry 41 su, radius 20.5), its doc giving the reason and citing the design. Nothing here is a code change.

## Across programs
- **Refused spawns**: the 30 layouts in `target/spawn_by_prog.txt` (`sim.rs` 143, "its box overlaps another unit's"), and every other refused spawn below. Respace them: a column of 41 su units at least 48 su apart, of 27 su units at least 32; an entry or exit offset of a round unit at its radius (20.5 or 13.5), not the old half widths (18 or 12).
- **Ids that shift** after a refused spawn: `movement_yield` (5, "there is no object ##", `testing.rs` 253).
- **Geometry pins**: `shape::tests` (6: the Peacekeeper's old half of 12, now its radius 13.5); `collide::turn::tests::in_a_game_a_long_unit_passes_a_48_su_gap_pointed_through_it_and_cant_turn_across_it` (`turn/tests.rs` 355: the Guards' circles leave a 43 su gap, so the first tick turns the full 15°).
- **The tests' own `corners()` on a round target** (`shape.rs` 576, "a circle has no corners"): `tests/vehicle_assembly/mortar.rs` about 282, `tests/air/strafing.rs` about 25. Measure through `Shape`.
- **`combat::phases::tests::damage_by_distance`** (3): its `scene` (about 60) spawns at the old half widths (12 and 18; `TOUCHING` = 18), so the two overlap. Use the radii.

## The sim lib (`-p sc_sim --lib`)
- `blight` (3, `blight/tests.rs` 47 to 90): a 27 su circle covers 8 to 12 cells of the 8 su grid by where it stands (12 at `AT`, 9 at a cell centre; 8.95 on average, its area): `a_pickup…` is 12 × 128; `two_pickups_add_up` 12 × 192 + 10 × 160 = 3904.
- **Area shares** written `24.0 * 24.0` become the circle's, `PI * 13.5 * 13.5`: `multi_hit.rs` 212, `tail_disjointed.rs` 181 and 189, `projectiles/tests.rs` 99.
- `projectiles::tests::a_grenade_at_its_own_feet` (about 247): measures the Guard as a 36 × 36 box: its circle, radius 20.5. `a_grenade_into_its_own_melee` (about 200): its own Peacekeeper at the enemy + (26, 0) is refused (26 < 27) and the ids shift: put it at + (28, 0).
- `targeting` (3, `targeting.rs` 313 to 372): the target centres at d + 18 and d + 12 become d + 20.5 and d + 13.5. `target_lock` (`target_lock/tests.rs` 155): `distance` subtracts 12: 13.5 (the lock breaks as it should).
- The Hornet's and the Rocketman's bursts (`hornet.rs` 161, `rocketman.rs` 168) take the 27 × 27 box: the circle's shares are 8.01 and 7.12.
- `orders::destinations` (4, `destinations.rs` 200 to 282): the box and the clamps use 12 and 18: 13.5 and 20.5.
- `cast_on` (`cast_on/tests.rs` 290): the Legionnaire's edge is at 91.5, not 94. `tether` (2, `tether/tests.rs` 22): `112 + d` becomes `113.5 + d`.
- `holding::carriers` (`carriers/tests.rs` 55 to 75): the rings are spaced by the Guard's radius 20.5, not a box's half-diagonal 25.46: two come out on the centreline, at x 349.5 and 304.5 (checked), two stay aboard.
- `orders::turret` (`orders/turret/tests.rs` 430 to 480): the round Guard sidesteps north of the oncoming Drone A from tick 14 (26 su off its line), so B at (590, 400) is 197.7 su off at tick 22's end, beyond the gun's 192, and nothing is locked when A drops in tick 23: move B nearer.
- `combat::projectiles::golden`: a golden (the goldens' phase).

## Holding (`sim_air`)
- `garrison::entering::recruits_militants_gunners_and_disciples_go_in…side_b` (`entering.rs` 39): `HALF` (`garrison/main.rs` 45) is the old square's 12: the radius 13.5, and the door check measured on the circle (a round unit is in by its circle, `EntryPath::reached_by_circle`).
- `holding::entering::a_recruit_goes_in_only_by_the_doorway…` (`entering.rs` about 260): at d 27 the spawns are refused (the walker 1.5 su into the Mountain at y 640, row[0] 0.5 su into side B at x 960, the row 24 su apart). Its check `pos.y + HALF.y <= 666` (about 276) is the square's: check the circle (clear of each row circle, north of the row's centres at y 678).
- `holding::entering::ten_recruits_file_in_one_after_another` ("9 are in at tick 130"): at 27 su the file runs at 6.75 ticks a Recruit; the test assumes 24 su and 6. With a round unit in by its circle (`EntryPath::reached_by_circle`), all 10 are in by tick 123, gaps [15, 8, 8, 4, 8, 6, 18, 1, 7], 75 ticks over the 9 (its bound 72): derive the bounds from the 27 su walk and the circle's reach, not from the gaps seen.
- `garrison::eject` (2) and `garrison::fire` (1): `HALF` (`garrison/main.rs` 45) the radius 13.5, and `any_overlap` (`eject.rs` 15) measured by the circles' distance (below 27 less a rounding). All three pass so.

## Syndicate (`sim_syndicate`)
- `sonic_grenade`: refused spawns of units 40 su apart: `main.rs` 158 to 159 (±20), 196 to 197 (±40), 217; `refusals.rs` 22; `spared.rs` 19 (the stasis case: the Grenadier at AT + (0, 40) is refused, so the stasis lands on the Vault); `vault.rs` 21 (`ENTRY` at 18, so 20.5) and 44 (a column 40 su apart, so 48). Respaced so, all 13 pass.
- `tunnel_network::enter` (`enter.rs` 35): `reached_entry(last, Vec2::splat(18.0))` checks the old square's half: check the Guard's circle.
- `tunnel_network::eject` (4): `eject.rs` `guards_inside` spaces its column 40 su (48 works: all 10 in by tick 95); `main.rs` `ENTRY` and `EXIT` (`640 - 18`), the orientation test's `128 + 18 + 1/64` and `exit_stand(Vec2::splat(18.0))` become 20.5; the exit-spot test's parked Agent at y 621 overlaps the Tunnel (619 works).
  - Then `ten_guards_stream_out_of_the_exit_path` is **slower, not stuck**: all 10 come out, gaps [9, 12, 22, 21, 22, 23, 26, 79, 13]. Its `gaps[0] == 6` is the old 36 su walk: 9 for 41 su. The 79-tick hold is the crowd of 41 su Guards round the one point they all head for, 1 GU out (no rally point): the 8th circles the crowd, settles idle on the point and sidesteps when pressed. The Director's call: assert that the stream completes, the first gap 9 and each later one within 80 ticks, the doc giving this reason.

## Economy (`sim_economy`)
- `recruit_gathering::rules::gathering_recruits_keep_their_collision`: measure `.length()` against 27 − 0.5, not `max_element()` against 24 (the two Recruits were 31.9 su apart; 23.4 was the square distance).
- `agent_gathering::line::an_agent_blocked_from_the_hatch_presses_on_and_never_gives_up`: the Guards' spawns are refused.
- `agent_gathering::trips::one_agent_trips_follow_the_table_at_every_distance`: at 0 GU a 41 su circle in the corner between the Tunnel's wall and the patch is 8.49 su from the hatch, over its 8 su reach, so it never delivers. The design's table runs from 3 GU outward, and closer patches may need the player's help (`factions/syndicate/units/agent.md > Space Crystals`, Targets; Close patches and traffic). Pin the rows from 3 GU, re-measured with the circle.
- `agent_supplies::station::a_crowd_from_one_side_spreads_round_the_station`: six Agents from the south peak at 3 picking up at once, not 4 (two stop behind the first two and walk round at the next recheck, picking up at ticks 86, 100 and 117). Check that all six deliver; the test's 4 is its own figure: move it to 3 with the reason.
- `agent_gathering::jam::the_income_never_stops_and_no_agent_goes_a_minute_without_delivering`, its north-west layout at 1 GU: the income goes on (5 Agents 3.06 a second, 6 Agents 1.85) but one Agent goes 2168 ticks without delivering. At 0 to 2 GU the design has Agents get in each other's way and income drop (Close patches and traffic): at 1 GU assert that the income never stops, and the per-Agent minute from 3 GU.

## Construction (`sim_construction`)
- `cults_construction::flow::five_recruits_from_one_side…` (`flow.rs` 81): wants the square's spots (x 1264, 32 su apart); the circle's are x 1262.5 and 36 su apart (a room of 35 su and the hug step).
- `cults_construction::footprint::a_hall_shift_placed_over_a_builders_spot_waits_for_it_to_step_off` (`footprint.rs` 207): spawn #3 at x 1293.5 (1280 plus the radius 13.5, not the square's half 12: at 1292 its circle is 1.5 su over the Hall's edge); the site then starts in tick 225 by #3, not #2 (#2's last stride clears the footprint 0.19 su short of its spot at 1297.5): `by == id(2)` and the doc's stride figures (a 24 su box, 1284.9 to 1291.3 to 1296, 28 ticks) are the square's. With both, it passes.
- `production::half_out` (3): `HALF_OUT` (960, 480) is the old 36 su stop; the 41 su Sabre Legionnaire stops at 957.5. In the two attack tests, once Drone 6 dies the circle slides on to 961.38, touching Drone 7's corner 12 su off its line, still in its doorway: `still_half_out` after a kill (or the Drone column) changes.

## GDO and Colonists (`sim_gdo_colonists`)
- `conversion::mid_attack::ten_sabres_fighting_all_convert…` (`mid_attack.rs` 183): slower, not stuck. Sabre 11, crowded out of the south side of DC 2, walks round to its north middle (a path to an object ends at the standable point nearest its centre: the four sides tie and north wins), where Sabres 9 and 10 stand 1.2 su apart; it goes round 9 on the side it is on, as the design's Which side has it, its walk ending at tick 184, the order planning again at 217; it first strikes at 236 (the rest by 101). The mid-swing loop's bound (190) is below the strike loop's (240): count it from when all have struck.

## Cults (`sim_cults`) and production (`sim_construction`) (found in M18-R2b25; check each first)
- `recruitment/exits.rs`: `without_a_rally_point_a_recruit_leaves_by_side_b`'s `in_doorway` (about 38) allows a depth of `0..=12.5` (the square's half), and `the_hall_pauses_while_its_doorway_is_occupied` (about 87) expects 12.0: a round Recruit stands its radius, 13.5, deep (the second at 13.5156: say where the 0.0156 comes from before allowing it). With both moved, all 5 exits tests passed.
- `production/stalls.rs`: expects x 692 (about 24 and 99), where a round unit stands at 690.5 (704 less the radius 13.5). Two of its tests' Peacekeeper spawns are refused (`a_wall_of_units…`, `a_save_in_the_middle…`): traced in M18-R2b27, the square's layout: at about 119 and 163 to 164 the Peacekeepers stand at x 716 (side B's 704 plus the old half, 12), so a circle of 13.5 is 1.5 su over the Barracks: 717.5; and its column is 24 su apart, at least 27 for circles (the list's rule: 32).
- `production/doors.rs` `step_checked` (about 78): `door.holds(o.pos, half)` checks the unit's box against the door; a round unit is checked by its circle (Peacekeeper #47 in tick 872 at (504.18, 563.23) is 1.47 su clear of the corner (512, 576) by its circle, its box over it by 0.73).

## Found in the full run of M18-R2b28 (check each first)
- `sim_air` `holding/eject.rs` `a_recruit_that_goes_in_during_the_stream_stays` (about 119): the late Recruit comes out in tick 279, not 277: the 10th out is still in the doorway at the second Eject All (it walks 27 su out of the doorway, the square's 24, about 17 ticks, and waits about 4 behind the 9th at the doorway's mouth). Its `run_for(16)` before the second Eject All is the square's: wait till `in_doorway(&t, A1)` is empty instead.
- `sim_syndicate` `popup/blocking.rs` `a_pushed_unit_passes_the_request_on…` (about 286): it pins the order before the free step: the Drone takes its free step west to (−50, 0) by tick 12 and never asks its neighbour on. To keep testing the chain, hold the free step: an idle Drone at CENTRE − (50, 0).
- `sim_movement` `movement_yield/yielding.rs` (`a_unit_walks_through_its_own_idle_group`, `a_save_in_the_middle_of_a_sidestep…`): the block's 28 su spacing is the square's (1 su between circles, not 4): 32 su (the list's rule). The rest of their slowness is the code's (M18-R2b29).

## Found in M18-R2b32's checks (check each first)
- `sim_movement` `group_destinations.rs` (about 140) `a_click_inside…` (elsewhere): #12 arrives by the occupied-target rule in tick 82, 99.85 su from the click, within the design's 3 grid units, against the bound of 96: the square's (16 boxes of 24 su in a square of 96 su). Circles of 27 su need a square of 108 su, so the farthest is at least 76 su out: the bound derived again for circles. (The contact step takes #12 27 su back twice on its way, as its rule has it: its near side shut by #15.)
- `sim_movement` `passing.rs` (about 92): the Guard steps 34 su straight aside (13.5 + 20.5: out of the mover's lane, the free step's rule); the test pins the old diagonal step and the square's 36 su.

