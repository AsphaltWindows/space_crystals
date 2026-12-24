use glam::Vec2;

use super::*;
use crate::sim::capabilities::of_kind;

const P1: Option<PlayerId> = Some(PlayerId(1));
const P2: Option<PlayerId> = Some(PlayerId(2));

/// An object of `kind`, `id`, of `owner`, at `pos`, as its kind starts it.
fn object(id: u32, kind: ObjectKind, owner: Option<PlayerId>, pos: Vec2) -> Object {
    let mut o = of_kind(&BTreeMap::new(), kind, None, 0);
    (o.id, o.owner, o.pos) = (ObjectId(id), owner, pos);
    o
}

fn mine() -> MineDef {
    def_of(ObjectKind::Mine).expect("a mine")
}

/// Infantry and ground vehicles set mines off, the Subterranean Transport above ground included; hover units, air
/// units, a burrowed Transport, structures and mines don't.
#[test]
fn infantry_and_ground_vehicles_set_mines_off() {
    let at = Vec2::ZERO;
    for (kind, sets) in [
        (ObjectKind::Peacekeeper, true),
        (ObjectKind::Recruit, true),
        (ObjectKind::Twister, true),
        (ObjectKind::SubterraneanTransport, true),
        (ObjectKind::SubterraneanTransportBurrowed, false),
        (ObjectKind::Drone, false),
        (ObjectKind::Sparrow, false),
        (ObjectKind::Mine, false),
        (ObjectKind::DeploymentCenter, false),
    ] {
        assert_eq!(sets_off(&object(1, kind, P2, at), &mine()), sets, "{kind:?}");
    }
    assert_eq!(carried(ObjectKind::Twister), Some(mine()));
    assert_eq!(carried(ObjectKind::DroneOperator), None);
}

/// A mine (1) of player 1's: an own Peacekeeper on it sets nothing off, nor an enemy one whose centre is 49 su from its
/// centre, its shape well within the radius; at 47 su, the step sets its fuse 16 ticks on, and it is due in that
/// tick, not before, wherever the Peacekeeper went.
#[test]
fn an_enemy_within_the_radius_sets_the_fuse() {
    let mut objects = BTreeMap::new();
    objects.insert(ObjectId(1), object(1, ObjectKind::Mine, P1, Vec2::ZERO));
    objects.insert(ObjectId(2), object(2, ObjectKind::Peacekeeper, P1, Vec2::ZERO));
    objects.insert(
        ObjectId(3),
        object(3, ObjectKind::Peacekeeper, P2, Vec2::new(49.0, 0.0)),
    );
    assert_eq!(step(&mut objects, ObjectId(9), 10), []);
    assert_eq!(objects[&ObjectId(1)].fuse, None, "an own unit, and an enemy 49 su away");
    objects.get_mut(&ObjectId(3)).unwrap().pos.x = 47.0;
    assert_eq!(step(&mut objects, ObjectId(9), 10), []);
    assert_eq!(objects[&ObjectId(1)].fuse, Some(26));
    objects.get_mut(&ObjectId(3)).unwrap().pos.x = 500.0;
    assert_eq!(step(&mut objects, ObjectId(9), 25), []);
    assert_eq!(step(&mut objects, ObjectId(9), 26), [ObjectId(1)]);
    let blast = blast(&objects[&ObjectId(1)], &mine(), 26);
    assert_eq!(
        (blast.to, blast.damage, blast.radius, blast.domain, blast.lands_at),
        (Vec2::ZERO, 300.0, 64.0, TargetDomain::Ground, 26)
    );
}

/// `factions/gdo/units/twister.md > Placeholder stats`: a Peacekeeper's single-target hit on a mine, whose PointArmor is
/// at least its Damage, does only the minimum damage (`systems/combat.md > MinimumDamage`), through the damage path. No
/// player can see a mine yet, so no gate gives the order: the hit is made here, as phase 5e would make it.
#[test]
fn a_peacekeeper_s_hit_on_a_mine_does_the_minimum() {
    use super::super::damage::{Hit, resolve};
    let attack = ObjectKind::Peacekeeper
        .def()
        .unit
        .as_ref()
        .and_then(|unit| unit.attack)
        .expect("its rifle");
    let armor = ObjectKind::Mine.def().armor;
    assert!(
        attack.damage <= armor.point,
        "{} against {}",
        attack.damage,
        armor.point
    );
    let hit = Hit::single(ObjectId(2), ObjectId(1), attack.damage, 1.0, armor.point, 1.0);
    let minimum = crate::ruleset::rules().tuning.combat.minimum_damage;
    assert_eq!(resolve(&hit, None).hp, minimum);
}
