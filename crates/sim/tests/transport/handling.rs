//! Its size and handling (`factions/syndicate/units/subterranean_transport.md > Placeholder stats`, `> No reversing
//! underground`, `> Burrow (ability)`): its 128 × 88 box, Reverse above ground only, and its underground path round
//! the tiles that aren't drillable. Its speeds and turns are `tests/tracked/numbers.rs`'s.

use super::burrowing::{FRAMES, burrowed_on, give, surface};
use super::*;

/// Its box is 128 × 88 su (`> Placeholder stats`), along its facing and across it: its shape (`Shape::of`, which the
/// ground layer and the selection take) has those half extents facing east, and so does what it collides with. A
/// burrowed Transport (1) facing east surfaces onto the spot one length ahead: a Guard just clear of that spot's box,
/// ahead of it or beside it, lets it, one a su closer is in its way (`Reject::Occupied`).
#[test]
fn its_box_and_what_it_collides_with_are_128_by_88() {
    let t = started(field().spawn(TRANSPORT, Some(P1), point(600.0, 600.0)));
    assert_eq!(sc_sim::Shape::of(object(&t, id(1))).bound_half(), HALF);
    let spot = Vec2::new(600.0 + 2.0 * HALF.x, 600.0);
    let clear = HALF + Vec2::splat(GUARD_RADIUS + 0.5);
    for (side, guard) in [
        ("ahead", Vec2::new(spot.x + clear.x, spot.y)),
        ("beside", Vec2::new(spot.x, spot.y + clear.y)),
    ] {
        let g = burrowed_on(&flat(40, 24), 600.0, 600.0, |b| {
            b.spawn(GUARD, Some(P2), SpawnAt::Point(guard))
        });
        assert_eq!(gate(&g, P1, order(&[id(1)], surface())), Ok(()), "{side}: clear");
        let closer = guard - (guard - spot).normalize();
        let g = burrowed_on(&flat(40, 24), 600.0, 600.0, |b| {
            b.spawn(GUARD, Some(P2), SpawnAt::Point(closer))
        });
        assert_eq!(
            gate(&g, P1, order(&[id(1)], surface())),
            Err(Reject::Occupied(id(2))),
            "{side}: in its way"
        );
    }
}

/// `> No reversing underground`: a burrowed Transport (1) takes no Reverse, the gate's refusal
/// ([`Reject::CannotReverse`]) the usual unavailable-command feedback; surfaced, a Reverse to a point west backs it
/// there, facing east all the way, at up to 192 su a second.
#[test]
fn burrowed_it_takes_no_reverse_and_surfaced_it_backs_up() {
    let mut t = burrowed_on(&flat(40, 24), 600.0, 600.0, |b| b);
    let back = OrderKind::Reverse(Vec2::new(200.0, 600.0));
    assert_eq!(gate(&t, P1, order(&[id(1)], back)), Err(Reject::CannotReverse));
    let given = give(&mut t, order(&[id(1)], surface()));
    t.run_until(given + FRAMES);
    assert_eq!(object(&t, id(1)).kind, TRANSPORT, "up");
    let up = object(&t, id(1)).pos;
    let goal = Vec2::new(up.x - 400.0, up.y);
    give(&mut t, order(&[id(1)], OrderKind::Reverse(goal)));
    let mut fastest: f32 = 0.0;
    for _ in 0..400 {
        let before = object(&t, id(1)).pos;
        t.step();
        let o = object(&t, id(1));
        fastest = fastest.max(o.pos.distance(before));
        assert!(
            o.facing.abs() < 1e-3 && o.pos.x <= before.x + 1e-3,
            "backing west, facing east"
        );
        if o.pos.distance(goal) < 1.0 {
            break;
        }
    }
    assert!(object(&t, id(1)).pos.distance(goal) < 1.0, "it backed up there");
    assert!(
        (fastest - per_sec(192.0)).abs() < 1e-3,
        "at up to 192 su a second: {fastest}"
    );
}

/// `> Burrow (ability)`: underground it can't go through tiles that aren't drillable. Burrowed, sent east across a
/// Mountain range and then a lake that stand across its straight way, it drives round each underground, its centre on
/// no Mountain or Water tile, and gets there.
#[test]
fn underground_it_drives_round_a_mountain_and_a_lake() {
    let mut rows: Vec<String> = Vec::new();
    for y in 0..24 {
        let row: String = (0..40)
            .map(|x| match (x, y) {
                (14..=16, 4..=15) => 'M',
                (26..=28, 6..=19) => '~',
                _ => '.',
            })
            .collect();
        rows.push(row);
    }
    let map = rows.join("\n");
    let mut t = burrowed_on(&map, 300.0, 640.0, |b| b);
    let goal = Vec2::new(2300.0, 640.0);
    give(&mut t, order(&[id(1)], OrderKind::Move(Target::Point(goal))));
    let undrillable = |p: Vec2| {
        let (x, y) = ((p.x / 64.0) as usize, (p.y / 64.0) as usize);
        matches!(rows[y].as_bytes()[x], b'M' | b'~')
    };
    for _ in 0..2400 {
        t.step();
        let pos = object(&t, id(1)).pos;
        assert!(
            !undrillable(pos),
            "tick {}: at {pos}, on undrillable ground",
            t.sim().tick()
        );
        if pos.distance(goal) < 8.0 {
            break;
        }
    }
    let pos = object(&t, id(1)).pos;
    assert!(pos.distance(goal) < 8.0, "it got there: {pos}");
    assert_eq!(object(&t, id(1)).kind, BURROWED);
}
