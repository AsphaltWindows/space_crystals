//! The trail (`factions/syndicate/units/shadebringer.md > Sludge (toggle)`, `> Trail rules`, `> Placeholder stats`). A
//! Shadebringer with a toggle on lays its trail's head every tick: behind its motion while it drives (its rear edge,
//! or its front when it reverses), where it stands while parked; the patches behind the head at most 24 su apart. The
//! trail is a chain of discs.

use std::collections::BTreeMap;

use super::*;

/// A patch's centre as a key, in 64ths of a su.
pub(super) fn key(at: Vec2) -> (i64, i64) {
    ((at.x * 64.0) as i64, (at.y * 64.0) as i64)
}

/// The patches on the ground now that unit `id` laid, by their centres ([`key`]), with their ends.
pub(super) fn ends(t: &TestSim, id: ObjectId) -> BTreeMap<(i64, i64), Tick> {
    laid_by(t, id).iter().map(|p| (key(p.centre), p.until)).collect()
}

/// A Shadebringer driving east from (320, 800) to (1700, 800) with its Sludge on from tick 2 lays its trail behind it
/// (`> Trail rules`): every tick it drives, its trail's head is at its rear edge (its centre less half its 104 su
/// length, along its facing) where the tick's move left it, a disc 64 su across lasting 10 s from that tick; the discs
/// behind the head stay where they were laid, each on the ground for 10 s from the tick it was last laid and gone in
/// the tick after, and the way from its first rear edge on is covered, with no gap. Driving, it is never in the sludge
/// it lays, and never slowed. Its tank drains each tick a grid unit's worth and as much again for each grid unit it
/// moved (`sc_sim::patches::drain`). Parked at its goal, it lays where it stands, at its centre, in its sludge, until
/// the tank is empty, and its trail is gone 10 s later.
#[test]
fn the_trail_is_laid_behind_a_driving_shadebringer_every_tick_64_su_wide_each_patch_lasting_10_s() {
    let mut t = started(field().spawn(SHADEBRINGER, Some(P1), point(320.0, 800.0)));
    let sb = id(1);
    let def = sc_sim::patches::toggle_def(SHADEBRINGER, PatchKind::Sludge).expect("its Sludge");
    t.at(2, P1, press(&[sb], sludge(true)));
    t.at(2, P1, order(&[sb], move_to(1700.0, 800.0)));
    run_until(&mut t, 1);
    let mut before = ends(&t, sb);
    let mut drained = 0_u32;
    let (mut first, mut off): (Option<Vec2>, Option<Tick>) = (None, None);
    while off.is_none_or(|off| t.sim().tick() < off + LIFE) {
        assert!(t.sim().tick() < 1500, "its tank empties");
        let head = tank(&t, sb).laid;
        t.step();
        let tick = t.sim().tick();
        let o = object(&t, sb);
        let now = ends(&t, sb);
        for (centre, until) in &before {
            match now.get(centre) {
                None => assert!(
                    tick == *until || head.is_some_and(|head| key(head) == *centre),
                    "{centre:?}: gone in its tick, or the head laid on"
                ),
                Some(&again) => assert!(again == *until || again == tick + LIFE, "{centre:?}: {again}"),
            }
        }
        if off.is_none() {
            let moved = o.mover.as_ref().map_or(Vec2::ZERO, |mover| mover.velocity);
            drained += sc_sim::patches::drain(def, moved.length());
            let laying = tank(&t, sb);
            assert_eq!(laying.used, drained.min(CAPACITY), "tick {tick}");
            assert_eq!(o.facing, 0.0, "east");
            let at = match moved == Vec2::ZERO {
                true => o.pos,
                false => o.pos - Vec2::new(HALF_LENGTH, 0.0),
            };
            assert_eq!(now.get(&key(at)), Some(&(tick + LIFE)), "tick {tick}: its head");
            assert!(laid_by(&t, sb).iter().all(|p| p.radius == RADIUS));
            let first = *first.get_or_insert(at);
            if tick < 2 + LIFE {
                for su in 0..=((at.x - first.x) as u32) {
                    let on_way = Vec2::new(first.x + su as f32, 800.0);
                    assert!(in_sludge(&t, on_way), "tick {tick}: {on_way} on its way");
                }
            }
            match moved == Vec2::ZERO {
                true => assert!(in_sludge(&t, o.pos), "tick {tick}: parked in it"),
                false => {
                    assert!(!in_sludge(&t, o.pos), "tick {tick}: its centre ahead of it");
                    assert_eq!(slow_until(&t, sb), None, "tick {tick}: never slowed driving");
                }
            }
            match laying.on {
                true => assert_eq!(laying.laid, Some(at), "tick {tick}"),
                false => off = Some(tick),
            }
        } else {
            assert!(
                now.keys().all(|centre| before.contains_key(centre)),
                "tick {tick}: off, nothing laid"
            );
        }
        before = now;
    }
    assert!(t.sim().patches().is_empty(), "all gone");
    assert_eq!(object(&t, sb).pos, Vec2::new(1700.0, 800.0), "parked at its goal");
}

/// Backing up (`systems/controls/commands.md > Reverse`), the Shadebringer lays its trail at its front, behind its
/// motion: ordered to reverse west, its Sludge switched on once it backs up, it lays its trail's head every tick at its
/// front edge, half its length ahead of its centre along its facing, which stays east, until tick 100, before it
/// arrives; it is never in the sludge it lays.
#[test]
fn backing_up_the_shadebringer_lays_its_trail_at_its_front() {
    let mut t = started(field().spawn(SHADEBRINGER, Some(P1), point(1200.0, 800.0)));
    let sb = id(1);
    t.at(2, P1, order(&[sb], OrderKind::Reverse(Vec2::new(700.0, 800.0))));
    t.at(20, P1, press(&[sb], sludge(true)));
    run_until(&mut t, 19);
    assert!(object(&t, sb).pos.x < 1200.0, "backing up");
    let mut fronts = 0;
    while t.sim().tick() < 100 {
        let before = ends(&t, sb);
        t.step();
        let o = object(&t, sb);
        let tick = t.sim().tick();
        assert_eq!(o.facing, 0.0, "tick {tick}: east, backing up west");
        assert!(o.pos.x < o.prev_pos.x, "tick {tick}: backing up");
        assert_eq!(slow_until(&t, sb), None, "tick {tick}");
        assert!(!in_sludge(&t, o.pos), "tick {tick}: its centre behind it");
        for patch in laid_by(&t, sb).iter().filter(|p| !before.contains_key(&key(p.centre))) {
            assert_eq!(
                patch.centre,
                o.pos + Vec2::new(HALF_LENGTH, 0.0),
                "tick {tick}: at its front"
            );
            fronts += 1;
        }
    }
    assert_eq!(fronts, 100 - 19, "a head each tick");
}
