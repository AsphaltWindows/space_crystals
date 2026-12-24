//! The Pilgrim, a Docked carrier (`systems/mechanics/carrying.md > Docked carrier`, `factions/cults/units/pilgrim.md >
//! Carrying`): docked while it is down on an own Airstrip's runway; Enter boards 16 Cults infantry, a 17th staying out;
//! an Enter onto it in flight is refused (`systems/mechanics/carrying.md > Docked carrier`), and units on their way stop, idle, when it
//! takes off (`systems/mechanics/carrying.md > Docked carrier`); Unload All lets everyone out along the runway's left side, the crowded
//! ones staying aboard; and its passengers die with it when the Airstrip goes.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, Object, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject, SimEvent,
    SpawnAt, Target, Tick, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// Player 1's Airstrip, at tiles (12, 10) to (15, 11): x 768..1024, y 640..768, B facing east and C west, so that
/// the runway's take-off direction is west and its left side is the south one, y = 768.
const A1: ObjectId = ObjectId(1);
const PILGRIM: ObjectId = ObjectId(3);
const RECRUIT: ObjectKind = ObjectKind::Recruit;

fn point(p: Vec2) -> SpawnAt {
    SpawnAt::Point(p)
}

/// Player 1 (the Cults) has the Airstrip (1), a Storage (2) in the north-west corner and a Pilgrim (3) in the air
/// north-east of the Airstrip, then `units` (4 on) on a flat 30-wide map `rows` tall; player 2 plays the Syndicate.
/// Auto-targeting off, tick 1 run.
fn game(rows: usize, units: &[(ObjectKind, PlayerId, Vec2)]) -> TestSim {
    game_on(&vec![".".repeat(30); rows].join("\n"), units)
}

/// [`game`] on `map`.
fn game_on(map: &str, units: &[(ObjectKind, PlayerId, Vec2)]) -> TestSim {
    let mut scenario = ScenarioBuilder::new(map)
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Syndicate)
        .spawn(
            ObjectKind::Airstrip,
            Some(P1),
            SpawnAt::Tile(sc_sim::TilePos::new(12, 10)),
        )
        .spawn(ObjectKind::Storage, Some(P1), SpawnAt::Tile(sc_sim::TilePos::new(2, 2)))
        .spawn(ObjectKind::Pilgrim, Some(P1), point(Vec2::new(1400.0, 300.0)));
    for &(kind, owner, at) in units {
        scenario = scenario.spawn(kind, Some(owner), point(at));
    }
    let mut t = scenario.start();
    t.without_auto_targeting();
    t.run_until(1);
    t
}

/// [`game`], with the Pilgrim landed on the Airstrip's runway and down: docked.
fn docked(rows: usize, units: &[(ObjectKind, PlayerId, Vec2)]) -> TestSim {
    docked_on(&vec![".".repeat(30); rows].join("\n"), units)
}

/// [`docked`] on `map`.
fn docked_on(map: &str, units: &[(ObjectKind, PlayerId, Vec2)]) -> TestSim {
    let mut t = game_on(map, units);
    command(&mut t, P1, order(&[PILGRIM], OrderKind::Land(A1)));
    step_until(&mut t, 3000, "it docks", is_docked);
    t
}

/// `count` of player 1's `kind` units in rows of 6, 40 su apart, north-east of the Airstrip.
fn block(kind: ObjectKind, count: u32) -> Vec<(ObjectKind, PlayerId, Vec2)> {
    (0..count)
        .map(|i| {
            (
                kind,
                P1,
                Vec2::new(1100.0 + 40.0 * (i % 6) as f32, 420.0 + 40.0 * (i / 6) as f32),
            )
        })
        .collect()
}

fn ids(first: u32, count: u32) -> Vec<ObjectId> {
    (first..first + count).map(ObjectId).collect()
}

fn order(units: &[ObjectId], kind: OrderKind) -> Command {
    Command::Order {
        units: units.to_vec(),
        kind,
        queue: false,
    }
}

/// `command` of `player`'s, in the next tick, run.
fn command(t: &mut TestSim, player: PlayerId, command: Command) {
    let tick = t.sim().tick() + 1;
    t.at(tick, player, command);
    t.run_until(tick);
}

fn gate(t: &TestSim, player: PlayerId, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player, command })
}

fn object(t: &TestSim, id: ObjectId) -> &Object {
    t.sim().object(id).unwrap_or_else(|| panic!("{id:?} is on the map"))
}

fn is_docked(t: &TestSim) -> bool {
    let o = object(t, PILGRIM);
    sc_sim::landing::down(o) && sc_sim::landing::at(o) == Some(A1)
}

fn aboard(t: &TestSim) -> Vec<ObjectId> {
    t.sim().passengers(PILGRIM).iter().map(|held| held.object.id).collect()
}

fn is_idle(t: &TestSim, id: ObjectId) -> bool {
    object(t, id).orders.as_ref().is_some_and(|orders| orders.is_idle())
}

fn step_until(t: &mut TestSim, ticks: Tick, what: &str, done: impl Fn(&TestSim) -> bool) {
    let end = t.sim().tick() + ticks;
    while !done(t) {
        assert!(t.sim().tick() < end, "{what}: not by tick {end}\n{}", t.ascii(None));
        t.step();
    }
}

/// `units` sent onto the docked Pilgrim, run until all are aboard.
fn board(t: &mut TestSim, units: &[ObjectId]) {
    command(t, P1, order(units, OrderKind::Enter(PILGRIM)));
    step_until(t, 600, "they board", |t| {
        units.iter().all(|unit| aboard(t).contains(unit))
    });
}

/// Capacity is 16 infantry, and units that don't fit stay outside, idle (`systems/mechanics/carrying.md > Loading`): 17
/// Recruits told to Enter walk to it, 16 board and the 17th stays out, idle; it stays docked.
#[test]
fn sixteen_board_a_docked_pilgrim_and_a_seventeenth_stays_outside_idle() {
    let recruits = ids(4, 17);
    let mut t = docked(22, &block(RECRUIT, 17));
    command(&mut t, P1, order(&recruits, OrderKind::Enter(PILGRIM)));
    step_until(&mut t, 900, "16 board and one is turned away", |t| {
        aboard(t).len() == 16
            && recruits
                .iter()
                .any(|&r| t.sim().object(r).is_some_and(|_| is_idle(t, r)))
    });
    let out: Vec<ObjectId> = recruits.iter().copied().filter(|r| !aboard(&t).contains(r)).collect();
    assert_eq!(out.len(), 1, "one stays out");
    assert!(is_idle(&t, out[0]), "idle");
    t.run_until(t.sim().tick() + 60);
    assert_eq!(aboard(&t).len(), 16);
    assert!(is_docked(&t), "it doesn't take off by itself");
}

/// Who boards: the four Cults infantry types (Recruits, Militants, Gunners, Disciples) and Disciples' illusions (an
/// illusion is an object of a Disciple's kind, `crate::mirage`): each boards; a vehicle (a Seeker) and an infantry unit
/// of another faction's (a Guard, Heavy Infantry) aren't taken, nor is an Enter by another player's Recruit.
#[test]
fn every_cults_infantry_type_boards_and_vehicles_and_other_factions_units_dont() {
    let kinds = [
        ObjectKind::Recruit,
        ObjectKind::Militant,
        ObjectKind::Gunner,
        ObjectKind::Disciple,
    ];
    let mut units: Vec<(ObjectKind, PlayerId, Vec2)> = (kinds.iter().enumerate())
        .map(|(i, &kind)| (kind, P1, Vec2::new(1100.0 + 40.0 * i as f32, 420.0)))
        .collect();
    units.push((ObjectKind::Seeker, P1, Vec2::new(1300.0, 560.0)));
    units.push((ObjectKind::Guard, P1, Vec2::new(1100.0, 560.0)));
    units.push((RECRUIT, P2, Vec2::new(1200.0, 900.0)));
    let mut t = docked(22, &units);
    let (seeker, guard, theirs) = (ObjectId(8), ObjectId(9), ObjectId(10));
    for unit in [seeker, guard] {
        assert_eq!(
            gate(&t, P1, order(&[unit], OrderKind::Enter(PILGRIM))),
            Err(Reject::NotAccepted(PILGRIM)),
            "{:?}",
            object(&t, unit).kind
        );
    }
    assert!(
        gate(&t, P2, order(&[theirs], OrderKind::Enter(PILGRIM))).is_err(),
        "another player's"
    );
    board(&mut t, &ids(4, 4));
}

/// `systems/mechanics/carrying.md > Docked carrier`: an Enter onto a Pilgrim in flight is refused, "Not docked"; so is an Unload All.
#[test]
fn an_enter_or_an_unload_all_on_a_pilgrim_in_flight_is_refused() {
    let t = game(22, &block(RECRUIT, 1));
    let recruit = ObjectId(4);
    assert_eq!(
        gate(&t, P1, order(&[recruit], OrderKind::Enter(PILGRIM))),
        Err(Reject::NotDocked(PILGRIM))
    );
    assert_eq!(
        gate(&t, P1, order(&[PILGRIM], OrderKind::UnloadAll)),
        Err(Reject::NotDocked(PILGRIM))
    );
}

/// `systems/mechanics/carrying.md > Docked carrier`: the Pilgrim takes off (any order, `factions/cults/units/pilgrim.md > On the
/// runway`) while Recruits walk to it: they stop where they are, idle.
#[test]
fn units_on_their_way_stop_idle_when_it_takes_off() {
    let far: Vec<(ObjectKind, PlayerId, Vec2)> = (0..3)
        .map(|i| (RECRUIT, P1, Vec2::new(1800.0, 900.0 + 40.0 * i as f32)))
        .collect();
    let recruits = ids(4, 3);
    let mut t = docked(22, &far);
    command(&mut t, P1, order(&recruits, OrderKind::Enter(PILGRIM)));
    t.run_until(t.sim().tick() + 10);
    command(
        &mut t,
        P1,
        order(&[PILGRIM], OrderKind::Move(Target::Point(Vec2::new(300.0, 300.0)))),
    );
    t.run_until(t.sim().tick() + 3);
    for &recruit in &recruits {
        assert!(is_idle(&t, recruit), "{recruit:?} idle");
        let at = object(&t, recruit).pos;
        t.run_until(t.sim().tick() + 1);
        assert_eq!(object(&t, recruit).pos, at, "{recruit:?} stopped");
        assert!(object(&t, recruit).pos.x > 1600.0, "where it was");
    }
    assert!(aboard(&t).is_empty());
}

/// Unload All (while landed) goes along the side of the runway (placeholder): everyone comes out south of the Airstrip,
/// along its length, and the Pilgrim stays docked.
#[test]
fn an_unload_all_while_docked_lets_everyone_out_along_the_runways_left_side() {
    let recruits = ids(4, 6);
    let mut t = docked(22, &block(RECRUIT, 6));
    board(&mut t, &recruits);
    command(&mut t, P1, order(&[PILGRIM], OrderKind::UnloadAll));
    step_until(&mut t, 60, "they come out", |t| aboard(t).is_empty());
    for &recruit in &recruits {
        let at = object(&t, recruit).pos;
        assert!(at.y > 768.0 && at.y < 900.0, "{recruit:?} south of the runway: {at}");
        assert!((768.0..=1024.0).contains(&at.x), "{recruit:?} along it: {at}");
        assert!(is_idle(&t, recruit));
    }
    assert!(is_docked(&t), "an Unload All doesn't take it off");
}

/// Passengers with no free spot stay aboard (`systems/mechanics/carrying.md > Unloading`): with the map's edge a tile
/// south of the Airstrip and Mountain on the west half of that tile's row (x 768..896), room for two rows of four, the
/// passengers that find a spot come out, the others stay aboard.
#[test]
fn a_crowded_unload_all_leaves_the_rest_aboard() {
    let recruits = ids(4, 16);
    let mut rows = vec![".".repeat(30); 13];
    rows[12].replace_range(12..14, "MM");
    let mut t = docked_on(&rows.join("\n"), &block(RECRUIT, 16));
    board(&mut t, &recruits);
    command(&mut t, P1, order(&[PILGRIM], OrderKind::UnloadAll));
    t.run_until(t.sim().tick() + 30);
    let out: Vec<ObjectId> = recruits
        .iter()
        .copied()
        .filter(|&r| t.sim().object(r).is_some())
        .collect();
    assert!(!out.is_empty(), "some come out");
    assert_eq!(out.len() + aboard(&t).len(), 16, "the others stay aboard");
    assert!(!aboard(&t).is_empty(), "crowded");
    assert!(out.iter().all(|&r| object(&t, r).pos.y > 768.0), "along the side");
}

/// Everyone aboard dies when the Pilgrim is destroyed (`factions/cults/units/pilgrim.md > Carrying`): the Airstrip goes
/// with the Pilgrim docked on it, which goes with it (`Sim::landed_on`), and its passengers with the Pilgrim.
#[test]
fn the_airstrip_destroyed_with_a_loaded_pilgrim_docked_on_it_everyone_aboard_dies() {
    let recruits = ids(4, 3);
    let mut t = docked(22, &block(RECRUIT, 3));
    board(&mut t, &recruits);
    let tick = t.sim().tick() + 1;
    t.debug_at(tick, DebugCommand::Remove { id: A1 });
    t.run_until(tick + 1);
    let died: Vec<ObjectId> = (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Died { id, .. } => Some(id),
            _ => None,
        })
        .collect();
    assert!(t.sim().object(PILGRIM).is_none(), "the Pilgrim goes with it");
    for &unit in &recruits {
        assert!(died.contains(&unit), "{unit:?} died: {died:?}");
        assert!(t.sim().held_unit(unit).is_none(), "none left aboard");
    }
}
