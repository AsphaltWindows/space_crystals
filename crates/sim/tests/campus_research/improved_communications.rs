//! Improved Communications (`factions/gdo/structures/career_campus.md > Research > Improved Communications`): the
//! Raptor (`factions/gdo/units/raptor.md`), the Twister (`factions/gdo/units/twister.md`) and the Drone Operator's
//! drone see 2 grid units farther, and the drone flies 2 farther from its operator before it falls
//! (`factions/gdo/units/drone_operator.md > Drone limits — how a drone ends`); the operator itself sees as far as
//! before.

use sc_sim::{SU_PER_GU, VisibilityState};

use super::*;

const IC: Tech = Tech::ImprovedCommunications;
const OPERATOR: ObjectKind = ObjectKind::DroneOperator;

/// The row the units stand on, and the column of the tile whose centre they stand 8 su east of.
const ROW: i32 = 20;
const COLUMN: i32 = 20;

/// How many tiles east of `(x, y)` the farthest Visible tile on its row lies, within 15.
fn farthest_east(t: &TestSim, x: i32, y: i32) -> i32 {
    let visible = |k: i32| t.sim().visibility(P1, TilePos::new(x + k, y)) == VisibilityState::Visible;
    assert!(visible(0), "({x}, {y}) itself");
    (1..=15).rev().find(|&k| visible(k)).unwrap_or(0)
}

/// A `kind` of player 1's 8 su east of the centre of tile ([`COLUMN`], [`ROW`]), with Improved Communications granted
/// in tick 2 if `granted`; tick 2 has run.
fn standing(kind: ObjectKind, granted: bool) -> TestSim {
    let mut t = gdo(10, |s| {
        s.spawn(kind, Some(P1), SpawnAt::Point(east_of(COLUMN, ROW, 8.0)))
    });
    if granted {
        t.grant_at(2, P1, IC);
    }
    run_checked(&mut t, 2);
    t
}

/// 8 su east of a tile's centre, a unit sees the tile its SightRange in grid units east of it, and not the next
/// (that one's centre lies 56 su beyond it): with Improved Communications a Raptor sees 9 tiles east instead of 7 and a
/// Twister 8 instead of 6, and a Drone Operator its own 6 either way.
#[test]
fn with_improved_communications_the_raptor_and_the_twister_see_2_farther_and_the_operator_as_far() {
    for (kind, without, with) in [
        (ObjectKind::Raptor, 7, 9),
        (ObjectKind::Twister, 6, 8),
        (OPERATOR, 6, 6),
    ] {
        let seen = |granted| farthest_east(&standing(kind, granted), COLUMN, ROW);
        assert_eq!((seen(false), seen(true)), (without, with), "{kind:?}");
    }
}

/// A drone launched by a Drone Operator 8 su east of tile ([`COLUMN`], [`ROW`]) and moved by a debug teleport 4 tiles
/// north of it, 8 su east of that tile's centre, where the operator sees 4 tiles east on that row, after [`standing`]:
/// tick 5 has run.
/// The drone.
fn drone_up_north(t: &mut TestSim) -> ObjectId {
    t.at(3, P1, order(&[6], OrderKind::Launch));
    run_checked(t, 3);
    let [drone] = launched(t)[..] else {
        panic!("one launch: {:?}", launched(t));
    };
    let pos = east_of(COLUMN, ROW - 4, 8.0);
    t.debug_at(4, DebugCommand::SetPosition { id: drone, pos });
    run_checked(t, 5);
    assert_eq!(t.sim().object(drone).map(|o| o.pos), Some(pos), "hovering there");
    drone
}

/// A drone in flight sees 5 tiles east on its row; Improved Communications completing in tick 7, it sees 7 from that
/// tick on.
#[test]
fn a_drone_in_flight_sees_2_farther_as_improved_communications_completes() {
    let mut t = standing(OPERATOR, false);
    drone_up_north(&mut t);
    assert_eq!(farthest_east(&t, COLUMN, ROW - 4), 5);
    t.grant_at(7, P1, IC);
    run_checked(&mut t, 6);
    assert_eq!(farthest_east(&t, COLUMN, ROW - 4), 5, "before the technology");
    run_checked(&mut t, 7);
    assert_eq!(techs(&t), [IC]);
    assert_eq!(farthest_east(&t, COLUMN, ROW - 4), 7, "from its tick");
}

/// With Improved Communications, a drone ordered 12 grid units east, edge to edge, flies past the old leash of 8 and
/// falls past 10, exploding there: its blast's centre lies between 10 grid units and a tick's flight beyond them
/// east of the operator's edge, a Silhouette's 24 su from its centre.
#[test]
fn with_improved_communications_the_drone_falls_past_10_grid_units() {
    let home = east_of(10, ROW, 0.0);
    let mut t = gdo(10, |s| s.spawn(OPERATOR, Some(P1), SpawnAt::Point(home)));
    t.grant_at(2, P1, IC);
    t.at(2, P1, order(&[6], OrderKind::Launch));
    run_checked(&mut t, 2);
    assert_eq!(techs(&t), [IC]);
    let [drone] = launched(&t)[..] else {
        panic!("one launch: {:?}", launched(&t));
    };
    let far = home + Vec2::new(12.0 * SU_PER_GU + 24.0, 0.0);
    t.at(
        3,
        P1,
        Command::Order {
            units: vec![drone],
            kind: OrderKind::Move(sc_sim::Target::Point(far)),
            queue: false,
        },
    );
    let blasts = |t: &TestSim| {
        (t.events().iter())
            .filter_map(|(_, e)| match *e {
                SimEvent::Blast { at, attacker, .. } => Some((at, attacker)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    step_until(&mut t, 300, "the drone falls", |t| t.sim().object(drone).is_none());
    let [(centre, attacker)] = blasts(&t)[..] else {
        panic!("one blast: {:?}", blasts(&t));
    };
    assert_eq!(attacker, Some(drone));
    let out = centre.x - home.x - 24.0;
    let leash = 10.0 * SU_PER_GU;
    assert!(
        out > leash && out <= leash + 10.0,
        "at the leash's edge, a tick's flight past it: {out}"
    );
}
