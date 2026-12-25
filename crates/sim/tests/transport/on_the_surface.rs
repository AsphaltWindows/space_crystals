//! On the surface while it surfaces and while it burrows, for visibility and targeting, by
//! - `systems/units.md > UnitCollision > Underground Collision`,
//! - `factions/syndicate/units/subterranean_transport.md > Burrowing and surfacing work like vehicle deploy`,
//! - `systems/combat.md > ValidTarget`,
//! - `systems/mechanics/stealth_and_detection.md > Hidden`.

use sc_sim::combat::object_domain;
use sc_sim::defs::Domain;
use sc_sim::underground;

use super::burrowing::{FRAMES, burrow, give, surface};
use super::*;

const PEACEKEEPER: ObjectKind = ObjectKind::Peacekeeper;
const TWISTER: ObjectKind = ObjectKind::Twister;

/// Whether `attacker` has fired at `target` so far.
fn fired_at(t: &TestSim, attacker: ObjectId, target: ObjectId) -> bool {
    (t.events().iter()).any(
        |(_, e)| matches!(*e, SimEvent::Attacked { attacker: by, target: at, .. } if by == attacker && at == target),
    )
}

/// Player 1 plays the Syndicate and player 2 the GDO on a flat 80 × 24 map, with `spawns`, auto-targeting on; tick 1
/// run.
fn wide(spawns: &[(ObjectKind, PlayerId, SpawnAt)]) -> TestSim {
    let mut scenario = ScenarioBuilder::new(&flat(80, 24))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo);
    for &(kind, owner, at) in spawns {
        scenario = scenario.spawn(kind, Some(owner), at);
    }
    let mut t = scenario.start();
    t.run_until(1);
    t
}

/// Player 1's two burrowed Transports surface, one (1) beside player 2's Peacekeeper (3) and Twister (4), the other
/// (2) far from them. Before its first frame is done the near one is hidden from player 2 and no target; from that
/// frame until it is up player 2 sees it, its spot reserved on the same frames, it is targeted in the Ground domain,
/// an Attack of the Peacekeeper's on it is accepted and the Twister's, anti-air only, refused
/// (`Reject::CannotHit`), and the Peacekeeper acquires it, fires at it and hurts it before it is up; the Twister never
/// fires at it. Player 2 never sees the far one, out of its sight.
#[test]
fn surfacing_it_is_seen_where_the_enemy_sees_and_a_ground_target_from_its_first_frame() {
    let mut t = wide(&[
        (BURROWED, P1, point(600.0, 600.0)),
        (BURROWED, P1, point(2200.0, 600.0)),
        // Beside it, clear of the spot one length ahead that it surfaces onto.
        (PEACEKEEPER, P2, point(640.0, 720.0)),
        (TWISTER, P2, point(500.0, 720.0)),
    ]);
    let (near, far, pk, twister) = (id(1), id(2), id(3), id(4));
    let attack = |by: ObjectId| order(&[by], OrderKind::Attack(near));
    let seen = |t: &TestSim, n: ObjectId| t.sim().is_visible(P2, object(t, n));
    assert!(!seen(&t, near) && !seen(&t, far), "burrowed: hidden");
    assert!(gate(&t, P2, attack(pk)).is_err(), "burrowed: no target");
    let given = give(&mut t, order(&[near, far], surface()));
    assert!(!underground::reserves(object(&t, near)), "not before its first frame");
    assert!(!seen(&t, near), "hidden until its first frame is done");
    assert!(gate(&t, P2, attack(pk)).is_err(), "no target until then");
    t.step();
    let mut hurt = false;
    while object(&t, near).kind == BURROWED {
        let tick = t.sim().tick();
        hurt |= object(&t, near).hp < Some(MAX_HP);
        assert!(underground::reserves(object(&t, near)), "tick {tick}: reserved");
        assert!(seen(&t, near), "tick {tick}: seen while it surfaces");
        assert!(!seen(&t, far), "tick {tick}: out of player 2's sight");
        assert_eq!(object_domain(object(&t, near)), Domain::Ground, "tick {tick}");
        assert_eq!(
            gate(&t, P2, attack(pk)),
            Ok(()),
            "tick {tick}: a Ground attack's target"
        );
        assert_eq!(
            gate(&t, P2, attack(twister)),
            Err(Reject::CannotHit(near)),
            "tick {tick}: no anti-air target"
        );
        t.step();
    }
    assert_eq!(t.sim().tick(), given + FRAMES, "up after its frames");
    assert!(fired_at(&t, pk, near), "the Peacekeeper fired at it while it surfaced");
    assert!(hurt, "hurt before it is up");
    assert!(!fired_at(&t, twister, near), "the Twister never fires at it");
}

/// Player 1's Transport (1) burrows beside player 2's Peacekeeper (2): until its frames are done it is on the surface,
/// seen by player 2 and an Attack's target, and the Peacekeeper hurts it; from the frame it is underground it is
/// hidden and no target.
#[test]
fn burrowing_it_is_seen_and_a_target_until_it_is_underground() {
    let mut t = wide(&[
        (TRANSPORT, P1, point(600.0, 600.0)),
        (PEACEKEEPER, P2, point(600.0, 720.0)),
    ]);
    let (transport, pk) = (id(1), id(2));
    let attack = order(&[pk], OrderKind::Attack(transport));
    let given = give(&mut t, order(&[transport], burrow()));
    while object(&t, transport).kind == TRANSPORT {
        let tick = t.sim().tick();
        assert!(t.sim().is_visible(P2, object(&t, transport)), "tick {tick}: seen");
        assert_eq!(gate(&t, P2, attack.clone()), Ok(()), "tick {tick}: a target");
        t.step();
    }
    assert_eq!(t.sim().tick(), given + FRAMES, "underground after its frames");
    assert!(object(&t, transport).hp < Some(MAX_HP), "hurt while it burrowed");
    assert!(!t.sim().is_visible(P2, object(&t, transport)), "hidden underground");
    assert!(gate(&t, P2, attack).is_err(), "no target underground");
}
