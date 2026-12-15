//! Long Barrels (`factions/cults/structures/gunworks.md > Long Barrels`, `factions/cults/units/gunner.md`): the
//! Gunner's Range 1 grid unit longer, on the map and inside a Garrison, which fires its units' attacks as a Recruit
//! borrows the Militant's (`factions/cults/structures/garrison.md`).

use super::*;

/// Space units in a grid unit.
const GU: f32 = 64.0;
/// An infantry unit's half extent.
const HALF: f32 = 12.0;
/// Where the Gunner of [`hits_from_where_it_stands`] stands, facing east.
const SHOOTER_AT: Vec2 = Vec2::new(400.0, 1200.0);
/// The ticks a shooter has to land a hit.
const WITHIN: Tick = 600;
/// [`garrison_base`]'s Garrison (1): its footprint x 768..896, y 640..768, its door, B, in the middle of its west side.
const GARRISON: ObjectId = ObjectId(1);
const DOOR: Vec2 = Vec2::new(768.0, 704.0);
const EAST_EDGE: f32 = 896.0;

/// A Gunner of player 1's, with `techs` granted to them, and an enemy Recruit `gap` grid units from its centre to the
/// Recruit's edge, a Recruit of player 1's beside it spotting it: the Gunner is ordered to attack it. Whether a hit
/// lands within [`WITHIN`] ticks with the Gunner never having moved.
fn hits_from_where_it_stands(gap: f32, techs: &[Tech]) -> bool {
    let mut t = started(
        cults(&flat(40, 30))
            .spawn(ObjectKind::Storage, Some(P1), tile(2, 2))
            .spawn(ObjectKind::Storage, Some(P2), tile(36, 26)),
    );
    let shooter = spawn(&mut t, ObjectKind::Gunner, P1, SpawnAt::Point(SHOOTER_AT));
    for &tech in techs {
        t.grant_at(t.sim().tick() + 1, P1, tech);
    }
    run_for(&mut t, 1);
    let at = Vec2::new(SHOOTER_AT.x + HALF + gap * GU, SHOOTER_AT.y);
    let target = spawn(&mut t, RECRUIT, P2, SpawnAt::Point(at));
    spawn(&mut t, RECRUIT, P1, SpawnAt::Point(Vec2::new(at.x, at.y + 64.0)));
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[shooter], OrderKind::Attack(target), false);
    run_checked(&mut t, now);
    while hits_on(&t, target).is_empty() {
        if t.sim().tick() >= now + WITHIN || t.sim().object(shooter).expect("the Gunner").pos != SHOOTER_AT {
            return false;
        }
        step_checked(&mut t);
    }
    t.sim().object(shooter).expect("the Gunner").pos == SHOOTER_AT
}

/// A Gunner (Range 5) and an enemy 5 grid units off (from its centre to the enemy's edge): it fires from where it
/// stands. At 6 it has to close in, until Long Barrels; at 7 it does still.
#[test]
fn long_barrels_let_a_gunner_fire_6_grid_units_off_from_where_it_stands() {
    assert!(hits_from_where_it_stands(5.0, &[]), "5, before");
    assert!(!hits_from_where_it_stands(6.0, &[]), "6, before: it closes in");
    assert!(hits_from_where_it_stands(6.0, &[BARRELS]), "6, after");
    assert!(hits_from_where_it_stands(5.0, &[BARRELS]), "5, after");
    assert!(!hits_from_where_it_stands(7.0, &[BARRELS]), "7, after: it closes in");
}

/// Player 1's Garrison (1) on a 30 × 22 map with a Storage each in a corner (2, 3).
fn garrison_base() -> ScenarioBuilder {
    cults(&flat(30, 22))
        .spawn(ObjectKind::Garrison, Some(P1), tile(12, 10))
        .spawn(ObjectKind::Storage, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Storage, Some(P2), tile(26, 18))
}

/// A `shooter` kind of player 1's, with `techs` granted to them, inside their Garrison, and an enemy Recruit holding
/// position `gap` grid units east of its footprint, a Recruit of player 1's 2 grid units farther spotting it: the hits
/// on it over 200 ticks, as `(attacker, damage)`; the shooter's, its ids with them.
pub(super) fn garrison_hits(shooter: ObjectKind, gap: f32, techs: &[Tech]) -> (ObjectId, Vec<(ObjectId, f32)>) {
    let mut t = garrison_base().start();
    for &tech in techs {
        t.grant_at(1, P1, tech);
    }
    let unit = id(next_id(&t));
    t.spawn_unit_at(2, shooter, P1, DOOR - Vec2::new(60.0, 0.0));
    run_checked(&mut t, 2);
    t.at(3, P1, enter(&[unit], GARRISON));
    run_checked(&mut t, 3);
    while inside(&t, GARRISON).is_empty() {
        assert!(t.sim().tick() < 200, "{shooter:?} going in");
        step_checked(&mut t);
    }
    let now = t.sim().tick() + 1;
    let at = Vec2::new(EAST_EDGE + gap * GU + HALF, DOOR.y);
    let target = id(next_id(&t));
    t.spawn_unit_at(now, RECRUIT, P2, at);
    t.spawn_unit_at(now, RECRUIT, P1, at + Vec2::new(2.0 * GU, 0.0));
    t.order_at(now + 1, P2, &[target], OrderKind::Hold, false);
    t.order_at(now + 1, P1, &[id(target.0 + 1)], OrderKind::Hold, false);
    run_checked(&mut t, now + 1);
    run_for(&mut t, 200);
    assert_eq!(inside(&t, GARRISON), [unit], "{shooter:?} fires from inside");
    let hits = hits_on(&t, target)
        .into_iter()
        .filter(|&(attacker, _)| attacker == unit)
        .collect();
    (unit, hits)
}

/// A Gunner inside a Garrison reaches 1 grid unit farther than on the map: 6 before Long Barrels, 7 after, from the
/// footprint.
#[test]
fn a_gunner_inside_a_garrison_fires_7_grid_units_off_with_long_barrels() {
    let hits = |gap: f32, techs: &[Tech]| garrison_hits(ObjectKind::Gunner, gap, techs).1.len();
    assert!(hits(5.9, &[]) >= 1, "5.9 before");
    assert_eq!(hits(6.9, &[]), 0, "6.9 is out of reach before");
    assert!(hits(6.9, &[BARRELS]) >= 1, "6.9 after");
    assert_eq!(hits(7.1, &[BARRELS]), 0, "7.1 is out of reach after");
}
