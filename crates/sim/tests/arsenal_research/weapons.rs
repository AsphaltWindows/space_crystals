//! A missile weapon following Missile Weapons (`factions/gdo/structures/arsenal.md > Research > Missile Weapons`,
//! `> Costs`: the Raptor's Damage 30 over its 24 su burst, +4 a level).

use super::*;

const RAPTOR: ObjectKind = ObjectKind::Raptor;
/// An unarmoured target (`factions/cults/units/recruit.md`): a hit's damage is the weapon's share over the Recruit's
/// area, a light infantry unit's of the burst's circle of π × 24² su² (`systems/combat.md > AoEDamage`).
const RECRUIT: ObjectKind = ObjectKind::Recruit;
const SHARE: f32 = sc_sim::combat::LIGHT_INFANTRY_AREA / (std::f32::consts::PI * 24.0 * 24.0);
const BASE_HIT: f32 = 30.0 * SHARE;
const LEVEL_1_HIT: f32 = 34.0 * SHARE;

/// The first raptor's spot, facing east, and its target's, in range in front of it; the second raptor's and its
/// target's further south.
const RAPTOR_AT: Vec2 = Vec2::new(1000.0, 1200.0);
const TARGET_AT: Vec2 = Vec2::new(1300.0, 1200.0);
const SECOND_AT: Vec2 = Vec2::new(1000.0, 1500.0);
const SECOND_TARGET_AT: Vec2 = Vec2::new(1300.0, 1500.0);

/// The damage of each hit on `target` so far.
fn hits_on(t: &TestSim, target: ObjectId) -> Vec<f32> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Hit {
                target: hit, damage, ..
            } if hit == target => Some(damage),
            _ => None,
        })
        .collect()
}

/// Spawns a unit of `kind` of `owner`'s at `at` in the next tick, and runs it: its id, the newest of its kind (the
/// ids of dead objects are not given again, so the highest id on the map need not be the next one).
fn spawn(t: &mut TestSim, kind: ObjectKind, owner: PlayerId, at: Vec2) -> ObjectId {
    let now = t.sim().tick() + 1;
    t.spawn_unit_at(now, kind, owner, at);
    run_checked(t, now);
    (t.sim().objects())
        .filter(|o| o.kind == kind && o.owner == Some(owner))
        .map(|o| o.id)
        .max()
        .expect("spawned")
}

/// Whether `hit` is `want` to a thousandth.
fn near(hit: f32, want: f32) -> bool {
    (hit - want).abs() < 1e-3
}

/// Spawns player 2's Recruit at `at` and orders `raptor` to attack it in the next tick; runs until the first hit on
/// it, within 300 ticks: its damage.
fn first_hit(t: &mut TestSim, raptor: ObjectId, at: Vec2) -> f32 {
    let target = spawn(t, RECRUIT, P2, at);
    let now = t.sim().tick() + 1;
    t.order_at(now, P1, &[raptor], sc_sim::OrderKind::Attack(target), false);
    run_checked(t, now);
    while hits_on(t, target).is_empty() {
        assert!(t.sim().tick() < now + 600, "{raptor:?} never hit {target:?}");
        step_checked(t);
    }
    hits_on(t, target)[0]
}

/// A Raptor hits a Recruit for 30 × 0.316 (9.49) before any research. Missile Weapons Level 1 completes in its 960
/// frames at full power, and from then on the same Raptor hits a Recruit for 34 × 0.316 (10.8)
/// (`core/tech_and_research.md > Research > Shared Rules`: a level applies at once to every unit it upgrades), and so
/// does a Raptor that appears after it.
#[test]
fn missile_weapons_1_raises_an_existing_raptors_hit_and_a_new_ones_from_30_to_34() {
    let (mut t, arsenal) = powered(0);
    let raptor = spawn(&mut t, RAPTOR, P1, RAPTOR_AT);
    assert!(near(first_hit(&mut t, raptor, TARGET_AT), BASE_HIT), "no research yet");
    // Let the first target die, so that no missile launched before the research is still in the air.
    run_for(&mut t, 400);

    assert_eq!(research_to_completion(&mut t, arsenal, MW1, L1_FRAMES), L1_FRAMES);
    assert_eq!(techs(&t), [MW1]);
    assert_eq!(bank(&t), (BANK - L1_PRICE, 0));
    assert!(
        near(first_hit(&mut t, raptor, TARGET_AT), LEVEL_1_HIT),
        "the Raptor made before it"
    );

    let second = spawn(&mut t, RAPTOR, P1, SECOND_AT);
    assert!(
        near(first_hit(&mut t, second, SECOND_TARGET_AT), LEVEL_1_HIT),
        "a Raptor made after it"
    );
}
