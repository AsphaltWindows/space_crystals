//! The Slinger (Rifle) — `factions/colonists/units/slinger_rifle.md`: the Slinger's form with the Legionnaire (Rifle)'s
//! weapon, which no building trains: a Slinger (Missile) converts to it
//! (`factions/colonists/units/weapon_conversion.md > Slinger (Missile ↔ Rifle)`).

use super::rifle_legionnaire::RIFLE_WEAPON;
use super::slinger_missile::{SLINGER_DEF, SLINGER_UNIT};
use crate::defs::units::UnitDef;
use crate::defs::{ObjectDef, ObjectKind};

/// `factions/colonists/units/slinger_rifle.md`: the Slinger (Missile)'s physical profile with the Legionnaire (Rifle)'s
/// weapon.
pub(crate) const SLINGER_RIFLE: ObjectDef = ObjectDef {
    kind: ObjectKind::SlingerRifle,
    name: "Slinger (Rifle)",
    unit: Some(UnitDef {
        attack: Some(RIFLE_WEAPON),
        ..SLINGER_UNIT
    }),
    ..SLINGER_DEF
};
