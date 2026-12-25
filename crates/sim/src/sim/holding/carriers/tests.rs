//! The unload's spots where a test needs the sim's inside (`Sim::unload`, `crate::carry`, *Unload All*): in a pocket of
//! cliffs, the passengers come out on the rings that have room for them, and one for whom no ring has a free spot stays
//! aboard (`systems/mechanics/carrying.md > Unloading`).
//! The rings in the open are `tests/transport/unloading.rs`'s, through the gate.

use glam::Vec2;

use crate::defs::ObjectKind;
use crate::ids::{ObjectId, PlayerId};
use crate::network::Place;
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::sim::Sim;
use crate::testing::ScenarioBuilder;

const P1: PlayerId = PlayerId(1);
const TRANSPORT: ObjectId = ObjectId(1);
/// Where the Transport stands in [`POCKET`], facing east: its front 2 su clear of the pocket's east end and its sides
/// 20 su clear of its north and south ends.
const AT: Vec2 = Vec2::new(382.0, 192.0);

/// A 12 × 8 map of cliffs with a pocket of open ground on tiles (4, 2) to (6, 3), x 256..448 and y 128..256, and open
/// ground east of column 7 from row 0 to row 7, but for column 7's cliffs: the pocket is closed.
const POCKET: &str = "
    ccccccccc...
    ccccccccc...
    cccc...cc...
    cccc...cc...
    ccccccccc...
    ccccccccc...
    ccccccccc...
    ccccccccc...
";

/// Player 1's Subterranean Transport ([`TRANSPORT`]), facing east, in [`POCKET`] at [`AT`], and 4 of player 1's Guards
/// in the open ground east of it, taken aboard (ids 2 to 5, boarded in that order): a game with tick 1 run.
fn loaded_in_the_pocket() -> Sim {
    let mut builder = ScenarioBuilder::new(POCKET).faction(P1, Faction::Syndicate).spawn(
        ObjectKind::SubterraneanTransport,
        Some(P1),
        SpawnAt::Point(AT),
    );
    for k in 0..4 {
        let at = Vec2::new(624.0 + 64.0 * (k % 2) as f32, 64.0 + 128.0 * (k / 2) as f32);
        builder = builder.spawn(ObjectKind::Guard, Some(P1), SpawnAt::Point(at));
    }
    let mut sim = Sim::new(&builder.build());
    sim.step(&Default::default());
    for n in 2..6 {
        assert!(
            sim.take_off_map(ObjectId(n), Place::Carrier(TRANSPORT), true),
            "#{n} aboard"
        );
    }
    sim
}

/// In the pocket, a Guard (round, 41 su across) comes out through the Transport's rear hatch onto the rows behind it
/// (`crate::carry`, the rear hatch): the nearest, 88.5 su back, has two spots, 22.5 su either side of its centreline,
/// the north one first, and both have room; the second row, 133.5 su back, reaches into the cliffs at the pocket's
/// west end. The two passengers longest aboard come out on the first row, facing as the Transport does; the other two
/// stay aboard, and the Transport's room stays 2.
#[test]
fn in_a_pocket_two_come_out_behind_it_and_two_with_no_free_spot_stay_aboard() {
    let mut sim = loaded_in_the_pocket();
    sim.events.clear();
    sim.unload(TRANSPORT);
    let out: Vec<(ObjectId, Vec2, f32)> = (sim.objects())
        .filter(|o| o.kind == ObjectKind::Guard)
        .map(|o| (o.id, o.pos, o.facing))
        .collect();
    assert_eq!(out.len(), 2, "two out: {out:?}");
    for (&(id, pos, facing), across) in out.iter().zip([-22.5, 22.5]) {
        let behind = AT + Vec2::new(-88.5, across);
        assert!(
            pos.distance(behind) < 0.01,
            "{id:?} at {pos}: 88.5 su behind it, {across} su across"
        );
        assert_eq!(facing, 0.0, "{id:?} faces as the Transport does");
    }
    assert_eq!(
        out.iter().map(|&(id, ..)| id).collect::<Vec<_>>(),
        [ObjectId(2), ObjectId(3)],
        "the longest aboard"
    );
    let aboard: Vec<ObjectId> = sim.passengers(TRANSPORT).iter().map(|held| held.object.id).collect();
    assert_eq!(aboard, [ObjectId(4), ObjectId(5)], "no free spot: aboard still");
    assert_eq!(sim.room(TRANSPORT), 2);
    assert_eq!(sim.events.len(), 2, "an Unloaded each: {:?}", sim.events);
}

/// `systems/mechanics/damage_ramp.md > Rules`: entering a carrier ends a damage ramp under way, with the rest of the
/// attack (`Sim::take_off_map`).
#[test]
fn entering_a_carrier_ends_a_damage_ramp() {
    let builder = ScenarioBuilder::new(POCKET)
        .faction(P1, Faction::Syndicate)
        .spawn(ObjectKind::SubterraneanTransport, Some(P1), SpawnAt::Point(AT))
        .spawn(ObjectKind::Guard, Some(P1), SpawnAt::Point(Vec2::new(624.0, 64.0)));
    let mut sim = Sim::new(&builder.build());
    sim.step(&Default::default());
    let guard = ObjectId(2);
    let ramp = crate::combat::Ramp {
        target: TRANSPORT,
        hits: 1,
    };
    sim.objects.get_mut(&guard).unwrap().attack.as_mut().unwrap().ramp = Some(ramp);
    assert!(sim.take_off_map(guard, Place::Carrier(TRANSPORT), true));
    let held = sim.held_unit(guard).expect("aboard");
    assert_eq!(held.object.attack.as_ref().unwrap().ramp, None);
}
