//! `attack_move_reach.rs`'s scenes whose units go for a target beyond their Range, on the inset at 0
//! (`reach_inset/main.rs`): a corridor and a ledge. The helpers are `attack_move_reach/scene.rs`, which both programs
//! include.

#[path = "../attack_move_reach/scene.rs"]
#[allow(
    dead_code,
    reason = "the helpers of the other tests of `attack_move_reach.rs`, in the `sim_combat` program"
)]
mod scene;

use super::{ScenarioBuilder, one_at_a_time};
use sc_sim::testing::TestSim;
use sc_sim::{DebugCommand, ObjectKind, OrderKind, SpawnAt, Tech, TilePos};
use scene::*;

/// A corridor one tile wide leads east from player 1's Deployment Center (tiles (0, 1) to (3, 4)): tile row 3, y
/// from 192 to 256, x from 256 on, between water.
const CORRIDOR: &str = "
    ~~~~~~~~~~~~~~~~~~~~~~~~
    ....~~~~~~~~~~~~~~~~~~~~
    ....~~~~~~~~~~~~~~~~~~~~
    ........................
    ....~~~~~~~~~~~~~~~~~~~~
    ~~~~~~~~~~~~~~~~~~~~~~~~
    ........................
    ........................
";

/// Four Guards (Range 4: a Peacekeeper's Range 3 changes where they stop) attack-move through a 1-tile corridor at a
/// building: the rear ones give up once (about 7 s), walk on, and don't turn back while the front one still fires. The
/// first stops in range of the Deployment Center and fires; the three behind can't get past it, and their chases fail
/// by the Failure rule. A chase given up by the Failure rule puts the enemy in the reach rule's rejected set: each of
/// them takes the building once, keeps a rejection of it from then on, and never takes it again while the first stands
/// (a retry every 64 ticks would send each round a lap of 232 ticks for good). Their AttackMoves end. When the first
/// unit leaves, the next one walks up and fires: within weapon range an enemy is always fought.
#[test]
fn in_a_corridor_the_units_behind_give_up_their_chase_once() {
    // On the inset at 0 (`reach_inset/main.rs`): the Failure rule in a corridor does not depend on the reach.
    let _one = one_at_a_time();
    let mut builder = ScenarioBuilder::new(CORRIDOR)
        .spawn(
            ObjectKind::DeploymentCenter,
            Some(P1),
            SpawnAt::Tile(TilePos::new(0, 1)),
        ) // 1
        .spawn(ObjectKind::Generator, Some(P1), SpawnAt::Tile(TilePos::new(20, 6))); // 2
    for i in 0..4 {
        let at = v(536.0 + 46.0 * i as f32, 224.0);
        builder = builder.spawn(ObjectKind::Guard, Some(P2), SpawnAt::Point(at)); // 3 to 6
    }
    let mut t = builder.start();
    let units = [id(3), id(4), id(5), id(6)];
    // Facing west down the corridor: a walker facing away would walk its U-turn as a small loop, off the corridor's
    // middle, and leave room beside the first to pass it (`TestSim::face`).
    for unit in 3..=6 {
        t.face(unit, std::f32::consts::PI);
    }
    t.order_at(2, P2, &units, OrderKind::AttackMove(v(280.0, 224.0)), false)
        .run_until(2);
    let engaged_with = |t: &TestSim, n: u32| leg(t, n).and_then(|leg| leg.engaged).map(|pursuit| pursuit.target);
    let mut taken = [0_u32; 4];
    let mut was = [None; 4];
    let mut gave_up = [None; 4];
    while t.sim().tick() < 900 {
        t.step();
        for (i, unit) in (3..=6).enumerate() {
            let now = engaged_with(&t, unit);
            taken[i] += u32::from(now == Some(id(1)) && was[i] != now);
            if was[i] == Some(id(1)) && now.is_none() && gave_up[i].is_none() {
                gave_up[i] = Some(t.sim().tick());
                assert!(
                    is_idle(&t, unit) || rejection(&t, unit, 1).is_some(),
                    "#{unit} keeps a rejection of the building"
                );
            }
            was[i] = now;
        }
    }
    assert!(attack_ticks(&t, 3).len() > 10, "the first fires all along");
    assert_eq!((taken[0], gave_up[0]), (1, None), "and never lets go");
    for (i, unit) in (4..=6).enumerate() {
        assert!(attack_ticks(&t, unit).is_empty(), "#{unit} can't get into range");
        assert_eq!(taken[i + 1], 1, "#{unit} takes the building once: {gave_up:?}");
        assert!(
            gave_up[i + 1].is_some_and(|tick| tick < 300),
            "#{unit} gives up its chase: {gave_up:?}\n{}",
            t.ascii(None)
        );
        assert!(is_idle(&t, unit), "#{unit}'s AttackMove ends\n{}", t.ascii(None));
    }
    // The first leaves: the next is in range once it has walked up, and fights.
    let gone = t.sim().tick() + 1;
    t.debug_at(gone, DebugCommand::Remove { id: id(3) });
    t.run_until(gone + 100);
    assert!(
        attack_ticks(&t, 4).first().is_some_and(|&tick| tick > gone),
        "the next one walks up and fires"
    );
}

/// 12 × 9 tiles, as `combat_range.rs`'s RAMP: level 0 up to x = 448 su, tile column 7 ramping up to level 1 at
/// exactly x = 512, level 1 east of it.
const LEDGE: &str = "
    ............
    ............
    ............
    ............
    ............
    ............
    ............
    ............
    ............

    0000000011111
    0000000011111
    0000000011111
    0000000011111
    0000000011111
    0000000011111
    0000000011111
    0000000011111
    0000000011111
    0000000011111
";

/// The firing position's keep-in-sight check (`core/vision.md > ElevationModifier`). A Gunner with Long Barrels
/// (SightRange 7, Range 6: `factions/cults/units/gunner.md`, `factions/cults/structures/gunworks.md > Long Barrels`), a
/// unit whose Range plus the 1 of the high ground is its SightRange, which the check needs, on level 1 attack-moves
/// south-west, down off the ledge at x = 512, past an unarmed Drone (a 36 su square turned 45°) on level 0 diagonally
/// ahead: from higher ground the Drone is within its SightRange (8 grid units from its centre) and out of its Range (7
/// from its centre). Its path comes to a firing position 8 su before it steps down to level 0, where the Drone is
/// beyond its SightRange (7). The path keeps the Drone in sight up to the firing position, so the Gunner takes it at
/// once, and fires from level 1. From each of 16 starts a space unit apart along the diagonal, so that the firing
/// position falls anywhere between two of the points a walk in steps of a quarter tile would test.
#[test]
fn a_firing_position_just_before_a_step_down_to_lower_ground_is_found() {
    // On the inset at 0 (`reach_inset/main.rs`): a firing position before a step down does not depend on the reach.
    let _one = one_at_a_time();
    let (sight, range) = (8.0 * 64.0, 7.0 * 64.0); // from level 1 down to level 0
    let mut missed = Vec::new();
    for start in 0..16 {
        let edge = sight - 24.0 + start as f32; // from the Gunner's centre to the Drone's edge
        let to_fire = edge - range; // along the diagonal to the firing position
        let at = v(512.0 + (to_fire + 8.0) / std::f32::consts::SQRT_2, 96.0);
        // The Drone's north-east side faces the Gunner, half its 36 su off its centre.
        let drone = at + v(-1.0, 1.0) * ((edge + 18.0) / std::f32::consts::SQRT_2);
        let mut t = ScenarioBuilder::new(LEDGE)
            .faction(P1, sc_sim::Faction::Cults)
            .spawn(ObjectKind::Gunner, Some(P1), SpawnAt::Point(at)) // 1
            .spawn(DRONE, Some(P2), SpawnAt::Point(drone)) // 2
            .start();
        assert_eq!(t.sim().map().elevation_level(at), 1);
        assert_eq!(t.sim().map().elevation_level(drone), 0);
        let to = at + v(-1.0, 1.0) * (at.x - 96.0); // on along the diagonal, to x = 96
        t.grant_at(1, P1, Tech::LongBarrels)
            .order_at(2, P1, &[id(1)], OrderKind::AttackMove(to), false)
            .run_until(2);
        assert!(range_distance(&t, 1, 2) > range, "start {start}: out of range");
        t.run_until(4);
        if engaged(&t, 1) != Some(id(2)) || rejection(&t, 1, 2).is_some() {
            missed.push(start);
            continue;
        }
        walk(&mut t, 100, |t| !attack_ticks(t, 1).is_empty());
        assert_eq!(
            t.sim().map().elevation_level(pos(&t, 1)),
            1,
            "start {start}: fires from level 1"
        );
    }
    assert_eq!(missed, [] as [u32; 0], "the starts from which it passes the Drone over");
}
