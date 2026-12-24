use super::*;
use crate::defs::test_defs::TestDef;
use crate::defs::{ExitRule, ObjectKind, SymmetryType};
use crate::object::Rotation;
use crate::scenario::{BuildingOrientation, SpawnAt};
use crate::sides::SideLetter;
use crate::sim::Sim;
use crate::testing::ScenarioBuilder;

const HALF: Vec2 = Vec2::splat(12.0);

/// A `kind` placed at tile (2, 1) of an empty map, as turned.
pub(super) fn building(kind: ObjectKind, rotation: Rotation, flip_h: bool) -> Object {
    let mut scenario = ScenarioBuilder::new("........\n........\n........\n........\n........\n........").build();
    let mut spawn = crate::scenario::Spawn::new(kind, None, SpawnAt::Tile(TilePos::new(2, 1)));
    spawn.orientation = BuildingOrientation {
        rotation,
        flip_h,
        flip_v: false,
    };
    scenario.map.spawns.push(spawn);
    Sim::new(&scenario).objects().next().unwrap().clone()
}

fn barracks(rotation: Rotation, flip_h: bool) -> Doorway {
    Doorway::of(&building(ObjectKind::Barracks, rotation, flip_h)).unwrap()
}

/// The one door of a Barracks.
fn side_b(rotation: Rotation, flip_h: bool) -> Door {
    let doors: Vec<Door> = barracks(rotation, flip_h).doors().collect();
    assert_eq!(doors.len(), 1, "{rotation:?} {flip_h}");
    doors[0]
}

/// Every orientation: the four rotations, unflipped and flipped.
pub(super) fn orientations() -> impl Iterator<Item = (Rotation, bool)> {
    [false, true]
        .into_iter()
        .flat_map(|flip_h| [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270].map(|r| (r, flip_h)))
}

/// Per `core/entities.md > Exit Doorway`: the doorway is in the middle of side B, wherever that side faces.
#[test]
fn the_doorway_is_the_middle_of_side_b_in_all_eight_orientations() {
    // Unturned: 3 wide and 2 tall at tile (2, 1), so x 128..320 and y 64..192; B faces east.
    let cases = [
        (Rotation::R0, false, Vec2::new(320.0, 128.0), Vec2::X),
        (Rotation::R180, false, Vec2::new(128.0, 128.0), -Vec2::X),
        (Rotation::R0, true, Vec2::new(128.0, 128.0), -Vec2::X),
        (Rotation::R180, true, Vec2::new(320.0, 128.0), Vec2::X),
        // Turned on its side: 2 wide and 3 tall, so x 128..256 and y 64..256.
        (Rotation::R90, false, Vec2::new(192.0, 256.0), Vec2::Y),
        (Rotation::R270, false, Vec2::new(192.0, 64.0), -Vec2::Y),
        (Rotation::R90, true, Vec2::new(192.0, 64.0), -Vec2::Y),
        (Rotation::R270, true, Vec2::new(192.0, 256.0), Vec2::Y),
    ];
    for (rotation, flip_h, middle, outward) in cases {
        let doorway = barracks(rotation, flip_h);
        let door = side_b(rotation, flip_h);
        assert_eq!(
            (door.middle(), door.outward()),
            (middle, outward),
            "{rotation:?} {flip_h}"
        );
        assert_eq!(door.spot(0.0), middle);
        assert!(door.holds(door.spot(0.0), HALF), "half inside");
        assert!(door.holds(door.spot(-12.0), HALF), "fully inside");
        assert!(!door.holds(door.spot(12.0), HALF), "touching it from outside");
        assert_eq!(door.outside(door.spot(-5.0), HALF), door.spot(12.0));
        assert_eq!(doorway.outside(door.spot(-5.0), HALF), door.spot(12.0));
        assert_eq!((door.out_of(door.spot(-5.0)), door.out_of(door.spot(7.0))), (-5.0, 7.0));
        // Wherever a unit is, it is in the one door.
        for pos in [door.spot(0.0), Vec2::new(200.0, 100.0), Vec2::new(-50.0, 900.0)] {
            assert_eq!(doorway.door_at(pos), door);
        }
    }
}

#[test]
fn only_structures_that_produce_have_a_doorway() {
    let sim = ScenarioBuilder::new("....\n....\n....")
        .spawn(ObjectKind::Generator, None, SpawnAt::Tile(TilePos::new(0, 0)))
        .spawn(ObjectKind::Peacekeeper, None, SpawnAt::Point(Vec2::new(200.0, 160.0)))
        .start();
    assert!(sim.sim().objects().all(|o| Doorway::of(o).is_none()));
}

/// The exception's rule: out, never deeper in, and inside only within the exit side's span.
#[test]
fn a_unit_in_the_doorway_may_only_come_out() {
    let (doorway, door) = (barracks(Rotation::R0, false), side_b(Rotation::R0, false));
    let at = door.spot(-4.0);
    // With one door, the doorway's rule is the door's.
    let by_door = |from, to, half| door.allows(from, to, half);
    let by_doorway = |from, to, half| doorway.allows(from, to, half);
    let rules: [&dyn Fn(Vec2, Vec2, Vec2) -> bool; 2] = [&by_door, &by_doorway];
    for allows in rules {
        assert!(allows(at, at + Vec2::new(3.0, 0.0), HALF), "out");
        assert!(allows(at, at + Vec2::new(40.0, 30.0), HALF), "clear of it");
        assert!(!allows(at, at + Vec2::new(-0.5, 0.0), HALF), "deeper in");
        assert!(allows(at, at + Vec2::new(0.0, 5.0), HALF), "along the side, within it");
        assert!(allows(at, at + Vec2::new(2.0, -5.0), HALF));
        // The side spans y 64..192: a box 12 high may not reach past its ends while inside.
        let corner = Vec2::new(at.x, 64.0 + 12.0);
        assert!(
            !allows(corner, corner + Vec2::new(0.0, -1.0), HALF),
            "out through side A"
        );
        assert!(allows(corner, corner + Vec2::new(1.0, 0.0), HALF));
        // A box wider than the side may still go straight out.
        let wide = Vec2::new(12.0, 80.0);
        assert!(allows(at, at + Vec2::new(3.0, 0.0), wide) && !allows(at, at + Vec2::new(3.0, 1.0), wide));
    }
}

/// The span's rule for a box already past an end of the exit side's span, as the bounding box of a Silhouette that
/// turned in the doorway is (here 80 × 60, of no unit in particular): it may go straight out, or out and back towards
/// the span, so a vehicle turned towards its rally point drives out at a slant; never farther past that end, past the
/// other end, or deeper in. In all eight orientations.
#[test]
fn a_box_past_the_span_may_come_out_back_towards_it() {
    let turned = Vec2::new(40.0, 30.0);
    for (rotation, flip_h) in orientations() {
        let door = side_b(rotation, flip_h);
        let across = 1 - door.axis;
        let (out, mut side) = (door.outward(), Vec2::ZERO);
        side[across] = 1.0;
        let (lo, hi, half) = (door.frame.lo[across], door.frame.hi[across], turned[across]);
        // 4 su inside, its box 6 su past the span's high end.
        let mut at = door.spot(-4.0);
        at[across] = hi - half + 6.0;
        let allows = |to: Vec2| door.allows(at, to, turned);
        let case = format!("{rotation:?} {flip_h}");
        assert!(door.holds(at, turned), "{case}");
        assert!(allows(at + out * 3.0), "{case}: straight out");
        assert!(allows(at + out * 3.0 - side), "{case}: out and back towards the span");
        assert!(allows(at + out * 3.0 - side * 6.0), "{case}: out and back within it");
        assert!(!allows(at + out * 3.0 + side * 0.5), "{case}: farther past its end");
        // Back across the span until 6 su past its low end.
        let other_end = hi - lo - 2.0 * half + 12.0;
        assert!(!allows(at + out * 3.0 - side * other_end), "{case}: past its other end");
        assert!(!allows(at - out * 0.5 - side), "{case}: deeper in");
    }
}

/// The exception's tiles (`Frame::blocks`): a released unit's box may overlap its building's tiles, but not
/// ground under them that it can't stand on, and no solid tile outside. A map's object or a debug spawn may stand on
/// any flat ground: here a Barracks over a Cliff, whose doorway then has no spot over it, half inside or fully, while
/// its open tiles stay open to the unit.
#[test]
fn a_released_unit_overlaps_its_building_but_not_ground_under_it_it_cant_stand_on() {
    // The Barracks unturned at tile (2, 1): x 128..320, y 64..192, its door the middle of the east side, (320, 128).
    // A Cliff under it on tile (4, 1), x 256..320 and y 64..128, and one outside on tile (6, 3).
    let t = ScenarioBuilder::new("........\n....c...\n........\n......c.")
        .spawn(ObjectKind::Barracks, None, SpawnAt::Tile(TilePos::new(2, 1)))
        .start();
    let door = ExitDoor::of(t.sim().objects().next().unwrap()).unwrap();
    let side = side_b(Rotation::R0, false);
    let peacekeeper = ObjectKind::Peacekeeper.def().unit.as_ref().unwrap().base_def();
    let size = crate::nav::size_class(HALF * 2.0);
    let grid = t.sim().true_grid(peacekeeper.nav_class().unwrap(), size);
    let grid = &*grid;
    assert!(grid.is_solid(TilePos::new(3, 1)) && !grid.is_terrain_solid(TilePos::new(3, 1)));
    let clear = |p: Vec2| door.box_clear(grid, HALF, p);
    // Half inside on the door's middle the box covers tiles (4, 1) to (5, 2), fully inside (4, 1) and (4, 2).
    assert!(!clear(side.spot(0.0)), "half inside, over the Cliff");
    assert!(!clear(side.spot(-12.0)), "fully inside, over the Cliff");
    // Off the Cliff: on the building's open tiles (4, 2) and (3, 2), and on (5, 2) outside.
    assert!(clear(Vec2::new(308.0, 160.0)) && clear(Vec2::new(256.0, 160.0)) && clear(Vec2::new(332.0, 160.0)));
    // A solid tile outside blocks it as ever: the box at x 372..396, y 180..204 overlaps the Cliff (6, 3).
    assert!(!clear(Vec2::new(384.0, 192.0)));
}

/// The ways out: straight ahead first, then in front of each tile of the exit side.
#[test]
fn the_ways_out_touch_the_exit_side_from_outside() {
    let door = side_b(Rotation::R0, false);
    let ways = door.ways_out(door.spot(-12.0) + Vec2::new(0.0, 7.0), HALF);
    assert_eq!(
        ways,
        [Vec2::new(332.0, 135.0), Vec2::new(332.0, 96.0), Vec2::new(332.0, 160.0)]
    );
    assert_eq!(
        barracks(Rotation::R0, false).ways_out(door.spot(-12.0) + Vec2::new(0.0, 7.0), HALF),
        ways
    );
    assert!(ways.iter().all(|&way| !door.holds(way, HALF)));
    let south = side_b(Rotation::R90, false);
    assert_eq!(
        south.ways_out(south.spot(0.0), HALF),
        [
            Vec2::new(192.0, 268.0),
            Vec2::new(160.0, 268.0),
            Vec2::new(224.0, 268.0)
        ]
    );
}

/// What stands in front of a doorway leaves a unit appearing there less room; what stands behind it, as deep as the
/// unit fully inside or beyond the building's far side, doesn't.
#[test]
fn only_what_stands_in_front_of_a_door_leaves_less_room() {
    // The Barracks unturned: x 128..320, y 64..192, its door the middle of the east side, (320, 128).
    let door = side_b(Rotation::R0, false);
    assert_eq!(
        door.room_before(HALF, Vec2::new(332.0, 128.0), HALF),
        Some(-12.0),
        "touching the side"
    );
    assert_eq!(
        door.room_before(HALF, Vec2::new(345.0, 128.0), HALF),
        None,
        "room to stand half inside"
    );
    assert_eq!(
        door.room_before(HALF, Vec2::new(332.0, 152.0), HALF),
        None,
        "beside the doorway"
    );
    assert_eq!(
        door.room_before(HALF, Vec2::new(100.0, 128.0), HALF),
        None,
        "behind the building"
    );
    assert_eq!(
        door.room_before(HALF, Vec2::new(284.0, 128.0), HALF),
        None,
        "as deep as the unit fully inside"
    );
    assert_eq!(
        door.room_before(HALF, Vec2::new(285.0, 128.0), HALF),
        Some(-59.0),
        "less deep"
    );
}

/// Several exit sides: the Hall given its old four A sides, AAAA. At tile (2, 1) it covers x 128..384 and y 64..320,
/// its centre (256, 192): a door in the middle of each side, tried in order from the side facing the rally point, the
/// bottom one without, then clockwise; of two sides facing a diagonal alike, the clockwise one.
#[test]
fn four_doors_are_tried_from_the_one_facing_the_rally_point() {
    let _four = TestDef::structure(ObjectKind::RecruitmentHall, |structure| {
        structure.symmetry = SymmetryType::AAAA;
        if let Some(production) = &mut structure.production {
            production.exits = ExitRule::Sides(SideLetter::A);
        }
    });
    let doorway = Doorway::of(&building(ObjectKind::RecruitmentHall, Rotation::R0, false)).unwrap();
    let (n, e, s, w) = (-Vec2::Y, Vec2::X, Vec2::Y, -Vec2::X);
    let outward: Vec<Vec2> = doorway.doors().map(|door| door.outward()).collect();
    assert_eq!(outward, [n, e, s, w], "north, east, south, west");
    let order = |toward: Option<Vec2>| doorway.order(toward).map(|door| door.outward()).collect::<Vec<_>>();
    assert_eq!(order(None), [s, w, n, e], "the bottom without a rally point");
    assert_eq!(order(Some(Vec2::ZERO)), [s, w, n, e], "a rally point at the centre");
    assert_eq!(order(Some(Vec2::new(300.0, 20.0))), [e, s, w, n]);
    assert_eq!(order(Some(Vec2::new(-10.0, -300.0))), [n, e, s, w]);
    assert_eq!(order(Some(Vec2::new(-300.0, 299.0))), [w, n, e, s]);
    assert_eq!(
        order(Some(Vec2::new(50.0, -50.0))),
        [e, s, w, n],
        "north-east: east, clockwise of it"
    );
    assert_eq!(order(Some(Vec2::new(-50.0, 50.0))), [w, n, e, s], "south-west: west");
    let middles: Vec<Vec2> = doorway.doors().map(|door| door.middle()).collect();
    let expected = [(256.0, 64.0), (384.0, 192.0), (256.0, 320.0), (128.0, 192.0)].map(Vec2::from);
    assert_eq!(middles, expected);
    // A unit is in the door of the side it is least inside of: half out, fully in against the side, or deeper.
    for (door, middle) in doorway.doors().zip(expected) {
        let inward = (Vec2::new(256.0, 192.0) - middle).normalize();
        for depth in [0.0, 12.0, 40.0] {
            assert_eq!(doorway.door_at(middle + inward * depth), door, "{middle} {depth}");
        }
    }
    // The Barracks' one door, wherever the unit stands, and in every order.
    let barracks = barracks(Rotation::R0, false);
    assert_eq!(barracks.order(Some(-Vec2::X)).count(), 1);
    assert_eq!(barracks.door_at(Vec2::new(130.0, 70.0)), side_b(Rotation::R0, false));
}

/// The Recruitment Hall, AAAB, has one exit side, B, the west side unturned (`crate::sides`: the letters run clockwise
/// from the top), whose door alone takes its Recruits whatever the rally point: at tile (2, 1), the middle of its west
/// side, (128, 192), facing west; turned 90° clockwise, the north side's, (256, 64).
#[test]
fn a_hall_has_one_door_on_side_b() {
    let doorway = Doorway::of(&building(ObjectKind::RecruitmentHall, Rotation::R0, false)).unwrap();
    let doors: Vec<(Vec2, Vec2)> = doorway.doors().map(|door| (door.middle(), door.outward())).collect();
    assert_eq!(doors, [(Vec2::new(128.0, 192.0), -Vec2::X)]);
    for toward in [None, Some(Vec2::X), Some(Vec2::Y), Some(-Vec2::Y)] {
        let order: Vec<Vec2> = doorway.order(toward).map(|door| door.outward()).collect();
        assert_eq!(order, [-Vec2::X], "rally point {toward:?}");
    }
    let turned = Doorway::of(&building(ObjectKind::RecruitmentHall, Rotation::R90, false)).unwrap();
    let doors: Vec<(Vec2, Vec2)> = turned.doors().map(|door| (door.middle(), door.outward())).collect();
    assert_eq!(doors, [(Vec2::new(256.0, 64.0), -Vec2::Y)]);
}
