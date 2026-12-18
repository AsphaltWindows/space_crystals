//! Deploying and undeploying (`factions/syndicate/units/laser_battery.md > Deploy (ability)`, `systems/mechanics/
//! modes.md > Archetype: Deploy (an order)`), on the vehicle deploy model (`tests/vehicle_deploy/`): 96 frames each
//! way, the held order, the battery charging through the switch, and the orders Shift-queued behind a switch.

use super::*;

/// Deploy takes 96 frames, the unit its mobile type until the last, then the deployed one where it stood, and
/// Undeploy 96 more back. The battery, emptied by an Amplified surge first, charges 5 a second the whole time: in the
/// mobile type, through each switch and in the deployed type.
#[test]
fn the_battery_charges_through_the_96_frames_each_way() {
    let mut t = against_a_factory(BATTERY);
    give(&mut t, amplify());
    give(&mut t, order(attack(TARGET), false));
    until_surges(&mut t, TARGET, ARMOR, 1);
    let stood = (object(&t, UNIT).pos, object(&t, UNIT).facing);
    let given = give(&mut t, order(deploy(), false));
    assert_eq!(current(&t), Some(deploy()), "it replaces the Attack");
    let mut last = charge(&t);
    for tick in given + 1..=given + FRAMES {
        t.step();
        let now = charge(&t);
        assert!(now > last, "charging at {tick}: {last} to {now}");
        assert!(
            (now - last - 5.0 / sc_sim::units::TICKS_PER_SECOND as f32).abs() < 1e-3,
            "5 a second: {last} to {now}"
        );
        last = now;
        let kind = object(&t, UNIT).kind;
        assert_eq!(
            kind,
            if tick < given + FRAMES { BATTERY } else { DEPLOYED },
            "at {tick}"
        );
    }
    assert_eq!(kind_changes(&t), [(given + FRAMES, UNIT, DEPLOYED)]);
    assert_eq!((object(&t, UNIT).pos, object(&t, UNIT).facing), stood, "where it stood");
    let given = give(&mut t, order(undeploy(), false));
    t.run_until(given + FRAMES - 1);
    assert_eq!(object(&t, UNIT).kind, DEPLOYED);
    let before = charge(&t);
    t.step();
    assert_eq!(object(&t, UNIT).kind, BATTERY);
    assert!(charge(&t) > before, "and back");
}

/// The last order given is held: an Attack on an aircraft given while the Battery deploys is held and run as the deploy
/// ends, the deployed type's weapon being the one for it.
#[test]
fn an_attack_on_an_aircraft_given_while_it_deploys_is_held_and_runs_once_deployed() {
    let mut t = field(BATTERY, |b| {
        b.spawn(
            ObjectKind::Hornet,
            Some(P2),
            SpawnAt::Point(from_home(gu(5.0), gu(1.0))),
        )
    });
    let hornet = ObjectId(2);
    let given = give(&mut t, order(deploy(), false));
    t.run(20);
    give(&mut t, order(attack(hornet), false));
    assert_eq!(object(&t, UNIT).kind, BATTERY, "still switching");
    t.run_until(given + FRAMES);
    assert_eq!(object(&t, UNIT).kind, DEPLOYED);
    assert_eq!(current(&t), Some(attack(hornet)), "held, then run");
    assert!(dropped(&t).is_empty(), "{:?}", dropped(&t));
    until_surges(&mut t, hornet, HORNET_ARMOR, 1);
}

/// When deploying completes, the held orders are validated against the deployed type: an Attack on a ground unit, held
/// by the deploying Battery, is dropped as it deploys (a `SimEvent::OrderDropped`), the deployed laser being at air
/// alone.
#[test]
fn a_held_attack_on_a_ground_unit_is_dropped_as_it_deploys() {
    let mut t = against_a_factory(BATTERY);
    let given = give(&mut t, order(deploy(), false));
    give(&mut t, order(attack(TARGET), false));
    t.run_until(given + FRAMES);
    assert_eq!(object(&t, UNIT).kind, DEPLOYED);
    assert_eq!(dropped(&t), [(given + FRAMES, attack(TARGET))]);
    assert_eq!(current(&t), None);
    t.run(80);
    assert!(surges_on(&t, TARGET, ARMOR).is_empty(), "nothing fired at the ground");
}

/// A Shift-Move behind a queued Undeploy is taken, judged against the mobile type the Battery will be, and runs once
/// it is undeployed; a second Shift-Undeploy behind it is refused (`Reject::LacksAbility`).
#[test]
fn a_move_queued_behind_an_undeploy_runs_once_it_is_mobile() {
    let mut t = field(DEPLOYED, |b| b);
    let goal = from_home(gu(5.0), 0.0);
    let tick = t.sim().tick() + 1;
    t.order_at(tick, P1, &[UNIT], undeploy(), true);
    assert_eq!(
        gate(&t, order(move_to(goal), false)),
        Err(Reject::CannotMove),
        "now, as deployed"
    );
    t.step();
    t.order_at(tick + 1, P1, &[UNIT], move_to(goal), true);
    t.step();
    assert_eq!((current(&t), queued(&t)), (Some(undeploy()), vec![move_to(goal)]));
    t.run_until(tick + FRAMES);
    assert_eq!((object(&t, UNIT).kind, current(&t)), (BATTERY, Some(move_to(goal))));
    t.run(600);
    assert!(object(&t, UNIT).pos.distance(goal) < 8.0, "it drove there");
    assert!(dropped(&t).is_empty());
}

/// Behind a queued Deploy the gate judges the deployed type: a second Shift-Deploy is refused
/// (`Reject::LacksAbility`), an Undeploy taken; an Attack on an aircraft is taken, which the mobile Battery refuses,
/// and one on a ground unit refused (`Reject::CannotHit`); it runs when the Battery is deployed.
#[test]
fn an_attack_queued_behind_a_deploy_is_judged_by_the_deployed_weapon() {
    let mut t = field(BATTERY, |b| {
        b.spawn(
            ObjectKind::Hornet,
            Some(P2),
            SpawnAt::Point(from_home(gu(5.0), gu(1.0))),
        )
        .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(16, 13)))
    });
    let (hornet, factory) = (ObjectId(2), ObjectId(3));
    give(&mut t, order(move_to(from_home(gu(1.0), 0.0)), false));
    give(&mut t, order(deploy(), true));
    assert_eq!(queued(&t), [deploy()]);
    assert_eq!(gate(&t, order(deploy(), true)), Err(Reject::LacksAbility));
    assert_eq!(gate(&t, order(undeploy(), true)), Ok(()));
    assert_eq!(gate(&t, order(attack(factory), true)), Err(Reject::CannotHit(factory)));
    assert_eq!(
        gate(&t, order(attack(hornet), false)),
        Err(Reject::CannotHit(hornet)),
        "now, as mobile"
    );
    give(&mut t, order(attack(hornet), true));
    t.run(400);
    assert_eq!(object(&t, UNIT).kind, DEPLOYED);
    assert!(
        !surges_on(&t, hornet, HORNET_ARMOR).is_empty(),
        "the deployed Battery fired at it"
    );
}
