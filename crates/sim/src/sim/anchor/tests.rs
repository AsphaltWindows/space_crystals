//! An anchor whose caster is held off the map, where a test needs the sim's inside (`Sim::take_off_map`): its flight
//! ends at its tick as on the map (`systems/mechanics/anchored_teleport.md > Stage 2: teleport`).

use glam::Vec2;

use crate::command::{Ability, Command, PlayerCommand, TickInputs};
use crate::defs::test_defs::TestDef;
use crate::defs::{AnchorDef, CastCost, ObjectKind, SpellDef};
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::network::Place;
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::sim::Sim;
use crate::testing::ScenarioBuilder;

const P1: PlayerId = PlayerId(1);
/// Player 1's Guard, which a test def gives a free anchor's launch.
const CASTER: ObjectId = ObjectId(1);
/// Player 1's Subterranean Transport.
const CARRIER: ObjectId = ObjectId(2);
const FROM: Vec2 = Vec2::new(300.0, 300.0);

fn step(sim: &mut Sim, commands: Vec<PlayerCommand>) -> Vec<SimEvent> {
    sim.step(&TickInputs { commands });
    sim.events().to_vec()
}

/// Launched toward a point 320 SU off at 16 SU a tick, then taken aboard a carrier, the anchor flies on inside and
/// fizzles in the tick its flight ends, at its end, with its event, as on the map.
#[test]
fn an_anchor_aboard_a_carrier_fizzles_when_its_flight_ends() {
    let mut caster = ObjectKind::Guard.def().clone();
    caster.energy = None;
    caster.unit.as_mut().unwrap().spells = Vec::leak(vec![SpellDef::Anchor(AnchorDef {
        speed: 16.0,
        max_distance: 8.0,
        cost: CastCost::Free,
        cooldown: 240,
    })]);
    let _def = TestDef::set(caster);
    let builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(20)).repeat(12))
        .faction(P1, Faction::Syndicate)
        .spawn(ObjectKind::Guard, Some(P1), SpawnAt::Point(FROM))
        .spawn(
            ObjectKind::SubterraneanTransport,
            Some(P1),
            SpawnAt::Point(Vec2::new(300.0, 500.0)),
        );
    let mut sim = Sim::new(&builder.build());
    step(&mut sim, Vec::new());
    let to = FROM + Vec2::new(320.0, 0.0);
    let press = PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![CASTER],
            ability: Ability::PhaseAnchor { at: to },
        },
    };
    step(&mut sim, vec![press]);
    let (_, anchor) = sim.anchor_of(CASTER).expect("launched");
    assert!(sim.take_off_map(CASTER, Place::Carrier(CARRIER), true), "aboard");
    let fizzled = |events: &[SimEvent]| events.contains(&SimEvent::AnchorFizzled { unit: CASTER, at: to });
    while sim.tick() < anchor.lands_at - 1 {
        assert!(
            !fizzled(&step(&mut sim, Vec::new())),
            "in flight until tick {}",
            anchor.lands_at
        );
    }
    assert!(
        fizzled(&step(&mut sim, Vec::new())),
        "fizzles in tick {}",
        anchor.lands_at
    );
    let held = sim.held().find(|h| h.object.id == CASTER).expect("still aboard");
    assert_eq!(held.object.anchor, None, "its anchor gone");
}
