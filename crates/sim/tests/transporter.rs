//! The Transporter (`factions/colonists/units/transporter.md`): the Robo Portal trains it for 125 Space Crystals over
//! 400 frames once a Relay Array stands; its energy and its Transport, with the real def.

use sc_sim::defs::OnUnitEffect;
use sc_sim::energy;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand, PlayerId, ProductionCommand, Reject,
    SimEvent, SpawnAt, TICKS_PER_SECOND, TilePos, Vec2,
};

use ObjectKind::{Drone, EgressNode, RelayArray, RifleLegionnaire, RoboPortal, Transporter};

const P1: PlayerId = PlayerId(1);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

fn field() -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(40); 30].join("\n")).faction(P1, Faction::Colonists)
}

fn train() -> Command {
    Command::Production {
        objects: vec![id(1)],
        command: ProductionCommand::Train(Transporter),
    }
}

/// Robo Portal 1 and an Egress Node (Beacon Capacity) of player 1, with a Relay Array if `relay`, and 500 Space
/// Crystals.
fn portal(relay: bool) -> TestSim {
    let mut b = field()
        .spawn(RoboPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)));
    if relay {
        b = b.spawn(RelayArray, Some(P1), SpawnAt::Tile(TilePos::new(25, 12)));
    }
    let mut t = b.start();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 500,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t
}

fn transporters(t: &TestSim) -> Vec<ObjectId> {
    t.sim()
        .objects()
        .filter(|o| o.kind == Transporter)
        .map(|o| o.id)
        .collect()
}

/// Its energy, points.
fn energy_of(t: &TestSim, id: ObjectId) -> f32 {
    energy::of(t.sim().object(id).unwrap()).unwrap().0
}

/// Without a Relay Array the Robo Portal refuses the Transporter; with one it trains it for 125 Space Crystals over
/// 400 frames, 2 Beacon Capacity.
#[test]
fn the_robo_portal_trains_a_transporter_only_with_a_relay_array() {
    let mut t = portal(false);
    t.step().step();
    let refused = t.sim().validate(&PlayerCommand {
        player: P1,
        command: train(),
    });
    assert!(refused.is_err(), "no Relay Array");

    let mut t = portal(true);
    t.at(2, P1, train());
    t.step().step().step();
    assert_eq!(t.sim().player(P1).unwrap().crystals, 500 - 125);
    t.run_until(2 + 380);
    assert!(transporters(&t).is_empty(), "not yet");
    t.run_until(2 + 400 + 20);
    let found = transporters(&t);
    assert_eq!(found.len(), 1, "trained");
    let o = t.sim().object(found[0]).unwrap();
    assert_eq!((o.hp, o.owner), (Some(60.0), Some(P1)));
    assert_eq!(o.kind.def().unit.as_ref().unwrap().beacon_capacity_cost, Some(2));
}

/// Two Transporters (ids 1 and 2), a Drone (3) and a Rifle Legionnaire (4) far off.
fn game() -> TestSim {
    field()
        .spawn(Transporter, Some(P1), point(300.0, 700.0))
        .spawn(Transporter, Some(P1), point(1400.0, 400.0))
        .spawn(Drone, Some(P1), point(1400.0, 700.0))
        .spawn(RifleLegionnaire, Some(P1), point(1400.0, 900.0))
        .start()
}

fn transport(caster: u32, target: u32) -> PlayerCommand {
    let ability = Ability::CastOn {
        spell: OnUnitEffect::Transport,
        target: id(target),
    };
    PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![id(caster)],
            ability,
        },
    }
}

fn cast(t: &mut TestSim, tick: u32, caster: u32, target: u32) {
    t.at(tick, P1, transport(caster, target).command);
}

/// The ticks of the Transports' arrivals, with the units that arrived.
fn arrivals(t: &TestSim) -> Vec<(u32, ObjectId)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match e {
            SimEvent::Transported { unit, .. } => Some((*tick, *unit)),
            _ => None,
        })
        .collect()
}

/// It has 200 at most, starts with 50 and gains 0.75 a second.
#[test]
fn a_transporter_has_200_energy_starting_at_50_and_gaining_three_quarters_a_second() {
    let mut t = game();
    assert_eq!(energy::of(t.sim().object(id(1)).unwrap()), Some((50.0, 200.0)));
    t.run(TICKS_PER_SECOND * 20);
    let gained = energy_of(&t, id(1)) - 50.0;
    assert!((gained - 15.0).abs() < 0.5, "{gained}");
}

/// A Drone costs 25 and is frozen 16 ticks, then arrives beside the Transporter.
#[test]
fn a_transport_of_a_drone_costs_25_and_brings_it_after_16_ticks() {
    let mut t = game();
    cast(&mut t, 3, 1, 3);
    t.run_until(2);
    let before = energy_of(&t, id(1));
    let at = t.sim().object(id(3)).unwrap().pos;
    t.run_until(4);
    let paid = before - energy_of(&t, id(1));
    assert!((paid - 25.0).abs() < 0.5, "{paid}");
    t.run_until(3 + 14);
    assert_eq!(t.sim().object(id(3)).unwrap().pos, at, "frozen");
    assert!(arrivals(&t).is_empty());
    t.run_until(3 + 20);
    let arrived = arrivals(&t);
    assert_eq!(arrived.len(), 1);
    assert_eq!(arrived[0].1, id(3));
    assert!(
        (3 + 16..=3 + 18).contains(&arrived[0].0),
        "16 ticks after the cast: {}",
        arrived[0].0
    );
    let (drone, caster) = (t.sim().object(id(3)).unwrap().pos, t.sim().object(id(1)).unwrap().pos);
    assert!(drone.distance(caster) < 120.0, "beside it: {}", drone.distance(caster));
}

/// A target costing 50 (the Rifle Legionnaire, 2 Beacon Capacity) is refused at 40 energy, and accepted at 50.
#[test]
fn a_target_costing_50_is_refused_at_40_energy() {
    let mut t = game();
    t.step().step();
    assert_eq!(t.sim().validate(&transport(1, 4)), Ok(()), "50 with 50");
    cast(&mut t, 3, 1, 3);
    // 25 left, and 0.75 a second brings it to 40 in 20 seconds.
    t.run_until(3 + TICKS_PER_SECOND * 20);
    let energy = energy_of(&t, id(1));
    assert!((energy - 40.0).abs() < 0.5, "{energy}");
    assert_eq!(t.sim().validate(&transport(1, 4)).err(), Some(Reject::NotEnoughEnergy));
}

/// Two Transporters transport each other, one after the other (a unit in its delay is not a target).
#[test]
fn two_transporters_transport_each_other() {
    let mut t = game();
    cast(&mut t, 3, 1, 2);
    cast(&mut t, 30, 2, 1);
    t.run_until(60);
    let mut moved: Vec<ObjectId> = arrivals(&t).into_iter().map(|(_, unit)| unit).collect();
    moved.sort();
    assert_eq!(moved, [id(1), id(2)]);
}
