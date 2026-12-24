//! The landing marker: the bomb owner's while it falls, no one else's, and gone once it has landed.

use sc_sim::testing::ScenarioBuilder;
use sc_sim::{ObjectId, PlayerId, TickInputs};

use super::*;
use crate::viewer_events::Sighting;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn bomb(weapon: ObjectKind) -> Flight {
    let (from, to) = (Vec2::new(64.0, 64.0), Vec2::new(256.0, 64.0));
    Flight {
        tick: 0,
        shooter: ObjectId(1),
        weapon: Some(weapon),
        owner: Some(P1),
        target: None,
        from,
        to,
        lands_at: 10,
        lift: (0.0, 0.0),
        muzzle: None,
        seen: Sighting::path(from, to),
    }
}

fn marks(sim: &Sim, viewer: PlayerId, flights: &[Flight]) -> Vec<BombMark> {
    bomb_marks(sim, &Sight::new(sim, viewer, true), flights, 1.0)
}

#[test]
fn a_bombs_landing_spot_is_marked_to_its_owner_alone_while_it_falls() {
    let mut sim = Sim::new(&ScenarioBuilder::new(&vec![".".repeat(8); 8].join("\n")).build());
    let flights = [bomb(ObjectKind::Specter)];
    for _ in 0..5 {
        sim.step(&TickInputs::default());
    }
    let own = marks(&sim, P1, &flights);
    assert_eq!(own.len(), 1);
    assert_eq!(own[0].at, drawn_at_height(Vec2::new(256.0, 64.0), 0.0));
    assert_eq!(own[0].progress, 0.5);
    assert_eq!(
        marks(&sim, P2, &flights),
        [],
        "an enemy sees the bomb, not where it was aimed"
    );
    assert_eq!(
        marks(&sim, P1, &[bomb(ObjectKind::Grenadier)]),
        [],
        "a grenade is no bomb"
    );
    for _ in 0..5 {
        sim.step(&TickInputs::default());
    }
    assert_eq!(marks(&sim, P1, &flights), [], "landed");
}
