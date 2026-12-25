//! Burrowing and surfacing drive it forward one length (`factions/syndicate/units/subterranean_transport.md >
//! Burrowing and surfacing drive it forward one length`, `sc_sim::vehicle_deploy`, the drive): it ends its 2 s 128 su
//! straight ahead, nose first, and meanwhile is on one spot, where it burrows from until it is under and the spot it
//! surfaces onto from its Surface's first frame; Burrow needs drillable ground for that length, and Surface's check
//! and its reservation are the spot it ends on.

use super::burrowing::{FRAMES, burrow, burrowed_on, give, surface};
use super::*;

/// Its x, kind and whether player 2 sees it, at the end of each tick until `ticks` are done.
fn track(t: &mut TestSim, ticks: Tick) -> Vec<(f32, ObjectKind, bool)> {
    (0..ticks)
        .map(|_| {
            t.step();
            let o = object(t, id(1));
            (o.pos.x, o.kind, t.sim().is_visible(P2, o))
        })
        .collect()
}

/// In the open, facing east, the Transport (1) burrows: through its 64 ticks it stays where it is, facing east, player
/// 2's Peacekeeper (2) seeing it all the way, and with the last it is underground one body length ahead, unseen. Then
/// it surfaces: seen from its first frame, and on the spot one length further east from then on, it rises over 64
/// ticks and is up there.
#[test]
fn it_burrows_and_surfaces_one_body_length_forward_each() {
    let mut t = started(field().spawn(TRANSPORT, Some(P1), point(600.0, 600.0)).spawn(
        ObjectKind::Peacekeeper,
        Some(P2),
        point(700.0, 900.0),
    ));
    give(&mut t, order(&[id(1)], burrow()));
    let down = track(&mut t, FRAMES);
    for (k, &(x, kind, seen)) in down.iter().enumerate() {
        let done = k < FRAMES as usize - 1;
        let at = if done { 600.0 } else { 728.0 };
        assert_eq!(x, at, "frame {k}");
        assert_eq!(kind == TRANSPORT, done, "frame {k}: on the surface until the last");
        assert!(seen || !done, "frame {k}: seen while it burrows");
    }
    let o = object(&t, id(1));
    assert_eq!((o.kind, o.pos.y), (BURROWED, 600.0));
    assert!(o.facing.abs() < 1e-3, "nose first");
    t.step();
    assert!(!t.sim().is_visible(P2, object(&t, id(1))), "underground there, unseen");
    give(&mut t, order(&[id(1)], surface()));
    let up = track(&mut t, FRAMES);
    for (k, &(x, kind, seen)) in up.iter().enumerate() {
        assert_eq!(x, 856.0, "frame {k}: on the spot it surfaces onto");
        assert_eq!(kind == TRANSPORT, k == FRAMES as usize - 1, "frame {k}: up at the last");
        assert!(seen, "frame {k}: seen from its first frame");
    }
}

/// Facing east with its nose 4 su short of player 1's Generator (2), on tiles (11, 9) to (12, 10), the Transport (1)
/// burrows while player 2's Grenadier (3) blasts the Generator's far side, more than a blast's radius from the
/// Transport's spot: through the 2 s the Transport stays on that spot, unhurt, as the blasts land on the Generator,
/// and it ends underground one length ahead, beneath the Generator.
#[test]
fn burrowing_against_a_building_it_stays_on_its_spot_out_of_a_blast_beyond() {
    let mut t = started(
        field()
            .spawn(TRANSPORT, Some(P1), point(636.0, 640.0))
            .spawn(ObjectKind::Generator, Some(P1), tile(11, 9))
            .spawn(ObjectKind::Grenadier, Some(P2), point(832.0, 900.0)),
    );
    let generator = sc_sim::Shape::of(object(&t, id(2)));
    let (spot, full) = (Vec2::new(636.0, 640.0), hp(&t, id(2)));
    let blast = order(&[id(3)], OrderKind::AttackGround(Vec2::new(832.0, 640.0)));
    assert_eq!(gate(&t, P2, blast.clone()), Ok(()));
    t.at(t.sim().tick() + 1, P2, blast);
    give(&mut t, order(&[id(1)], burrow()));
    for k in 0..FRAMES - 1 {
        t.step();
        let o = object(&t, id(1));
        assert_eq!((o.kind, o.pos), (TRANSPORT, spot), "frame {k}: on its own spot");
        assert!(
            !sc_sim::Shape::of(o).overlaps(&generator),
            "frame {k}: short of the Generator"
        );
        assert_eq!(o.hp, Some(MAX_HP), "frame {k}: out of the blasts");
    }
    assert!(hp(&t, id(2)) < full, "the blasts landed meanwhile");
    t.step();
    let o = object(&t, id(1));
    assert_eq!(
        (o.kind, o.pos),
        (BURROWED, spot + Vec2::new(128.0, 0.0)),
        "under, one length ahead"
    );
    assert!(sc_sim::Shape::of(o).overlaps(&generator), "beneath the Generator");
}

/// Burrowed at (600, 600), facing east, the Transport (1) surfaces with player 1's Guards (2, 3) standing over its back
/// half, between where it is underground and the spot one length ahead, and player 2's Grenadier (4) blasting that
/// spot's far end, more than a blast's radius from the Transport underground. From its Surface's first frame on it is
/// on that spot, a target to player 2 and hurt by a blast while it surfaces, and its box never overlaps a Guard.
#[test]
fn surfacing_it_is_on_its_end_spot_from_its_first_frame() {
    let mut t = burrowed_on(&flat(40, 24), 600.0, 600.0, |b| {
        b.spawn(GUARD, Some(P1), point(620.0, 570.0))
            .spawn(GUARD, Some(P1), point(620.0, 630.0))
            .spawn(ObjectKind::Grenadier, Some(P2), point(760.0, 860.0))
    });
    let blast = order(&[id(4)], OrderKind::AttackGround(Vec2::new(760.0, 600.0)));
    assert_eq!(gate(&t, P2, blast.clone()), Ok(()));
    t.at(t.sim().tick() + 1, P2, blast);
    t.run(60);
    assert_eq!(hp(&t, id(1)), MAX_HP, "underground, out of the blasts");
    give(&mut t, order(&[id(1)], surface()));
    assert_eq!(object(&t, id(1)).pos, Vec2::new(600.0, 600.0), "no frame done yet");
    let end = Vec2::new(728.0, 600.0);
    let mut hurt = false;
    for k in 0..FRAMES {
        t.step();
        let o = object(&t, id(1));
        assert_eq!((o.pos, o.prev_pos), (end, end), "frame {k}: on its end spot, no slide");
        let attack = order(&[id(4)], OrderKind::Attack(id(1)));
        assert_eq!(gate(&t, P2, attack), Ok(()), "frame {k}: a target");
        let body = sc_sim::Shape::of(o);
        for guard in [id(2), id(3)] {
            assert!(
                !body.overlaps(&sc_sim::Shape::of(object(&t, guard))),
                "frame {k}: clear of {guard:?}"
            );
        }
        hurt |= o.hp < Some(MAX_HP);
    }
    assert_eq!(object(&t, id(1)).kind, TRANSPORT, "up");
    assert!(hurt, "a blast on its end spot hurt it while it surfaced");
}

/// Facing east with its nose one tile short of player 2's Factory (2), on tiles (12, 8) to (14, 10), the Transport (1)
/// burrows: the building ahead doesn't matter, and it ends underground one length ahead, half beneath the Factory.
/// Facing a Mountain within one length of it, its Burrow is refused, as it is facing a lake (`Reject::Blocked`).
#[test]
fn burrow_dips_under_a_building_ahead_and_is_refused_facing_undrillable_ground() {
    let mut t = started(field().spawn(TRANSPORT, Some(P1), point(640.0, 640.0)).spawn(
        ObjectKind::Factory,
        Some(P2),
        tile(12, 8),
    ));
    let given = give(&mut t, order(&[id(1)], burrow()));
    t.run_until(given + FRAMES);
    let o = object(&t, id(1));
    assert_eq!((o.kind, o.pos), (BURROWED, Vec2::new(768.0, 640.0)), "one length ahead");
    let factory = sc_sim::Shape::of(object(&t, id(2)));
    assert!(sc_sim::Shape::of(o).overlaps(&factory), "partly beneath the Factory");
    for ground in ['M', '~'] {
        let mut rows = vec![".".repeat(40); 24];
        for row in &mut rows[6..14] {
            *row = format!("{}{ground}{}", ".".repeat(12), ".".repeat(27));
        }
        let scenario = ScenarioBuilder::new(&rows.join("\n"))
            .faction(P1, Faction::Syndicate)
            .faction(P2, Faction::Gdo)
            .spawn(TRANSPORT, Some(P1), point(640.0, 640.0));
        let t = started(scenario);
        assert_eq!(
            gate(&t, P1, order(&[id(1)], burrow())),
            Err(Reject::Blocked),
            "facing {ground}"
        );
    }
}

/// Burrowed under open ground, facing east with player 2's Factory (2) one length ahead, the Transport (1) is refused
/// its Surface (`Reject::Blocked`): the spot it would come up on is the Factory's. Turned to face the open ground west
/// by a short move, it surfaces, and comes up one length ahead of where it stood, west.
#[test]
fn surface_is_refused_with_a_building_one_length_ahead_and_works_turned_round() {
    let mut t = burrowed_on(&flat(40, 24), 640.0, 640.0, |b| {
        b.spawn(ObjectKind::Factory, Some(P2), tile(11, 8))
    });
    assert_eq!(gate(&t, P1, order(&[id(1)], surface())), Err(Reject::Blocked));
    give(&mut t, order(&[id(1)], move_to(560.0, 640.0)));
    step_until(&mut t, 300, "it turns west and stops", |t| {
        object(t, id(1)).pos.distance(Vec2::new(560.0, 640.0)) < 1.0 && is_idle(t, id(1))
    });
    let at = object(&t, id(1)).pos;
    assert!(
        (object(&t, id(1)).facing.abs() - sc_sim::math::PI).abs() < 0.01,
        "facing west"
    );
    let given = give(&mut t, order(&[id(1)], surface()));
    t.run_until(given + FRAMES);
    let o = object(&t, id(1));
    assert_eq!(o.kind, TRANSPORT, "up");
    assert!(
        o.pos.distance(at - Vec2::new(2.0 * HALF.x, 0.0)) < 0.01,
        "one length west: {}",
        o.pos
    );
}
