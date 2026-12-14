//! Each research expansion queues each of its technologies, paid, and a cancel refunds it in full
//! (`factions/syndicate/overview.md > Research`, each building's `> Research > Costs`).

use super::*;

/// What each of `lab`'s technologies is, in the order of its panel.
fn techs_of(lab: ObjectKind) -> Vec<Tech> {
    use Tech::*;
    match lab {
        ObjectKind::OpticsLab => vec![
            LaserWeaponsL1,
            LaserWeaponsL2,
            LaserWeaponsL3,
            Refract,
            HighDensityBatteries,
            PrecisionCollimators,
        ],
        ObjectKind::ChemicalPlant => vec![
            ExplosiveWeaponsL1,
            ExplosiveWeaponsL2,
            ExplosiveWeaponsL3,
            PressurizedTanks,
            ConcussiveCharges,
        ],
        ObjectKind::Forge => vec![
            CombatSuitsL1,
            CombatSuitsL2,
            CombatSuitsL3,
            ArmoredChassisL1,
            ArmoredChassisL2,
            ArmoredChassisL3,
            HardenedFuselagesL1,
            HardenedFuselagesL2,
            HardenedFuselagesL3,
        ],
        ObjectKind::NullChamber => vec![Premonition, Urgency],
        ObjectKind::OrbitalCommand => vec![ReserveBoosters, WideFieldOptics],
        other => panic!("{other:?} researches nothing"),
    }
}

/// A technology's price in Space Crystals and Supplies: a level's by its level, every one-off's the same
/// (`factions/syndicate/structures/optics_lab.md > Research > Costs`, the other buildings' likewise).
fn price(tech: Tech) -> (u32, u32) {
    match tech.def().level {
        0 => (150, 2),
        1 => (100, 0),
        2 => (175, 2),
        _ => (250, 4),
    }
}

/// The technologies in `building`'s queue, in its order.
fn queue(t: &TestSim, building: ObjectId) -> Vec<Tech> {
    let o = t.sim().object(building).expect("the building");
    let production = o.production.as_ref().expect("a producer");
    (production.queue.iter())
        .map(|entry| entry.tech().expect("research"))
        .collect()
}

#[test]
fn each_lab_queues_each_of_its_technologies_paid_and_a_cancel_refunds_it() {
    let mut t = game(&everything(), 3);
    for lab_kind in LABS {
        let lab = of_kind(&t, lab_kind);
        for tech in techs_of(lab_kind) {
            if let Some(before) = tech.def().requires
                && !t.sim().player(P1).expect("in the game").techs.contains(&before)
            {
                grant(&mut t, before);
            }
            let (crystals, supplies) = price(tech);
            let (c, s) = bank(&t);
            assert_eq!(validate(&t, lab_kind, tech), Ok(()), "{lab_kind:?} {tech:?}");
            next(&mut t, research(lab, tech));
            assert_eq!(queue(&t, lab), vec![tech], "{lab_kind:?} {tech:?} queued");
            assert_eq!(bank(&t), (c - crystals, s - supplies), "{lab_kind:?} {tech:?} paid");
            next(
                &mut t,
                Command::Production {
                    objects: vec![lab],
                    command: ProductionCommand::CancelProduction,
                },
            );
            assert_eq!(queue(&t, lab), vec![], "{lab_kind:?} {tech:?} cancelled");
            assert_eq!(bank(&t), (c, s), "{lab_kind:?} {tech:?} refunded in full");
        }
    }
}

#[test]
fn a_technology_is_researched_at_its_own_lab_only() {
    let t = game(&everything(), 3);
    for lab_kind in LABS {
        for other in LABS.into_iter().filter(|&k| k != lab_kind) {
            for tech in techs_of(other) {
                assert!(validate(&t, lab_kind, tech).is_err(), "{tech:?} at {lab_kind:?}");
            }
        }
    }
}
