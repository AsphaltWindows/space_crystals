//! The Pilgrim's Drop (`systems/mechanics/carrying.md > Paradrop (an addition to an aircraft carrier)`,
//! `factions/cults/units/pilgrim.md > Carrying`): at its point it lets one passenger out every 2 frames as it flies
//! on; each falls for 48 frames as an air target, its orders held, and lands below its jump point or, over ground it
//! can't stand on, at the nearest spot it can; with no one aboard the Drop just flies there; a Drop given docked takes
//! it off along the runway first; and after it the Pilgrim circles where it is
//! (`factions/cults/units/pilgrim.md > On the runway`).

use sc_sim::defs::Domain;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, Faction, Object, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject, SimEvent,
    SpawnAt, Target, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's Airstrip, at tiles (12, 10) to (15, 11), its take-off run westward along y 704.
const A1: ObjectId = ObjectId(1);
const PILGRIM: ObjectId = ObjectId(3);

/// Player 1 (the Cults) has the Airstrip (1), a Storage (2) and a Pilgrim (3) in the air, then `count` Recruits (4
/// on) north-east of the Airstrip, on `map`; player 2 plays the Syndicate. Auto-targeting off, tick 1 run.
fn game(map: &str, count: u32) -> TestSim {
    game_of(map, &vec![ObjectKind::Recruit; count as usize])
}

/// [`game`], with units of `kinds` (4 on) in the Recruits' place.
fn game_of(map: &str, kinds: &[ObjectKind]) -> TestSim {
    let mut scenario = ScenarioBuilder::new(map)
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Syndicate)
        .spawn(
            ObjectKind::Airstrip,
            Some(P1),
            SpawnAt::Tile(sc_sim::TilePos::new(12, 10)),
        )
        .spawn(ObjectKind::Storage, Some(P1), SpawnAt::Tile(sc_sim::TilePos::new(2, 2)))
        .spawn(ObjectKind::Pilgrim, Some(P1), SpawnAt::Point(Vec2::new(1400.0, 300.0)));
    for (i, &kind) in kinds.iter().enumerate() {
        let at = Vec2::new(1100.0 + 40.0 * (i % 6) as f32, 420.0 + 40.0 * (i / 6) as f32);
        scenario = scenario.spawn(kind, Some(P1), SpawnAt::Point(at));
    }
    let mut t = scenario.start();
    t.without_auto_targeting();
    t.run_until(1);
    t
}

/// A flat map 30 wide, 30 tall, with `blocked` rows (`y0..y1`) blocked over columns 2 to 9, west of the runway.
fn map(blocked: Option<(usize, usize)>) -> String {
    let row = |y: usize| match blocked {
        Some((y0, y1)) if (y0..y1).contains(&y) => format!("..{}{}", "M".repeat(8), ".".repeat(20)),
        _ => ".".repeat(30),
    };
    (0..30).map(row).collect::<Vec<_>>().join("\n")
}

/// [`game`], with the Pilgrim docked on the Airstrip and the `count` Recruits aboard.
fn loaded(map: &str, count: u32) -> TestSim {
    loaded_of(map, &vec![ObjectKind::Recruit; count as usize])
}

/// [`loaded`], with units of `kinds` aboard.
fn loaded_of(map: &str, kinds: &[ObjectKind]) -> TestSim {
    let mut t = game_of(map, kinds);
    let count = kinds.len() as u32;
    command(&mut t, order(&[PILGRIM], OrderKind::Land(A1)));
    step_until(&mut t, 3000, "it docks", |t| {
        let o = object(t, PILGRIM);
        sc_sim::landing::down(o) && sc_sim::landing::at(o) == Some(A1)
    });
    let recruits: Vec<ObjectId> = (4..4 + count).map(ObjectId).collect();
    if count > 0 {
        command(&mut t, order(&recruits, OrderKind::Enter(PILGRIM)));
        step_until(&mut t, 900, "they board", |t| aboard(t) == count as usize);
    }
    t
}

fn order(units: &[ObjectId], kind: OrderKind) -> Command {
    Command::Order {
        units: units.to_vec(),
        kind,
        queue: false,
    }
}

fn queued(units: &[ObjectId], kind: OrderKind) -> Command {
    Command::Order {
        units: units.to_vec(),
        kind,
        queue: true,
    }
}

/// Player 1's `command`, in the next tick, run.
fn command(t: &mut TestSim, command: Command) {
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, command);
    t.run_until(tick);
}

fn object(t: &TestSim, id: ObjectId) -> &Object {
    t.sim().object(id).unwrap_or_else(|| panic!("{id:?} is on the map"))
}

fn aboard(t: &TestSim) -> usize {
    t.sim().passengers(PILGRIM).len()
}

fn idle(t: &TestSim, id: ObjectId) -> bool {
    object(t, id).orders.as_ref().is_some_and(|orders| orders.is_idle())
}

fn step_until(t: &mut TestSim, ticks: u32, what: &str, done: impl Fn(&TestSim) -> bool) {
    let end = t.sim().tick() + ticks;
    while !done(t) {
        assert!(t.sim().tick() < end, "{what}: not by tick {end}\n{}", t.ascii(None));
        t.step();
    }
}

/// A jump: the tick, the unit, the Pilgrim's position then and the unit's.
type Jump = (u32, ObjectId, Vec2, Vec2);

/// The jumps of this tick (`SimEvent::Unloaded` out of the Pilgrim).
fn jumps(t: &TestSim) -> Vec<Jump> {
    let from = object(t, PILGRIM).pos;
    (t.sim().events().iter())
        .filter_map(|e| match *e {
            SimEvent::Unloaded { unit, carrier } if carrier == PILGRIM => Some(unit),
            _ => None,
        })
        .map(|unit| (t.sim().tick(), unit, from, object(t, unit).pos))
        .collect()
}

/// Steps until `count` jumps have been made, at most `ticks` ticks, and returns them.
fn drop_all(t: &mut TestSim, count: usize, ticks: u32) -> Vec<Jump> {
    let mut all = Vec::new();
    let end = t.sim().tick() + ticks;
    while all.len() < count {
        assert!(t.sim().tick() < end, "{} jumps of {count} by tick {end}", all.len());
        t.step();
        all.extend(jumps(t));
    }
    all
}

/// The Pilgrim stays within two idle circles (2 grid units) of `at` for 200 ticks, idle.
fn circles_at(t: &mut TestSim, at: Vec2) {
    for _ in 0..200 {
        t.step();
        assert!(idle(t, PILGRIM), "idle after the drop");
        let d = object(t, PILGRIM).pos.distance(at);
        assert!(d < 4.0 * 64.0 + 32.0, "circles where it is: {d} su from {at}");
    }
}

const SOUTH: Vec2 = Vec2::new(900.0, 1500.0);

/// "one passenger every **2 frames**"; "each falls for **3 s** (48 frames, placeholder) as an **air target**";
/// "**Landing spot**: below where it jumped"; "After a drop it doesn't come back by itself": it circles where it is.
#[test]
fn sixteen_jump_one_per_two_frames_fall_48_frames_as_air_targets_and_land_below() {
    let mut t = loaded(&map(None), 16);
    command(&mut t, order(&[PILGRIM], OrderKind::Drop(SOUTH)));
    let all = drop_all(&mut t, 16, 1500);
    for pair in all.windows(2) {
        assert_eq!(pair[1].0, pair[0].0 + 2, "one per 2 frames");
    }
    assert_eq!(all[0].3, all[0].2, "the first lands right below its jump point");
    for &(_, _, from, at) in &all {
        assert!(at.distance(from) < 64.0, "below its jump point: {at} from {from}");
    }
    assert!(idle(&t, PILGRIM), "the order ends after the last");
    assert_eq!(aboard(&t), 0);
    let first = all[0].0;
    while t.sim().tick() < first + 47 {
        t.step();
        for &(jumped, unit, _, at) in &all {
            let o = object(&t, unit);
            if jumped + 48 > t.sim().tick() {
                assert!(sc_sim::paradrop::falling(o), "falls for 48 frames");
                assert_eq!(sc_sim::combat::object_domain(o), Domain::Air, "an air target");
                assert_eq!(o.pos, at, "held still while it falls");
            }
        }
    }
    t.step();
    let o = object(&t, all[0].1);
    assert!(
        !sc_sim::paradrop::falling(o) && sc_sim::combat::object_domain(o) == Domain::Ground,
        "landed"
    );
    circles_at(&mut t, SOUTH);
}

/// "if that ground isn't walkable for it, the nearest walkable spot": a jump over the blocked rows 10 to 12 (y 640 to
/// 832) lands off them.
#[test]
fn a_jump_over_unwalkable_ground_lands_at_the_nearest_walkable_spot() {
    let mut t = loaded(&map(Some((10, 13))), 1);
    command(&mut t, order(&[PILGRIM], OrderKind::Drop(Vec2::new(300.0, 720.0))));
    let all = drop_all(&mut t, 1, 1500);
    let (_, _, from, at) = all[0];
    assert!(
        (128.0..640.0).contains(&from.x) && (640.0..832.0).contains(&from.y),
        "it jumped over them: {from}"
    );
    assert!(!(640.0..832.0).contains(&at.y), "off them: {at}");
    assert!(at.distance(from) <= 128.0 + 1.0, "near: {at} from {from}");
}

/// "A Drop with no passengers just flies to the spot"; a Recruit has no Drop.
#[test]
fn a_drop_with_no_one_aboard_flies_to_the_spot_and_circles_there() {
    let mut t = game(&map(None), 1);
    let refused = t.sim().validate(&PlayerCommand {
        player: P1,
        command: order(&[ObjectId(4)], OrderKind::Drop(SOUTH)),
    });
    assert_eq!(refused, Err(Reject::LacksAbility));
    command(&mut t, order(&[PILGRIM], OrderKind::Drop(SOUTH)));
    step_until(&mut t, 1500, "it gets there", |t| idle(t, PILGRIM));
    assert!(object(&t, PILGRIM).pos.distance(SOUTH) < 3.0 * 64.0);
    circles_at(&mut t, SOUTH);
}

/// "the nearest walkable spot", wherever it is: over the middle of the blocked rows 8 to 14 and columns 2 to 9 (x 128
/// to 640, y 512 to 960), more than 2 grid units from walkable ground, each of the 4 still lands off them, near.
/// "Drop Shift-queues like any command": the queued second, with no one left, just flies.
#[test]
fn over_wide_unwalkable_ground_all_land_off_it_and_a_queued_drop_with_none_left_just_flies() {
    let mut t = loaded(&map(Some((8, 15))), 4);
    let (middle, east) = (Vec2::new(384.0, 736.0), Vec2::new(1600.0, 1600.0));
    command(&mut t, order(&[PILGRIM], OrderKind::Drop(middle)));
    t.at(t.sim().tick() + 1, P1, queued(&[PILGRIM], OrderKind::Drop(east)));
    let all = drop_all(&mut t, 4, 3000);
    let blocked = |p: Vec2| (128.0..640.0).contains(&p.x) && (512.0..960.0).contains(&p.y);
    for &(_, unit, from, at) in &all {
        assert!(blocked(from), "{unit:?} jumped over them: {from}");
        assert!(!blocked(at), "{unit:?} lands off them: {at}");
        assert!(
            at.distance(from) <= 5.0 * 64.0,
            "{unit:?} lands near: {at}, from {from}"
        );
    }
    step_until(&mut t, 1500, "it flies to the second", |t| idle(t, PILGRIM));
    assert_eq!(aboard(&t), 0, "none left");
    assert!(object(&t, PILGRIM).pos.distance(east) < 3.0 * 64.0);
}

/// "While falling it ... **can't act**": a falling Disciple's Mirage, an instant spell and not an order, is refused;
/// once it lands it casts.
#[test]
fn a_falling_disciple_casts_no_mirage_until_it_lands() {
    let mut t = loaded_of(&map(None), &[ObjectKind::Disciple]);
    command(&mut t, order(&[PILGRIM], OrderKind::Drop(SOUTH)));
    let (_, unit, _, _) = drop_all(&mut t, 1, 1500)[0];
    let mirage = |t: &TestSim| {
        let units = vec![unit];
        let command = Command::Ability {
            units,
            ability: Ability::Mirage,
        };
        t.sim().validate(&PlayerCommand { player: P1, command })
    };
    assert!(sc_sim::paradrop::falling(object(&t, unit)), "it falls");
    assert_eq!(mirage(&t).err(), Some(Reject::LacksAbility), "refused while it falls");
    step_until(&mut t, 100, "it lands", |t| !sc_sim::paradrop::falling(object(t, unit)));
    assert!(mirage(&t).is_ok(), "landed, it casts: {:?}", mirage(&t).err());
}

/// "**any order** (a Move, a Drop, etc.) makes it **take off along the runway**": no one jumps during the run.
#[test]
fn a_drop_given_docked_takes_off_along_the_runway_and_drops_after_the_run() {
    let mut t = loaded(&map(None), 2);
    command(&mut t, order(&[PILGRIM], OrderKind::Drop(Vec2::new(700.0, 704.0))));
    assert!(object(&t, PILGRIM).holds_orders(), "on its take-off run");
    while object(&t, PILGRIM).holds_orders() {
        t.step();
        assert!(jumps(&t).is_empty() && aboard(&t) == 2, "no one jumps during the run");
    }
    drop_all(&mut t, 2, 1500);
}

/// "**Orders given while it falls are held** [...] and carried out the moment it lands" (design change 0500).
#[test]
fn an_order_given_to_a_falling_passenger_runs_once_it_lands() {
    let mut t = loaded(&map(None), 1);
    command(&mut t, order(&[PILGRIM], OrderKind::Drop(SOUTH)));
    let (_, unit, _, at) = drop_all(&mut t, 1, 1500)[0];
    let to = at + Vec2::new(0.0, 300.0);
    command(&mut t, order(&[unit], OrderKind::Move(Target::Point(to))));
    while sc_sim::paradrop::falling(object(&t, unit)) {
        assert_eq!(object(&t, unit).pos, at, "it doesn't act while it falls");
        assert!(object(&t, unit).holds_orders());
        t.step();
    }
    t.step();
    t.step();
    assert!(
        object(&t, unit).pos.distance(to) < at.distance(to),
        "it walks off once it lands"
    );
}
