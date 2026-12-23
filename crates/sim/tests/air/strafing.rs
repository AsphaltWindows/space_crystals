//! Strafing (`super`; `systems/controls/command_behaviors.md > AttackingObject`, GliderMovement exception;
//! `factions/cults/units/sparrow.md > Flight rules`, "Strafing").

use sc_sim::{Shape, math};

use super::*;

/// The Sparrow's turret: TurnAngle 45° (total), half of it each side of its facing (`systems/units.md >
/// TurretAttributes`).
const HALF_CONE: f32 = 22.5;

/// The gap, edge to edge, between objects `a` and `b`, the angle of `b`'s centre off `a`'s facing, degrees, and
/// whether any part of `b`'s Silhouette is within `a`'s turret's cone (`systems/controls/command_behaviors.md >
/// AttackingObject > Algorithm` 2): `a` over it, where every bearing meets it, or the bearings of its corners, which
/// reach round either way from its centre's, overlapping ±22.5° of `a`'s facing.
fn geometry(t: &TestSim, a: u32, b: u32) -> (f32, f32, bool) {
    let (a, b) = (
        t.sim().object(ObjectId(a)).unwrap(),
        t.sim().object(ObjectId(b)).unwrap(),
    );
    let shape = Shape::of(b);
    let bearing = math::vector_angle(b.pos - a.pos);
    let off = math::wrap_angle(bearing - a.facing).to_degrees();
    let reach: Vec<f32> = shape
        .corners()
        .map(|c| math::wrap_angle(math::vector_angle(c - a.pos) - bearing).to_degrees())
        .collect();
    let (lo, hi) = (
        off + reach.iter().copied().fold(0.0, f32::min),
        off + reach.iter().copied().fold(0.0, f32::max),
    );
    let in_cone = shape.distance_to(a.pos) == 0.0
        || [0.0, 360.0, -360.0]
            .iter()
            .any(|round| lo + round <= HALF_CONE && hi + round >= -HALF_CONE);
    (Shape::of(a).gap(&shape), off.abs(), in_cone)
}

/// Player 1's Sparrow (1), 880 su west of player 2's Hand of Heaven (2), which stands still (auto-targeting off) and
/// shrugs off the machine gun (armour 2), and which player 1's Militant (3) keeps in sight from 150 su south of it:
/// the Attack goes on for 80 s. The Sparrow makes pass after pass over it, each within a few su of its centre, and
/// fires only while a part of the target is within its turret's 45° cone (its centre behind it as it flies on over
/// it) and its Range of 3 grid units; between passes it flies
/// on until out of range, and it flies at MaxSpeed throughout, once it has reached it. Its Attack never ends. A shot
/// is fired in the tick before it hits: its Firing begins there, the arc and the Range checked as its Aiming ends, and
/// lasts a frame (`systems/combat.md > Firing`), so it is there that the target
/// is within the cone, even when the Sparrow passes over it before the hit lands.
///
/// The spotter keeps the target in player 1's sight, so that the passes alone are tested: from the start, 880 su off,
/// and through the loops, as an Attack whose target its owner no longer sees ends
/// (`systems/controls/command_behaviors.md > AttackingObject` 6). A loop back at full speed, 200 su
/// to the side, takes the Sparrow some 500 su from its target, and more from one this long: about its SightRange of 8
/// grid units (512 su). The next test has no spotter.
#[test]
fn an_attack_makes_pass_after_pass_over_a_stationary_target() {
    let mut t = quiet(
        flat(40, 40)
            .spawn(SPARROW, Some(P1), point(400.0, 1280.0))
            .spawn(ObjectKind::HandOfHeaven, Some(P2), point(1280.0, 1280.0))
            .spawn(ObjectKind::Militant, Some(P1), point(1280.0, 1430.0))
            .start(),
    );
    order(&mut t, 1, P1, &[1], OrderKind::Attack(ObjectId(2)));
    let mut seen = 0;
    // Each pass, its shots no more than 2 s apart: its first and last shot, its closest approach (until 2 s after its
    // last shot), and the widest gap since the pass before began.
    let mut passes: Vec<(Tick, Tick, f32, f32)> = Vec::new();
    let mut widest = 0.0_f32;
    let mut before = geometry(&t, 1, 2);
    for _ in 0..secs(80.0) {
        t.step();
        let tick = t.sim().tick();
        let (gap, off, in_cone) = before;
        before = geometry(&t, 1, 2);
        let distance = t.pos(1).distance(t.pos(2));
        widest = widest.max(before.0);
        if tick > 26 {
            assert!(near(speed(&t, 1), MAX_SPEED, 1e-3), "tick {tick}: {}", speed(&t, 1));
        }
        let shots = hits(&t);
        for &(at, attacker, target, _) in &shots[seen..] {
            assert_eq!((at, attacker, target), (tick, 1, 2));
            assert!(gap <= RANGE + 1e-3, "tick {}: fired from {gap} su", tick - 1);
            assert!(in_cone, "tick {}: fired, its centre {off}° off its facing", tick - 1);
            match passes.last_mut() {
                Some(pass) if tick - pass.1 <= secs(2.0) => pass.1 = tick,
                _ => {
                    passes.push((tick, tick, distance, widest));
                    widest = 0.0;
                }
            }
        }
        seen = shots.len();
        if let Some(pass) = passes.last_mut()
            && tick - pass.1 <= secs(2.0)
        {
            pass.2 = pass.2.min(distance);
        }
    }
    assert!(passes.len() >= 4, "{passes:?}");
    for (n, &(_, _, closest, widest)) in passes.iter().enumerate() {
        assert!(closest < 30.0, "pass {n} passed {closest} su off: {passes:?}");
        if n > 0 {
            assert!(
                widest > RANGE,
                "pass {n} came after a widest gap of {widest}: {passes:?}"
            );
        }
    }
    assert_eq!(current(&t, 1), Some(OrderKind::Attack(ObjectId(2))));
}

/// The Sparrow's SightRange, 8 grid units.
const SIGHT: f32 = 8.0 * 64.0;

/// `factions/cults/units/sparrow.md > Placeholder stats`
#[test]
fn a_lone_sparrow_makes_pass_after_pass_until_its_target_dies() {
    let target = Vec2::new(1312.0, 1312.0);
    let mut t = quiet(
        flat(40, 40)
            .faction(P2, Faction::Gdo)
            .spawn(SPARROW, Some(P1), point(900.0, 1312.0))
            .spawn(ObjectKind::Peacekeeper, Some(P2), SpawnAt::Point(target))
            .start(),
    );
    order(&mut t, 1, P1, &[1], OrderKind::Attack(ObjectId(2)));
    // Each pass, its shots no more than 2 s apart: its last shot, and the farthest the Sparrow got from the target
    // between the pass before and this one.
    let mut passes: Vec<(Tick, f32)> = Vec::new();
    let (mut seen, mut farthest) = (0, 0.0_f32);
    loop {
        t.step();
        let tick = t.sim().tick();
        farthest = farthest.max(t.pos(1).distance(target));
        let shots = hits(&t);
        for &(at, attacker, target, _) in &shots[seen..] {
            assert_eq!((at, attacker, target), (tick, 1, 2));
            match passes.last_mut() {
                Some(pass) if tick - pass.0 <= secs(2.0) => pass.0 = tick,
                _ => passes.push((tick, std::mem::take(&mut farthest))),
            }
        }
        seen = shots.len();
        if t.sim().object(ObjectId(2)).is_none() {
            break;
        }
        assert!(tick < secs(90.0), "the target lives on: {passes:?}");
        assert_eq!(
            current(&t, 1),
            Some(OrderKind::Attack(ObjectId(2))),
            "tick {tick}: {passes:?}"
        );
    }
    assert!(passes.len() >= 4, "{passes:?}");
    for &(_, farthest) in &passes[1..] {
        assert!(farthest < SIGHT, "a loop took it {farthest} su off: {passes:?}");
    }
    assert_eq!(current(&t, 1), None, "its target died");
}
