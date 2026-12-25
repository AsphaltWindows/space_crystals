//! The burrow and surface bar and the reserved spot's outline (`super::burrowing`), and what shows to whom.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Command, Faction, ObjectKind, OrderKind, PlayerId, SpawnAt, Vec2};

use super::burrowing::{burrow_done, reserved_spots};
use super::hp_bars;
use crate::fog::Sight;
use crate::tuning::ClientTuning;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const AT: Vec2 = Vec2::new(800.0, 800.0);

/// Player 1's Transport of `kind`, facing east, told to change into the other one, with player 2's Guard near, beside
/// it, clear of the spot one length ahead that it surfaces onto.
fn start(kind: ObjectKind) -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(48); 32].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(kind, Some(P1), SpawnAt::Point(AT))
        .spawn(ObjectKind::Guard, Some(P2), SpawnAt::Point(AT + Vec2::new(0.0, 80.0)))
        .start();
    let units = t.sim().objects().filter(|o| o.kind == kind).map(|o| o.id).collect();
    let into = match kind {
        ObjectKind::SubterraneanTransport => ObjectKind::SubterraneanTransportBurrowed,
        _ => ObjectKind::SubterraneanTransport,
    };
    let order = Command::Order {
        units,
        kind: OrderKind::VehicleDeploy { into },
        queue: false,
    };
    t.at(1, P1, order);
    t
}

fn transport(t: &TestSim) -> &sc_sim::Object {
    t.sim().objects().find(|o| o.owner == Some(P1)).unwrap()
}

fn sight(t: &TestSim, player: PlayerId) -> Sight<'_> {
    Sight::new(t.sim(), player, false)
}

/// The bar rises through a burrow and through a surface, and is gone once the unit has changed type.
#[test]
fn the_bar_follows_a_burrow_and_a_surface() {
    for kind in [
        ObjectKind::SubterraneanTransport,
        ObjectKind::SubterraneanTransportBurrowed,
    ] {
        let mut t = start(kind);
        let mut shares = Vec::new();
        for _ in 0..160 {
            t.step();
            if let Some(share) = burrow_done(transport(&t)) {
                shares.push(share);
            }
        }
        assert!(shares.len() > 10, "{kind:?}: {shares:?}");
        assert!(shares.windows(2).all(|p| p[1] >= p[0]), "{shares:?}");
        assert!(shares.last().is_some_and(|&s| s > 0.9), "{shares:?}");
        assert!(burrow_done(transport(&t)).is_none(), "{kind:?}: done");
    }
}

/// While it surfaces, the spot it reserved, one length ahead, is outlined to its owner; before that, none; and the
/// owner's bar shows.
#[test]
fn a_surfacing_unit_has_its_spot_outlined() {
    let mut t = start(ObjectKind::SubterraneanTransportBurrowed);
    assert!(reserved_spots(t.sim(), &sight(&t, P1)).is_empty(), "not yet");
    let mut spots = 0;
    for _ in 0..30 {
        t.step();
        if let Some(spot) = reserved_spots(t.sim(), &sight(&t, P1)).first() {
            let ahead = AT + Vec2::new(128.0, 0.0);
            assert!(spot.center.distance(ahead) < 1e-3, "{} not {ahead}", spot.center);
            spots += 1;
        }
    }
    assert!(spots > 5, "{spots}");
    let bars = hp_bars(t.sim(), &sight(&t, P1), 1.0, &ClientTuning::BUILTIN, |_| false);
    assert!(bars.iter().any(|b| b.burrow_done.is_some()), "owner's bar");
}

/// Facing south, and facing south-east (45°), the outline of the spot a surfacing Transport reserved is its surfaced
/// Silhouette turned with its facing on the spot one length ahead (`sc_sim::Shape::silhouette`): 88 su across and
/// 128 su along, facing south.
#[test]
fn the_reserved_spot_turns_with_the_facing() {
    for facing in [std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_4] {
        let mut t = ScenarioBuilder::new(&vec![".".repeat(48); 32].join("\n"))
            .faction(P1, Faction::Syndicate)
            .faction(P2, Faction::Gdo)
            .spawn(ObjectKind::SubterraneanTransportBurrowed, Some(P1), SpawnAt::Point(AT))
            .start();
        let id = transport(&t).id;
        t.face(id.0, facing).check_invariants(true);
        let order = Command::Order {
            units: vec![id],
            kind: OrderKind::VehicleDeploy {
                into: ObjectKind::SubterraneanTransport,
            },
            queue: false,
        };
        t.at(1, P1, order);
        let spot = (0..30)
            .find_map(|_| {
                t.step();
                reserved_spots(t.sim(), &sight(&t, P1)).first().copied()
            })
            .expect("its spot reserved");
        let end = AT + sc_sim::math::facing_vector(facing) * 128.0;
        let silhouette = sc_sim::Shape::silhouette(ObjectKind::SubterraneanTransport, end, facing);
        let corners = spot.corners(0.0);
        for corner in silhouette.corners() {
            let on = corners.iter().any(|c| c.distance(corner) < 1e-3);
            assert!(on, "facing {facing}: {corner} not among {corners:?}");
        }
        if facing == std::f32::consts::FRAC_PI_2 {
            let lo = corners.iter().copied().reduce(Vec2::min).unwrap();
            let hi = corners.iter().copied().reduce(Vec2::max).unwrap();
            assert!((hi - lo).distance(Vec2::new(88.0, 128.0)) < 1e-3, "{lo} to {hi}");
        }
    }
}
