//! The infantry's toughness (`systems/units.md > Infantry relationships > Toughness`): each unit's MaxHP, MaxShields
//! and armour as its own doc settles them, and what a hit does to the ones whose armour is 0.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{ObjectId, ObjectKind, OrderKind, PlayerId, SimEvent, Vec2};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

/// 16 x 8 tiles of open ground.
const MAP: &str = "
    ................
    ................
    ................
    ................
    ................
    ................
    ................
    ................
";

/// A Guard's Damage, `factions/syndicate/units/guard.md`.
const GUARD_DAMAGE: f32 = 18.0;

/// The unit's HP and Shields, spawned fresh.
fn fresh(kind: ObjectKind) -> (Option<f32>, Option<f32>) {
    let mut t = ScenarioBuilder::new(MAP).start();
    t.spawn_unit_at(1, kind, P1, Vec2::new(300.0, 250.0));
    t.run_until(2);
    let o = t.sim().object(ObjectId(1)).expect("spawned");
    (o.hp, o.shields)
}

/// The damage of the first hit of an `attacker` (player 2) on a `victim` (player 1) 180 su away.
fn first_hit(attacker: ObjectKind, victim: ObjectKind) -> f32 {
    let mut t: TestSim = ScenarioBuilder::new(MAP).start();
    t.spawn_unit_at(1, victim, P1, Vec2::new(300.0, 250.0))
        .spawn_unit_at(1, attacker, P2, Vec2::new(300.0, 430.0))
        .order_at(2, P2, &[ObjectId(2)], OrderKind::Attack(ObjectId(1)), false);
    t.run_until(40);
    t.events()
        .iter()
        .find_map(|(_, e)| match e {
            SimEvent::Hit { target, damage, .. } if *target == ObjectId(1) => Some(*damage),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{attacker:?} hits {victim:?}"))
}

/// Each unit's MaxHP and MaxShields, from its own doc (`systems/units.md > Infantry relationships > Toughness`).
#[test]
fn each_infantry_unit_has_its_settled_hp_and_shields() {
    let table = [
        (ObjectKind::Peacekeeper, 75.0, None),
        (ObjectKind::Rocketman, 55.0, None),
        (ObjectKind::Agent, 100.0, None),
        (ObjectKind::Grenadier, 100.0, None),
        (ObjectKind::Guard, 120.0, None),
        (ObjectKind::SabreLegionnaire, 80.0, Some(15.0)),
        (ObjectKind::RifleLegionnaire, 80.0, Some(15.0)),
        (ObjectKind::SlingerMissile, 80.0, Some(15.0)),
        (ObjectKind::SlingerRifle, 80.0, Some(15.0)),
        (ObjectKind::Recruit, 45.0, None),
        (ObjectKind::Militant, 45.0, None),
        (ObjectKind::Gunner, 45.0, None),
    ];
    for (kind, hp, shields) in table {
        assert_eq!(fresh(kind), (Some(hp), shields), "{kind:?}");
    }
}

/// A Rocketman, an Agent and a Grenadier have 0 PointArmor: a hit's full damage.
#[test]
fn the_unarmoured_infantry_take_a_hits_full_damage() {
    for kind in [ObjectKind::Rocketman, ObjectKind::Agent, ObjectKind::Grenadier] {
        assert_eq!(first_hit(ObjectKind::Guard, kind), GUARD_DAMAGE, "{kind:?}");
    }
}

/// A Peacekeeper and a Guard have 1 PointArmor: a Militant's hit on each loses 1 against the same hit on a Rocketman.
#[test]
fn the_peacekeeper_and_the_guard_lose_one_to_armour() {
    let full = first_hit(ObjectKind::Militant, ObjectKind::Rocketman);
    for kind in [ObjectKind::Peacekeeper, ObjectKind::Guard] {
        assert_eq!(first_hit(ObjectKind::Militant, kind), full - 1.0, "{kind:?}");
    }
}
