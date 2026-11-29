//! Its tracked hull: it crushes, and its armour is directional (`factions/cults/units/bastion.md > UnitBase`).

use sc_sim::Target;

use super::*;

/// It crushes an enemy infantryman it drives over.
#[test]
fn it_crushes_enemy_infantry_it_drives_over() {
    let mut t = base()
        .spawn(MILITANT, Some(P2), SpawnAt::Point(START + Vec2::new(300.0, 0.0)))
        .start();
    t.without_auto_targeting();
    t.order_at(1, P2, &[id(2)], OrderKind::Hold, false);
    t.order_at(
        1,
        P1,
        &[B1],
        OrderKind::Move(Target::Point(START + Vec2::new(600.0, 0.0))),
        false,
    );
    step_to(&mut t, 300, "crushed", |t| {
        (t.events().iter())
            .any(|(_, e)| matches!(e, SimEvent::Crushed { id: dead, crusher, .. } if *dead == id(2) && *crusher == B1))
    });
}

/// The damage of one Gunner's shot at an idle Bastion, from `from` (east is its front, west its rear).
fn shot_from(from: Vec2) -> f32 {
    let mut t = base().spawn(GUNNER, Some(P2), SpawnAt::Point(START + from)).start();
    t.without_auto_targeting();
    t.order_at(1, P2, &[id(2)], OrderKind::Attack(B1), false);
    step_to(&mut t, 200, "hit", |t| !hits_on(t, B1).is_empty());
    hits_on(&t, B1)[0].2
}

/// A hit on its front does less than one on its rear, by the combat rule's multipliers over its armour.
#[test]
fn hits_on_its_front_do_less_than_hits_on_its_rear() {
    let front = shot_from(Vec2::new(3.0 * GU, 0.0));
    let rear = shot_from(Vec2::new(-3.0 * GU, 0.0));
    let tuning = &sc_sim::tuning::combat::BUILTIN;
    assert!(front < rear, "front {front}, rear {rear}");
    assert_eq!(front, (16.0 - 3.0) * tuning.directional_front);
    assert_eq!(rear, (16.0 - 3.0) * tuning.directional_rear);
}
