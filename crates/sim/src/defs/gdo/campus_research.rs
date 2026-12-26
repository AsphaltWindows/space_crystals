//! The GDO's research at the Career Campus (`factions/gdo/structures/career_campus.md > Research`): its three one-off
//! technologies for the GDO's personnel, data only, which the shared table holds (`defs/research.rs`,
//! `Ruleset::techs`). The Career Campus offers them (`StructureDef::research`); their effects are read through
//! `crate::tech_effects`.

use crate::defs::{Effect, Job, ObjectKind, Ratio, TechDef};
use crate::units::secs;

/// The price of each of the three in Space Crystals, Supplies and its time in frames
/// (`factions/gdo/structures/career_campus.md > Shield Training`, `> Mechanical Expertise`, `> Improved
/// Communications`).
const PRICE: (u32, u32, u32) = (150, 4, secs(60.0));

/// A one-off technology with `effects`, at [`PRICE`], behind no other technology or structure.
const fn one_off(name: &'static str, effects: &'static [Effect]) -> TechDef {
    TechDef {
        name,
        line: None,
        level: 0,
        cost: PRICE.0,
        supplies: PRICE.1,
        flux: 0,
        alloys: 0,
        essence: 0,
        frames: PRICE.2,
        requires: None,
        requires_structures: &[],
        requires_tunnel_tier: 0,
        effects,
    }
}

/// `> Shield Training`. Its unlock of the Peacekeeper's Riot Shield is the shield's own Tech gate
/// (`factions/gdo/units/peacekeeper.md > Riot Shield`), not an effect.
pub(crate) const SHIELD_TRAINING: TechDef = one_off("Shield Training", &[]);

/// `> Mechanical Expertise`'s placeholder ratio, of a job's time and of the repair price per HP.
const TWO_THIRDS: Ratio = Ratio::new(2, 3);

/// `> Mechanical Expertise`'s effects (also `systems/mechanics/hp_restoration.md > Archetype: Repair`,
/// `factions/gdo/units/twister.md > Mines`, `factions/gdo/units/drone_operator.md > Drone Stock`).
pub(crate) const MECHANICAL_EXPERTISE: TechDef = one_off(
    "Mechanical Expertise",
    &[
        Effect::Work {
            kinds: &[ObjectKind::FieldEngineer],
            job: Job::Build,
            time: TWO_THIRDS,
        },
        Effect::Work {
            kinds: &[ObjectKind::FieldEngineer],
            job: Job::Repair,
            time: TWO_THIRDS,
        },
        Effect::RepairPrice {
            kinds: &[ObjectKind::FieldEngineer],
            price: TWO_THIRDS,
        },
        Effect::Work {
            kinds: &[ObjectKind::Twister, ObjectKind::DroneOperator],
            job: Job::Purchase,
            time: TWO_THIRDS,
        },
    ],
);

/// `> Improved Communications`'s placeholder: the grid units it adds to each.
const FARTHER: f32 = 2.0;

/// `> Improved Communications`'s effects (also `factions/gdo/units/drone_operator.md > Research upgrades`).
pub(crate) const IMPROVED_COMMUNICATIONS: TechDef = one_off(
    "Improved Communications",
    &[
        Effect::Sight {
            kinds: &[ObjectKind::Raptor, ObjectKind::Twister, ObjectKind::OperatorDrone],
            gu: FARTHER,
        },
        Effect::Leash {
            kinds: &[ObjectKind::OperatorDrone],
            gu: FARTHER,
        },
    ],
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::Tech;

    /// `factions/gdo/structures/career_campus.md > Research`: three one-offs at the same price, behind nothing; Shield
    /// Training changes no stat. Each kind an effect names does its job (`Job::done_by`), and the Drone Operator gains
    /// no sight.
    #[test]
    fn the_campus_technologies_follow_the_design() {
        let techs = [
            Tech::ShieldTraining,
            Tech::MechanicalExpertise,
            Tech::ImprovedCommunications,
        ];
        for tech in techs {
            let def = tech.def();
            assert_eq!((def.line, def.level, def.requires), (None, 0, None), "{tech:?}");
            assert_eq!((def.cost, def.supplies, def.frames), (150, 4, 1920), "{tech:?}");
            assert!(def.requires_structures.is_empty(), "{tech:?}");
        }
        assert!(Tech::ShieldTraining.def().effects.is_empty());
        for effect in Tech::MechanicalExpertise.def().effects {
            if let Effect::Work { kinds, job, time } = *effect {
                assert_eq!(time, TWO_THIRDS);
                for &kind in kinds {
                    let unit = kind.def().unit.as_ref().expect("a unit");
                    assert!(job.done_by(unit), "{kind:?} does {job:?}");
                }
            }
        }
        let sight = Tech::ImprovedCommunications
            .def()
            .effects
            .iter()
            .find_map(|e| match *e {
                Effect::Sight { kinds, gu } => Some((kinds, gu)),
                _ => None,
            });
        let (kinds, gu) = sight.expect("a sight effect");
        assert_eq!(gu, 2.0);
        assert!(!kinds.contains(&ObjectKind::DroneOperator));
    }
}
