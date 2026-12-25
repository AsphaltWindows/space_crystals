//! Its hit points, armour and sight (`factions/syndicate/units/subterranean_transport.md > Placeholder stats`): MaxHP
//! 275, PointArmor 2 and FullArmor by the area rule (`systems/units.md > FullArmor`, about 39.4 at 128 × 88), sight 5
//! grid units. Its Tunnel Space and capacity are `production`'s and `boarding`'s.

use super::*;

/// Its HP, on the map.
fn hp(t: &TestSim) -> f32 {
    object(t, id(1)).hp.expect("destructible")
}

/// A fresh Transport (1) has 275 of 275 HP. Player 2's deployed Artillery Rig (2), 480 su off, shells its centre: the
/// whole Transport inside the blast, its share of the shell's damage less its FullArmor leaves it at about 23 HP.
#[test]
fn a_fresh_transport_has_275_hp_and_one_artillery_shell_leaves_it_about_23() {
    let mut t = started(field().spawn(TRANSPORT, Some(P1), point(600.0, 600.0)).spawn(
        ObjectKind::ArtilleryRigDeployed,
        Some(P2),
        point(1240.0, 600.0),
    ));
    assert_eq!(
        (object(&t, id(1)).hp, object(&t, id(1)).def().max_hp),
        (Some(MAX_HP), Some(MAX_HP))
    );
    // A direct shell: on its centre.
    let direct = order(&[id(2)], OrderKind::AttackGround(Vec2::new(600.0, 600.0)));
    assert_eq!(gate(&t, P2, direct.clone()), Ok(()));
    let tick = t.sim().tick() + 1;
    t.at(tick, P2, direct);
    step_until(&mut t, 300, "the first shell lands", |t| hp(t) < MAX_HP);
    let left = hp(&t);
    println!("one Artillery Rig shell leaves it at {left} HP");
    assert!((left - 23.0).abs() < 1.5, "about 23 HP left: {left}");
}

/// Player 2's Rocketman (2) fires at the Transport (1) standing still, a Guard (3) of player 1's aboard: each missile
/// lands on its centre; three leave it alive, the fourth destroys it, and the Guard dies with it.
#[test]
fn four_centred_rocketman_missiles_destroy_it_and_its_passenger() {
    let mut t = started(
        field()
            .spawn(TRANSPORT, Some(P1), point(600.0, 600.0))
            .spawn(ObjectKind::Rocketman, Some(P2), point(950.0, 600.0))
            .spawn(GUARD, Some(P1), point(450.0, 600.0)),
    );
    board(&mut t, &[id(3)], id(1));
    let tick = t.sim().tick() + 1;
    t.at(tick, P2, order(&[id(2)], OrderKind::Attack(id(1))));
    let mut hits = Vec::new();
    let mut last = hp(&t);
    while t.sim().object(id(1)).is_some() {
        assert!(t.sim().tick() < tick + 1200, "it is destroyed\n{}", t.ascii(None));
        t.step();
        if let Some(o) = t.sim().object(id(1)) {
            let now = o.hp.expect("destructible");
            if now < last {
                hits.push(last - now);
                last = now;
            }
        }
    }
    println!("three missiles took {hits:?}, the fourth the rest of {last}");
    assert_eq!(hits.len(), 3, "alive after three: {hits:?}");
    let died: Vec<ObjectId> = deaths(&t).into_iter().map(|(_, unit, _)| unit).collect();
    assert!(
        died.contains(&id(1)) && died.contains(&id(3)),
        "it and the Guard aboard: {died:?}"
    );
}

/// Its sight is 5 grid units: player 1's Transport (1) shows player 1 player 2's Rocketman 4.5 grid units off (2),
/// and not the one 6.5 grid units off (3).
#[test]
fn surfaced_it_reveals_5_grid_units() {
    let mut t = started(
        field()
            .spawn(TRANSPORT, Some(P1), point(600.0, 600.0))
            .spawn(ObjectKind::Rocketman, Some(P2), point(600.0 + 4.5 * 64.0, 600.0))
            .spawn(ObjectKind::Rocketman, Some(P2), point(600.0, 600.0 + 6.5 * 64.0)),
    );
    t.step();
    assert!(t.sim().is_visible(P1, object(&t, id(2))), "4.5 grid units off: seen");
    assert!(!t.sim().is_visible(P1, object(&t, id(3))), "6.5 grid units off: unseen");
}
