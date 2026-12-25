//! Burrowing and surfacing drive it forward one length (`factions/syndicate/units/subterranean_transport.md >
//! Burrowing and surfacing drive it forward one length`, `sc_sim::vehicle_deploy`, the drive): over its 2 s it moves
//! 128 su straight ahead, nose first, and ends there; Burrow needs drillable ground for that length, and Surface's
//! check and its reservation are the spot it ends on.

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

/// In the open, facing east, the Transport (1) burrows: over its 64 ticks it creeps 2 su a tick east (64 su a second),
/// one body length, facing east throughout, player 2's Peacekeeper (2) seeing it all the way; it is underground there,
/// unseen. Then it surfaces: seen from its first frame, it rises over 64 ticks while moving one length further east,
/// and is up there.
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
        assert!((x - (600.0 + 2.0 * (k + 1) as f32)).abs() < 0.01, "frame {k}: at {x}");
        assert_eq!(kind == TRANSPORT, done, "frame {k}: on the surface until the last");
        assert!(seen || !done, "frame {k}: seen while it burrows");
    }
    let o = object(&t, id(1));
    assert_eq!((o.kind, o.pos.y), (BURROWED, 600.0));
    assert!(
        (o.pos.x - 728.0).abs() < 0.01 && o.facing.abs() < 1e-3,
        "one length ahead, nose first"
    );
    t.step();
    assert!(!t.sim().is_visible(P2, object(&t, id(1))), "underground there, unseen");
    give(&mut t, order(&[id(1)], surface()));
    let up = track(&mut t, FRAMES);
    for (k, &(x, kind, seen)) in up.iter().enumerate() {
        assert!((x - (728.0 + 2.0 * (k + 1) as f32)).abs() < 0.01, "frame {k}: at {x}");
        assert_eq!(kind == TRANSPORT, k == FRAMES as usize - 1, "frame {k}: up at the last");
        assert!(seen, "frame {k}: seen from its first frame");
    }
    assert!((object(&t, id(1)).pos.x - 856.0).abs() < 0.01, "up one length further");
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
