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
/// Twister 8 instead of 6, and a Drone Operator its own 7 either way.
#[test]
fn with_improved_communications_the_raptor_and_the_twister_see_2_farther_and_the_operator_as_far() {
    for (kind, without, with) in [
        (ObjectKind::Raptor, 7, 9),
        (ObjectKind::Twister, 6, 8),
        (OPERATOR, 7, 7),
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

/// With Improved Communications, a drone ordered 12 grid units east flies past the old leash of 8 and falls once its
/// edge is past 10 from the operator's centre (`systems/combat.md > Range Measurement`: a leash range is measured as
/// weapon Range is), exploding there: its blast's centre, less the drone's half-length (12 su), lies between 10 grid
/// units and a tick's flight beyond them east of the operator's centre.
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
    let far = home + Vec2::new(12.0 * SU_PER_GU + 12.0, 0.0);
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
    let out = centre.x - home.x - 12.0;
    let leash = 10.0 * SU_PER_GU;
    assert!(
        out > leash && out <= leash + 10.0,
        "its edge at the leash's, a tick's flight past it: {out}"
    );
}

/// The Raptor (id 6) of player 1, 8 su east of the centre of tile ([`COLUMN`], [`ROW`]), with player 2's Storage (id 7,
/// unarmed) on tiles from (`x`, `y`), auto-targeting on again from tick 2 and Improved Communications granted in tick 2
/// if `granted`; tick 2 has run.
fn raptor_by_a_storage(granted: bool, x: i32, y: i32) -> TestSim {
    let mut t = gdo(10, |s| {
        s.spawn(ObjectKind::Raptor, Some(P1), SpawnAt::Point(east_of(COLUMN, ROW, 8.0)))
            .spawn(ObjectKind::Storage, Some(P2), tile(x, y))
    });
    t.debug_at(2, DebugCommand::SetAutoTargeting { on: true });
    if granted {
        t.grant_at(2, P1, IC);
    }
    run_checked(&mut t, 2);
    t
}

/// Whether the Storage (7) has been hurt or the Raptor (6) has left its place by `ticks` more ticks.
fn engaged_within(t: &mut TestSim, ticks: Tick) -> bool {
    let start = t.pos(6);
    let hp = t.sim().object(ObjectId(7)).and_then(|o| o.hp);
    run_checked(t, t.sim().tick() + ticks);
    t.pos(6) != start || t.sim().object(ObjectId(7)).and_then(|o| o.hp) != hp
}

/// Improved Communications changes sight only (`factions/gdo/structures/career_campus.md > Improved Communications`;
/// `systems/controls/behaviors.md > Acquisition reach`): an idle Raptor sees a Storage 7.4 grid units off, which it sees
/// only with the research, but acquires it neither way; one 3.5 grid units off, it acquires with it as without it.
#[test]
fn an_idle_raptor_with_improved_communications_acquires_only_within_its_old_reach() {
    // The Storage's west edge lies 472 su (7.4 GU) east of the Raptor; the other's, 4 tiles nearer, 216 su.
    for (x, acquires) in [(COLUMN + 8, false), (COLUMN + 4, true)] {
        for granted in [false, true] {
            let mut t = raptor_by_a_storage(granted, x, ROW);
            let seen = t.sim().object(ObjectId(7)).is_some_and(|o| t.sim().is_visible(P1, o));
            if x == COLUMN + 8 {
                assert_eq!(seen, granted, "seen, granted {granted}");
            }
            assert_eq!(engaged_within(&mut t, 400), acquires, "x {x}, granted {granted}");
        }
    }
}

/// An Attack-moving Raptor with the research doesn't leave its route for a Storage 7.4 grid units to its side, which it
/// passes in sight: it never hurts it and arrives. For one 3.5 off it does: it turns off its route toward the Storage,
/// in its range already, only until a corner of it is within its turret's 60° arc (any part of it counts,
/// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2), stops a few su off its route and shells it
/// from there.
#[test]
fn an_attack_moving_raptor_with_improved_communications_keeps_its_route_past_a_target_7_gu_off() {
    let route_y = east_of(COLUMN, ROW, 0.0).y;
    for (y, turns) in [(ROW + 8, false), (ROW + 4, true)] {
        let mut t = raptor_by_a_storage(true, COLUMN + 2, y);
        let hp = t.sim().object(ObjectId(7)).and_then(|o| o.hp);
        let to = east_of(COLUMN + 10, ROW, 8.0);
        t.order_at(3, P1, &[ObjectId(6)], OrderKind::AttackMove(to), false);
        let mut off_route = 0.0f32;
        for _ in 0..600 {
            t.step();
            off_route = off_route.max((t.pos(6).y - route_y).abs());
        }
        let hurt = t.sim().object(ObjectId(7)).and_then(|o| o.hp) < hp;
        assert_eq!(
            (off_route > 1.0, hurt),
            (turns, turns),
            "y {y}: {off_route} su off the route"
        );
        if !turns {
            assert!(t.pos(6).distance(to) < 8.0, "arrived at {}", t.pos(6));
        }
    }
}
