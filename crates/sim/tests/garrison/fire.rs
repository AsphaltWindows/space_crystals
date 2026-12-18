//! The occupants' fire (`factions/cults/structures/garrison.md`; `> Garrisoning > Range bonus`, `> Targets`): who fires
//! from inside and with what, and none while empty. Fired from its footprint (`combat::occupants`). The illusions'
//! part is `tests/mirage/`'s.
//!
//! The targets are player 2's Recruits holding position, harmless at a distance (a melee attack), each seen by a
//! "spotter" of player 1's 2 grid units beyond it (a Recruit holding position too), so that what the occupants fire at
//! is decided by their range, not by the Garrison's SightRange of 6 grid units.

use sc_sim::Augmentation;
use sc_sim::units::secs;

use super::*;

/// A unit `gap` grid units east of the Garrison's footprint (its east edge, x = 896), level with its middle.
fn east(gap: f32) -> Vec2 {
    Vec2::new(HI.x + gap * GU + HALF.x, DOOR.y)
}

/// A unit `gap` grid units south of the footprint (its south edge, y = 768), below its middle.
fn south(gap: f32) -> Vec2 {
    Vec2::new((LO.x + HI.x) / 2.0, HI.y + gap * GU + HALF.y)
}

/// A unit `gap` grid units north of the footprint (its north edge, y = 640), above its middle.
fn north(gap: f32) -> Vec2 {
    Vec2::new((LO.x + HI.x) / 2.0, LO.y - gap * GU - HALF.y)
}

/// A target at each of `at`, spawned at `tick` with no spawn scheduled before it: player 2's Recruit there, holding
/// position from the next tick, and its spotter, player 1's Recruit 2 grid units farther from the Garrison, holding
/// position too. Returns the targets.
pub(super) fn targets(t: &mut TestSim, tick: Tick, at: &[Vec2]) -> Vec<ObjectId> {
    let centre = (LO + HI) / 2.0;
    let first = next_id(t);
    let mut targets = Vec::new();
    for (i, &pos) in at.iter().enumerate() {
        let (target, spotter) = (id(first + 2 * i as u32), id(first + 2 * i as u32 + 1));
        t.spawn_unit_at(tick, RECRUIT, P2, pos);
        t.spawn_unit_at(tick, RECRUIT, P1, pos + (pos - centre).normalize() * 2.0 * GU);
        t.order_at(tick + 1, P2, &[target], OrderKind::Hold, false);
        t.order_at(tick + 1, P1, &[spotter], OrderKind::Hold, false);
        targets.push(target);
    }
    targets
}

/// The shots so far, as `(tick, attacker, target, from)`: a hit's or a TailDisjointed miss's path from where it left.
fn shots(t: &TestSim) -> Vec<(Tick, ObjectId, Option<ObjectId>, Vec2)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Attacked {
                attacker, target, from, ..
            } => Some((*tick, attacker, Some(target), from)),
            SimEvent::Missed {
                attacker, target, from, ..
            } => Some((*tick, attacker, target, from)),
            _ => None,
        })
        .collect()
}

/// The damage each hit on `id` took so far, as `(tick, attacker, damage)`.
fn hits_on(t: &TestSim, id: ObjectId) -> Vec<(Tick, ObjectId, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit {
                attacker,
                target,
                damage,
                ..
            } if target == id => Some((*tick, attacker, damage)),
            _ => None,
        })
        .collect()
}

fn died(t: &TestSim, id: ObjectId) -> bool {
    t.events()
        .iter()
        .any(|(_, e)| matches!(e, SimEvent::Died { id: dead, .. } if *dead == id))
}

/// A Garrison with 4 Militants fires 4 grid units off its footprint. The Militant's Range of 3 grid units with the
/// Garrison's bonus of 2 (`factions/cults/structures/garrison.md > Range bonus`), measured from the Garrison's centre
/// to the target's edge, which is 1 grid unit off the footprint: a target 3.9 grid units off the footprint (4.9 from
/// the centre, within 5) is hit, by the four, until it dies; one 4.1 off it (5.1), which player 1 sees, never. Every
/// shot leaves from the footprint's edge nearest its target, the east edge level with the first.
#[test]
fn a_garrison_with_four_militants_fires_within_5_grid_units_of_its_centre() {
    let mut t = base().start();
    let militants = fill(&mut t, &[MILITANT; 4]);
    let now = t.sim().tick() + 1;
    let [near, far] = targets(&mut t, now, &[east(3.9), south(4.1)])[..] else {
        unreachable!()
    };
    run_for(&mut t, 300);
    assert!(died(&t, near), "the near one is shot dead");
    let hits = hits_on(&t, near);
    assert!(hits.len() >= 10, "40 HP at 4 a hit: {hits:?}");
    assert!(
        hits.iter()
            .all(|&(_, attacker, damage)| militants.contains(&attacker) && damage == 4.0)
    );
    let shooters: std::collections::BTreeSet<ObjectId> = hits.iter().map(|&(_, attacker, _)| attacker).collect();
    assert_eq!(shooters.len(), 4, "the four fire: {shooters:?}");
    assert_eq!(hits_on(&t, far), [], "never in range");
    let far_o = t.sim().object(far).expect("alive");
    assert!(t.sim().is_visible(P1, far_o), "seen all the while");
    for (tick, attacker, target, from) in shots(&t) {
        assert_eq!(target, Some(near), "tick {tick}: {attacker:?}");
        assert_eq!(
            from,
            Vec2::new(HI.x, DOOR.y),
            "from the east edge, level with the target"
        );
    }
    assert_eq!(inside(&t, G1), militants, "they fire from inside");
}

/// A Militant inside reaches its Range plus 2 grid units from the Garrison's centre, to the target's edge: 5 grid
/// units, 320 su (`factions/cults/structures/garrison.md > Range bonus`). Targets a hair inside, 3.99 grid units off
/// the footprint (319.4 su from the centre, east), are hit; one a hair beyond, 4.01 off it (320.6, south), never.
#[test]
fn a_militant_inside_reaches_its_range_plus_2_from_the_centre_to_a_targets_edge() {
    let mut t = base().start();
    let [militant] = fill(&mut t, &[MILITANT])[..] else {
        unreachable!()
    };
    let now = t.sim().tick() + 1;
    let [near, far] = targets(&mut t, now, &[east(3.99), south(4.01)])[..] else {
        unreachable!()
    };
    run_for(&mut t, 240);
    let hits = hits_on(&t, near);
    assert!(!hits.is_empty(), "just inside: shot");
    assert!(hits.iter().all(|&(_, attacker, _)| attacker == militant));
    assert_eq!(hits_on(&t, far), [], "just beyond: never");
}

/// `factions/cults/structures/garrison.md > Garrisoning > Weapons`: a Recruit inside attacks with the Militant's
/// AttackAttributes, at the Militant's Range of 3 grid units with the Recruits' bonus of 1 (4 from the centre), and
/// augmentations don't change the borrowed attack: a Recruit with both augmentations deals the Militant's 4 a hit (its
/// own blow is 3), a shot every 16 ticks (Aim 4, Firing 4, Cooldown 2, Reload 6), on a target 2.9 grid units off the
/// footprint (3.9 from the centre), and never on one 3.1 off it. No longer a Disciple, which fires nothing
/// ([`disciples_inside_dont_fire_and_a_recruit_with_them_does`]).
#[test]
fn a_recruit_inside_fires_the_militants_attack_unchanged() {
    {
        let kind = RECRUIT;
        let mut t = base().start();
        let [unit] = column(&mut t, 1, &[kind], DOOR - Vec2::new(60.0, 0.0))[..] else {
            unreachable!()
        };
        let augmentation = Augmentation {
            constitution: true,
            metabolism: true,
        };
        t.debug_at(2, DebugCommand::SetAugmentation { id: unit, augmentation });
        t.at(3, P1, enter(&[unit], G1));
        while inside(&t, G1).is_empty() {
            assert!(t.sim().tick() < 200, "{kind:?} going in");
            step_checked(&mut t);
        }
        let augmented = t.sim().held_unit(unit).expect("inside").object.augmentation;
        assert_eq!(augmented, augmentation, "{kind:?}");
        let now = t.sim().tick() + 1;
        let [near, far] = targets(&mut t, now, &[east(2.9), south(3.1)])[..] else {
            unreachable!()
        };
        run_for(&mut t, 240);
        let hits = hits_on(&t, near);
        assert!(hits.len() >= 10, "{kind:?}: {hits:?}");
        assert!(
            hits.iter()
                .all(|&(_, attacker, damage)| attacker == unit && damage == 4.0),
            "{kind:?}: {hits:?}"
        );
        let gaps: Vec<Tick> = hits.windows(2).map(|w| w[1].0 - w[0].0).collect();
        assert!(
            gaps.iter().all(|&gap| gap == 16),
            "{kind:?}: a shot every 16 ticks: {gaps:?}"
        );
        assert_eq!(hits_on(&t, far), [], "{kind:?}: beyond the Militant's Range");
    }
}

/// `factions/cults/units/prayer_mobile.md > Placeholder stats`: Inspire speeds up whatever attack an infantry unit
/// fires, the Militant's that a Recruit borrows inside included. Player 1's Prayer-mobile (2) inspires the Recruit
/// beside it, holding position by the door, which then goes in, and fires at player 2's Storage (3), 1 grid unit east
/// of the footprint: a shot every 13 ticks while its buff lasts (the Militant's cycle of 16 ÷ 1.25, rounded,
/// `systems/combat.md > AttackSpeed`), and every 16 once it is over.
#[test]
fn an_inspired_recruit_inside_fires_the_militants_attack_faster_until_its_buff_ends() {
    let mut t = base()
        .spawn(
            ObjectKind::PrayerMobile,
            Some(P1),
            SpawnAt::Point(Vec2::new(640.0, 600.0)),
        )
        .spawn(ObjectKind::Storage, Some(P2), tile(15, 10))
        .start();
    let (pm, storage) = (id(2), id(3));
    let [unit] = column(&mut t, 1, &[RECRUIT], DOOR - Vec2::new(60.0, 0.0))[..] else {
        unreachable!()
    };
    t.order_at(2, P1, &[unit], OrderKind::Hold, false);
    let pool = |t: &TestSim| t.sim().object(pm).and_then(|o| o.energy).expect("a pool");
    while pool(&t) < 75 * sc_sim::energy::ONE {
        assert!(t.sim().tick() < 9600, "charging");
        t.step();
    }
    let cast = t.sim().tick() + 1;
    let at = t.sim().object(pm).expect("on the map").pos;
    let ability = sc_sim::AreaAbility::Inspire;
    t.at(
        cast,
        P1,
        Command::Cast {
            casters: vec![pm],
            ability,
            at,
        },
    );
    t.run_until(cast);
    let until = cast + secs(10.0);
    let buffs = |t: &TestSim| {
        t.sim()
            .object(unit)
            .map(|o| o.buffs.iter().map(|b| b.until).collect::<Vec<_>>())
    };
    assert_eq!(buffs(&t), Some(vec![until]), "inspired for 10 s");
    t.at(cast + 1, P1, enter(&[unit], G1));
    while inside(&t, G1).is_empty() {
        assert!(t.sim().tick() < cast + 120, "going in");
        step_checked(&mut t);
    }
    run_checked(&mut t, until + 240);
    let hits: Vec<Tick> = (hits_on(&t, storage).into_iter())
        .filter(|&(_, attacker, _)| attacker == unit)
        .map(|(tick, ..)| tick)
        .collect();
    let gaps = |from: Tick, to: Tick| -> Vec<Tick> {
        let within: Vec<Tick> = hits.iter().copied().filter(|tick| (from..to).contains(tick)).collect();
        within.windows(2).map(|w| w[1] - w[0]).collect()
    };
    let (inspired, plain) = (gaps(cast, until), gaps(until + 8, until + 240));
    assert!(
        inspired.len() >= 10 && inspired.iter().all(|&gap| gap == 13),
        "inspired: {hits:?}"
    );
    assert!(
        plain.len() >= 10 && plain.iter().all(|&gap| gap == 16),
        "after: {hits:?}"
    );
}

/// `factions/cults/structures/garrison.md > Garrisoning > Weapons`: Militants and Gunners use their own
/// AttackAttributes, the Gunner's TailDisjointed shot
/// (`factions/cults/units/gunner.md`: Range 5, MinRange 2), with the bonus (Range 7), measured from the Garrison's
/// centre (the footprint's edge is 1 grid unit off it), MinRange too: a target 5.9 grid units off the footprint (6.9
/// off the centre) is hit, 16 a shot, its shots leaving from the footprint's edge nearest it; one 0.9 off the footprint
/// (1.9 off the centre: too close) and one 6.1 off it (7.1: too far), both seen, never.
#[test]
fn a_gunner_inside_fires_its_own_shots_from_the_footprint() {
    let mut t = base().start();
    let [gunner] = fill(&mut t, &[GUNNER])[..] else {
        unreachable!()
    };
    let now = t.sim().tick() + 1;
    let [close, near, far] = targets(&mut t, now, &[north(0.9), east(5.9), south(6.1)])[..] else {
        unreachable!()
    };
    run_for(&mut t, 200);
    let hits = hits_on(&t, near);
    assert!(hits.len() >= 3 && died(&t, near), "40 HP at 16 a shot: {hits:?}");
    assert!(
        hits.iter()
            .all(|&(_, attacker, damage)| attacker == gunner && damage == 16.0)
    );
    assert_eq!((hits_on(&t, close), hits_on(&t, far)), (vec![], vec![]));
    for id in [close, far] {
        let o = t.sim().object(id).expect("alive");
        assert!(t.sim().is_visible(P1, o), "{id:?} seen");
    }
    for (tick, attacker, target, from) in shots(&t) {
        assert_eq!((attacker, target), (gunner, Some(near)), "tick {tick}");
        assert_eq!(from, Vec2::new(HI.x, DOOR.y), "tick {tick}: from the east edge");
    }
}

#[test]
fn an_empty_garrison_does_not_attack() {
    let mut t = base().start();
    let [near] = targets(&mut t, 1, &[east(1.0)])[..] else {
        unreachable!()
    };
    run_for(&mut t, 100);
    assert_eq!(shots(&t), []);
    let militant = id(next_id(&t));
    let now = t.sim().tick() + 1;
    t.spawn_unit_at(now, MILITANT, P1, DOOR - Vec2::new(60.0, 0.0));
    t.at(now + 1, P1, enter(&[militant], G1));
    while inside(&t, G1).is_empty() {
        assert!(t.sim().tick() < now + 100, "going in");
        step_checked(&mut t);
    }
    run_for(&mut t, 20);
    assert!(hits_on(&t, near).iter().any(|&(_, attacker, _)| attacker == militant));
}

/// Disciples don't fire from inside: put 2 Disciples in a Garrison near an enemy and the
/// Garrison doesn't fire; add a Recruit and it fires (the Militant's attack). Two Disciples go in, and an enemy 1 grid
/// unit off the footprint is never shot at; a Recruit joins them, and it alone fires at the enemy, 4 a hit. (The case
/// with illusions in place of the Disciples is `tests/mirage/`'s.)
#[test]
fn disciples_inside_dont_fire_and_a_recruit_with_them_does() {
    let mut t = base().start();
    let disciples = fill(&mut t, &[DISCIPLE, DISCIPLE]);
    let now = t.sim().tick() + 1;
    let [near] = targets(&mut t, now, &[east(1.0)])[..] else {
        unreachable!()
    };
    run_for(&mut t, 100);
    assert_eq!(shots(&t), [], "the Disciples don't fire");
    let recruit = id(next_id(&t));
    let now = t.sim().tick() + 1;
    t.spawn_unit_at(now, RECRUIT, P1, DOOR - Vec2::new(60.0, 0.0));
    t.at(now + 1, P1, enter(&[recruit], G1));
    while inside(&t, G1).len() < 3 {
        assert!(t.sim().tick() < now + 100, "going in");
        step_checked(&mut t);
    }
    run_for(&mut t, 40);
    let hits = hits_on(&t, near);
    assert!(!hits.is_empty(), "the Recruit fires");
    assert!(
        hits.iter()
            .all(|&(_, attacker, damage)| attacker == recruit && damage == 4.0),
        "the Recruit alone, the Militant's attack: {hits:?}"
    );
    assert!(shots(&t).iter().all(|s| !disciples.contains(&s.1)));
}

/// `factions/cults/structures/garrison.md > Garrisoning > Targets`
#[test]
fn each_unit_inside_picks_its_own_target() {
    let mut t = base().start();
    let pool = fill(&mut t, &[MILITANT, RECRUIT]);
    let (militant, recruit) = (pool[0], pool[1]);
    let now = t.sim().tick() + 1;
    let [first] = targets(&mut t, now, &[east(3.5)])[..] else {
        unreachable!()
    };
    run_for(&mut t, 30);
    let by = |t: &TestSim, unit: ObjectId| -> Vec<Option<ObjectId>> {
        let mut targets: Vec<Option<ObjectId>> = shots(t).iter().filter(|s| s.1 == unit).map(|s| s.2).collect();
        targets.dedup();
        targets
    };
    assert_eq!(by(&t, militant), [Some(first)]);
    assert_eq!(by(&t, recruit), []);
    let later = t.sim().tick() + 1;
    let [second] = targets(&mut t, later, &[south(2.5)])[..] else {
        unreachable!()
    };
    run_for(&mut t, 30);
    assert!(!died(&t, first), "40 HP at 4 every 8 ticks lasts 80 ticks");
    assert_eq!(by(&t, militant), [Some(first)], "it keeps its target");
    assert_eq!(by(&t, recruit), [Some(second)]);
}
