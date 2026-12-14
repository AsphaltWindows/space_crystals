//! Gun Tuning's amounts (`factions/cults/structures/gunworks.md > Gun Tuning`, `factions/cults/units/{militant,
//! gunner,seeker,sparrow,hand_of_heaven}.md > Upgrades`): a unit's Damage on a 0-armour target, before and after
//! Level 1.

use super::barrels::garrison_hits;
use super::*;

/// The Damage of `kind`'s attack as its def has it.
fn base_damage(kind: ObjectKind) -> f32 {
    kind.def()
        .unit
        .as_ref()
        .and_then(|u| u.attack.as_ref())
        .expect("armed")
        .damage
}

/// Player 2's `attacker` kind, with `techs` granted to them, is ordered to attack player 1's Recruit (0 armour) 300 su
/// east of it, holding position: the damage of its first hit.
fn first_hit(attacker: ObjectKind, techs: &[Tech]) -> f32 {
    let mut t = started(base());
    for &tech in techs {
        t.grant_at(t.sim().tick() + 1, P2, tech);
    }
    let target = spawn(&mut t, RECRUIT, P1, SpawnAt::Point(Vec2::new(1000.0, 1000.0)));
    let shooter = spawn(&mut t, attacker, P2, SpawnAt::Point(Vec2::new(700.0, 1000.0)));
    let now = t.sim().tick() + 1;
    t.order_at(now, P2, &[shooter], OrderKind::Attack(target), false);
    run_checked(&mut t, now);
    while hits_on(&t, target).is_empty() {
        assert!(t.sim().tick() < now + 400, "{attacker:?} never hit");
        step_checked(&mut t);
    }
    hits_on(&t, target)[0].1
}

/// After Level 1 a Militant hits for 5 (4 before), a Gunner for its base Damage plus 2, a Seeker and a Sparrow for
/// theirs plus 1, and a Hand of Heaven for what it did.
#[test]
fn level_1_raises_each_units_hit_by_its_amount() {
    use ObjectKind::{Gunner, HandOfHeaven, Militant, Seeker, Sparrow};
    assert_eq!(first_hit(Militant, &[]), 4.0);
    assert_eq!(first_hit(Militant, &[GT1]), 5.0);
    for (kind, amount) in [(Gunner, 2.0), (Seeker, 1.0), (Sparrow, 1.0)] {
        let base = base_damage(kind);
        assert_eq!(first_hit(kind, &[]), base, "{kind:?} before");
        assert_eq!(first_hit(kind, &[GT1]), base + amount, "{kind:?} after");
    }
    // Its damage falls off with the range, so it is compared with itself.
    assert_eq!(
        first_hit(HandOfHeaven, &[]),
        first_hit(HandOfHeaven, &[GT1]),
        "the Hand of Heaven's, unchanged"
    );
}

/// A Recruit inside a Garrison fires the Militant's attack raised by its owner's levels: 4 a hit before Level 1, 5 after
/// (`factions/cults/structures/garrison.md > Garrisoning > Weapons`), its own blow unchanged.
#[test]
fn a_recruit_firing_from_a_garrison_hits_for_5_after_level_1() {
    let (_, before) = garrison_hits(RECRUIT, 3.5, &[]);
    assert!(before.len() >= 5, "{before:?}");
    assert!(before.iter().all(|&(_, damage)| damage == 4.0), "{before:?}");
    let (_, after) = garrison_hits(RECRUIT, 3.5, &[GT1]);
    assert!(after.len() >= 5, "{after:?}");
    assert!(after.iter().all(|&(_, damage)| damage == 5.0), "{after:?}");
}
