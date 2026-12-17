//! The Shrine's Empowerment (W) needs its owner's Empowerment research and reaches Disciples and Prayer-mobiles
//! (`factions/cults/structures/shrine.md > Abilities`; `factions/cults/structures/temple.md > Research (one-offs)`,
//! `### Empowerment`); its Perseverance (Q) needs no research.

use super::*;

/// Where the Shrine sees, its centre.
const CENTRE: Vec2 = Vec2::new(448.0, 640.0);

/// Without the research the gate refuses W with `Reject::RequiresTech(Empowerment)` while it takes Q; a cast that
/// is scheduled anyway is refused as it applies, and costs nothing.
#[test]
fn w_is_refused_without_the_research_and_q_casts() {
    let (mut t, _) = manned_as(base(), &[RecruitKind::Plain; 8], true);
    charge(&mut t, 75);
    assert_eq!(
        validate(&t, cast(&[S1], W, CENTRE)),
        Err(Reject::RequiresTech(Tech::Empowerment))
    );
    assert_eq!(validate(&t, cast(&[S1], Q, CENTRE)), Ok(()));
    let now = t.sim().tick() + 1;
    t.at(now, P1, cast(&[S1], W, CENTRE));
    run_checked(&mut t, now);
    assert_eq!(casts(&t), [], "refused as it applies too");
    let now = t.sim().tick() + 1;
    t.at(now, P1, cast(&[S1], Q, CENTRE));
    run_checked(&mut t, now);
    assert_eq!(casts(&t).len(), 1);
    charge(&mut t, 50);
    t.grant_at(t.sim().tick() + 1, P1, Tech::Empowerment);
    run_for(&mut t, 1);
    assert_eq!(validate(&t, cast(&[S1], W, CENTRE)), Ok(()), "taken once researched");
}

/// After Fervor a Shrine fills to 250, not 200, at its Recruit-driven rate raised with its maximum
/// (`systems/mechanics/energy_and_effects.md > Energy pools`): 8 Recruits inside, 0.25 a second each before it (2 a
/// second) and 0.3125 after (2.5), exactly in units over a second.
#[test]
fn after_fervor_a_shrine_fills_to_250() {
    let (mut t, _) = manned(8);
    let a_second = |t: &mut TestSim| {
        let before = energy(t, S1);
        for _ in 0..sc_sim::TICKS_PER_SECOND {
            step_checked(t);
        }
        energy(t, S1) - before
    };
    assert_eq!(a_second(&mut t), 8 * ONE / 4, "0.25 a Recruit before it");
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, Tech::Fervor);
    run_checked(&mut t, tick);
    let max = |t: &TestSim| sc_sim::energy::max_of(t.sim().object(S1).unwrap()).unwrap();
    assert_eq!(max(&t), 250 * ONE);
    assert_eq!(a_second(&mut t), 8 * ONE * 5 / 16, "0.3125 a Recruit after it");
    let from = t.sim().tick();
    while energy(&t, S1) < 250 * ONE {
        assert!(t.sim().tick() < from + 3000, "filled to {}", energy(&t, S1) / ONE);
        step_checked(&mut t);
    }
    step_checked(&mut t);
    assert_eq!(energy(&t, S1), 250 * ONE, "stops at 250");
}

/// After the research W buffs a Disciple and a Prayer-mobile of the caster's in its circle, not another Shrine
/// there, nor an enemy Disciple.
#[test]
fn w_reaches_disciples_and_prayer_mobiles_and_never_a_shrine() {
    let (mut t, _) = manned(8);
    let disciple = spawn(&mut t, DISCIPLE, P1, Vec2::new(900.0, 640.0));
    let mobile = spawn(&mut t, ObjectKind::PrayerMobile, P1, Vec2::new(900.0, 700.0));
    let enemy = spawn(&mut t, DISCIPLE, P2, Vec2::new(900.0, 580.0));
    let other = spawn_structure(&mut t, SHRINE, P1, SpawnAt::Tile(TilePos::new(16, 12)));
    charge(&mut t, 50);
    let c = t.sim().tick() + 1;
    t.at(c, P1, cast(&[S1], W, AT));
    run_checked(&mut t, c);
    assert_eq!(casts(&t), [(c, S1, W, AT)]);
    assert_eq!(buffs(&t, disciple), buff(W, c + W_TICKS));
    assert_eq!(buffs(&t, mobile), buff(W, c + W_TICKS));
    assert_eq!(buffs(&t, other), []);
    assert_eq!(buffs(&t, enemy), []);
}
