//! A line's level 2 wants a finished Tier 2 Tunnel and its level 3 a Tier 3 one; Premonition wants a Tier 3 one
//! (`factions/syndicate/overview.md > Research`, `core/tech_and_research.md > Tech Prerequisites > Research
//! Prerequisites` and `core/tech_and_research.md > Counting Rule`).

use super::*;

/// A game with the Optics Lab and its Laser Weapons 1 done, [`T2`] at `tier`.
fn laser(tier: u8) -> TestSim {
    let mut t = game(&[ObjectKind::OpticsLab], tier);
    grant(&mut t, Tech::LaserWeaponsL1);
    t
}

#[test]
fn laser_weapons_2_wants_a_finished_tier_2_tunnel() {
    let mut t = laser(1);
    let refused = Err(Reject::RequiresTunnelTier(2));
    assert_eq!(
        validate(&t, ObjectKind::OpticsLab, Tech::LaserWeaponsL2),
        refused,
        "Tier 1 only"
    );
    upgrade_t2(&mut t, |t| {
        assert_eq!(
            validate(t, ObjectKind::OpticsLab, Tech::LaserWeaponsL2),
            refused,
            "upgrading"
        );
    });
    assert_eq!(tier(&t), 2);
    assert_eq!(
        validate(&t, ObjectKind::OpticsLab, Tech::LaserWeaponsL2),
        Ok(()),
        "Tier 2"
    );
    let lab = of_kind(&t, ObjectKind::OpticsLab);
    next(&mut t, research(lab, Tech::LaserWeaponsL2));
    t.run_until(t.sim().tick() + LEVEL_2_FRAMES + 16);
    assert_eq!(completed(&t), vec![(lab, Tech::LaserWeaponsL2)]);
}

#[test]
fn laser_weapons_2_is_queueable_with_a_tier_3_tunnel() {
    let t = laser(3);
    assert_eq!(validate(&t, ObjectKind::OpticsLab, Tech::LaserWeaponsL2), Ok(()));
}

#[test]
fn laser_weapons_3_wants_a_finished_tier_3_tunnel() {
    let mut t = laser(2);
    grant(&mut t, Tech::LaserWeaponsL2);
    let refused = Err(Reject::RequiresTunnelTier(3));
    assert_eq!(
        validate(&t, ObjectKind::OpticsLab, Tech::LaserWeaponsL3),
        refused,
        "Tier 2"
    );
    upgrade_t2(&mut t, |t| {
        assert_eq!(
            validate(t, ObjectKind::OpticsLab, Tech::LaserWeaponsL3),
            refused,
            "upgrading"
        );
    });
    assert_eq!(tier(&t), 3);
    assert_eq!(
        validate(&t, ObjectKind::OpticsLab, Tech::LaserWeaponsL3),
        Ok(()),
        "Tier 3"
    );
}

#[test]
fn an_armour_line_wants_the_same_tiers() {
    let mut t = game(&[ObjectKind::Forge], 1);
    grant(&mut t, Tech::CombatSuitsL1);
    let l2 = Tech::CombatSuitsL2;
    assert_eq!(
        validate(&t, ObjectKind::Forge, l2),
        Err(Reject::RequiresTunnelTier(2)),
        "Tier 1"
    );
    set_tier(&mut t, 2);
    assert_eq!(validate(&t, ObjectKind::Forge, l2), Ok(()), "Tier 2");
    grant(&mut t, l2);
    let l3 = Tech::CombatSuitsL3;
    assert_eq!(
        validate(&t, ObjectKind::Forge, l3),
        Err(Reject::RequiresTunnelTier(3)),
        "Tier 2"
    );
    set_tier(&mut t, 3);
    assert_eq!(validate(&t, ObjectKind::Forge, l3), Ok(()), "Tier 3");
}

#[test]
fn premonition_wants_a_tier_3_tunnel() {
    let mut t = game(&[ObjectKind::NullChamber], 2);
    let refused = Err(Reject::RequiresTunnelTier(3));
    assert_eq!(
        validate(&t, ObjectKind::NullChamber, Tech::Premonition),
        refused,
        "Tier 2"
    );
    set_tier(&mut t, 3);
    assert_eq!(
        validate(&t, ObjectKind::NullChamber, Tech::Premonition),
        Ok(()),
        "Tier 3"
    );
}

#[test]
fn losing_the_tunnel_after_level_2_is_queued_cancels_nothing() {
    let mut t = laser(2);
    let lab = of_kind(&t, ObjectKind::OpticsLab);
    next(&mut t, research(lab, Tech::LaserWeaponsL2));
    next(&mut t, Command::Debug(DebugCommand::Remove { id: T2 }));
    assert!(t.sim().object(T2).is_none(), "T2 gone");
    assert!(!t.sim().owns_tunnel_tier(P1, 2), "no Tier 2 Tunnel");
    t.run_until(t.sim().tick() + LEVEL_2_FRAMES + 16);
    assert_eq!(completed(&t), vec![(lab, Tech::LaserWeaponsL2)]);
}
