//! The Prospector's deploy into the Outpost at a site, and what the Outpost gives
//! (`factions/gdo/structures/outpost.md`).

use sc_sim::{
    BuildingOrientation, ConstructionCommand, OrderKind, PlacementProblem, Vec2, WholeProblem, vehicle_deploy,
};

use super::*;

const UNIT: ObjectId = ObjectId(3);
/// The Outpost's site: tiles 30 to 32 by 20 to 22, out of the Deployment Center's build area.
const ORIGIN: TilePos = TilePos::new(30, 20);

/// Player 1's Prospector (object 3) 4 tiles west of the site, with the Deployment Center (1) far off and a Peacekeeper; a Generator
/// constructed at tick 2, ready to place in time.
fn site() -> TestSim {
    let at = Vec2::new(26.0 * 64.0 + 32.0, 21.0 * 64.0 + 32.0);
    // A Peacekeeper to see the ground beyond: the gate goes by what the player knows.
    let eyes = base()
        .spawn(ObjectKind::Prospector, Some(P1), SpawnAt::Point(at))
        .spawn(
            ObjectKind::Peacekeeper,
            Some(P1),
            SpawnAt::Point(Vec2::new(39.0 * 64.0 + 32.0, 23.0 * 64.0 + 32.0)),
        );
    let mut t = started(eyes, 0);
    let construct = Command::Construction {
        objects: vec![id(1)],
        command: ConstructionCommand::Construct(ObjectKind::Generator),
    };
    t.at(2, P1, construct);
    t.run_until(2);
    t
}

/// The deploy, ordered in the next tick.
fn deploy(t: &mut TestSim) {
    let order = Command::Order {
        units: vec![UNIT],
        kind: OrderKind::VehicleDeployAt {
            into: ObjectKind::Outpost,
            origin: ORIGIN,
            orientation: Default::default(),
        },
        queue: false,
    };
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, order);
    t.step();
}

fn place(x: i32) -> Command {
    Command::Construction {
        objects: vec![id(1)],
        command: ConstructionCommand::Place {
            origin: TilePos::new(x, 20),
            orientation: BuildingOrientation::default(),
        },
    }
}

fn ready(t: &TestSim) -> bool {
    let constructor = t
        .sim()
        .object(id(1))
        .and_then(|o| o.constructor)
        .expect("a constructor");
    constructor.ready().is_some()
}

fn deploying(t: &TestSim) -> bool {
    vehicle_deploy::is_deploying(t.sim().object(UNIT).expect("the unit"))
}

fn kind(t: &TestSim) -> ObjectKind {
    t.sim().object(UNIT).expect("the unit").kind
}

fn consumed(t: &TestSim) -> u32 {
    t.sim().power(P1).consumed
}

/// Steps while `more`, at most 3000 ticks.
fn step_while(t: &mut TestSim, more: impl Fn(&TestSim) -> bool) {
    for _ in 0..3000 {
        if !more(t) {
            return;
        }
        t.step();
    }
    panic!("never");
}

/// The Outpost's build area: a Generator 6 grid units from its edge is placeable, one 7 is not. Neither is, nor does
/// the Power change, while the Prospector deploys (it is still a Prospector); the Outpost's Power -10 counts from
/// completion.
#[test]
fn the_outpost_adds_its_build_area_and_its_power_once_it_stands() {
    let mut t = site();
    let base_power = consumed(&t);
    step_while(&mut t, |t| !ready(t));
    // The east edge is tile 33; 6 tiles on is 38, 7 is 39.
    let outside = Err(Reject::Unplaceable(PlacementProblem::Whole(
        WholeProblem::OutsideBuildArea,
    )));
    assert_eq!(gate(&t, place(38)), outside, "not before");
    deploy(&mut t);
    step_while(&mut t, |t| !deploying(t));
    assert_eq!(kind(&t), ObjectKind::Prospector, "deploying");
    assert_eq!(gate(&t, place(38)), outside, "not while it deploys");
    assert_eq!(consumed(&t), base_power, "no Power while it deploys");
    step_while(&mut t, |t| kind(t) != ObjectKind::Outpost);
    assert_eq!(consumed(&t), base_power + 10, "-10 from completion");
    assert_eq!(gate(&t, place(38)), Ok(()), "6 grid units out");
    assert_eq!(gate(&t, place(39)), outside, "7 is out");
}
