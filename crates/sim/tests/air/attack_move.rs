//! AttackMove (`super`): `systems/controls/command_behaviors.md > AttackMovingToLocation`, GliderMovement exception.

use super::*;

/// `systems/controls/command_behaviors.md > AttackMovingToLocation > Global Constant: AttackMoveLeashDistance`: 6 grid
/// units from the PathReference, here the straight way from the Sparrow's start to its destination, along y = 640.
const LEASH: f32 = 6.0 * 64.0;

/// Player 1's Sparrow (1), alone, attack-moves 1700 su east past player 2's idle Drone (2), 90 su south of its way:
/// the Sparrow takes the Drone and makes strafing passes over it, firing, until it is destroyed; it flies on to its
/// destination, where its AttackMove is over (some 96 s in: its reach is measured from its own centre,
/// `systems/combat.md > Range Measurement`), and from then on it is idle and circles the destination: within 15 s at
/// IdleSpeed on its idle circle, for good.
///
/// Its leash is measured on the Drone (`systems/controls/command_behaviors.md > AttackMovingToLocation`, GliderMovement
/// exception), which stays within it: flying on out of range and looping back at full speed on its 200-su turn radius,
/// the Sparrow swings more than the leash off its way, and keeps the Drone all the same. Each pass flies on until the
/// Drone's centre is out of range.
#[test]
fn on_an_attack_move_it_strafes_what_it_meets_and_circles_its_destination() {
    let destination = Vec2::new(2000.0, 640.0);
    let mut t = flat(40, 20)
        .faction(P2, Faction::Colonists)
        .spawn(SPARROW, Some(P1), point(300.0, 640.0))
        .spawn(ObjectKind::Drone, Some(P2), point(1100.0, 730.0))
        .start();
    order(&mut t, 1, P1, &[1], OrderKind::AttackMove(destination));
    let off_way = |p: Vec2| (p.y - destination.y).abs();
    let (mut strafed, mut let_go, mut farthest) = (0, 0, 0.0f32);
    while t.sim().tick() < 2 || current(&t, 1).is_some() {
        assert!(t.sim().tick() < secs(110.0), "still on its way at {}", t.pos(1));
        let (before, strafing) = (hits(&t).len(), t.mover(1).strafe.is_some());
        t.step();
        let alive = t.sim().object(ObjectId(2)).is_some();
        let shots = &hits(&t)[before..];
        assert!(
            shots
                .iter()
                .all(|&(_, attacker, target, _)| (attacker, target) == (1, 2)),
            "{shots:?}"
        );
        if !shots.is_empty() {
            // The killing shot's tick lets the Drone go.
            assert!(t.mover(1).strafe.is_some() || !alive, "it fires on a strafing pass");
            strafed += shots.len();
        }
        if t.mover(1).strafe.is_some() {
            farthest = farthest.max(off_way(t.pos(1)));
        }
        if strafing && t.mover(1).strafe.is_none() && alive {
            let_go += 1;
        }
    }
    assert!(strafed >= 12, "{strafed} hits");
    assert!(t.sim().object(ObjectId(2)).is_none(), "the Drone is destroyed");
    assert_eq!(let_go, 0, "it never lets the living Drone go");
    assert!(farthest > LEASH, "strafing at most {farthest} su off its way");
    assert_eq!(t.mover(1).orbit, Some(destination));
    t.run(secs(15.0));
    for _ in 0..secs(10.0) {
        t.step();
        assert!(
            near(t.pos(1).distance(destination), IDLE_RADIUS, 1.0),
            "{}",
            t.pos(1).distance(destination)
        );
        assert!(near(speed(&t, 1), IDLE_SPEED, 1e-3), "{}", speed(&t, 1));
        assert_eq!(current(&t, 1), None);
    }
}
