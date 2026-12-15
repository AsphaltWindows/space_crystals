//! Weapon Conversion — `factions/colonists/units/weapon_conversion.md`: the Sabre Legionnaire and the Rifle Legionnaire
//! are one unit in two forms, each converting into the other (`crate::toggle`). Both forms' defs carry the one
//! [`LEGIONNAIRE_CONVERSION`]; the Slinger's two forms carry [`SLINGER_CONVERSION`].

use crate::defs::ObjectKind;
use crate::defs::units::{Between, BetweenSpeed, FormAllows, MidSwitch, ModeToggleDef, ToggleCommand};
use crate::units::secs;

/// The Legionnaire's conversion, on both of its forms.
pub(crate) const LEGIONNAIRE_CONVERSION: ModeToggleDef = ModeToggleDef {
    forms: [ObjectKind::SabreLegionnaire, ObjectKind::RifleLegionnaire],
    ticks: secs(0.25), // `factions/colonists/units/weapon_conversion.md > Convert Command`
    mid_switch: MidSwitch::FinishThenBack,
    command: ToggleCommand::Flip,
    // `factions/colonists/units/weapon_conversion.md > Convert Command`,
    // `factions/colonists/units/weapon_conversion.md > Vulnerability`
    between: Between {
        speed: BetweenSpeed::Still,
        damage_factor: 1.0,
        engages: true,
    },
    at: [FormAllows::PLAIN; 2],
    keeps_reloads: false,
    gate: None,
};

/// The Slinger's conversion (`factions/colonists/units/weapon_conversion.md > Slinger (Missile ↔ Rifle)`): the
/// Legionnaire's rules on its two forms, each weapon keeping its own reload meanwhile.
pub(crate) const SLINGER_CONVERSION: ModeToggleDef = ModeToggleDef {
    forms: [ObjectKind::SlingerMissile, ObjectKind::SlingerRifle],
    keeps_reloads: true,
    ..LEGIONNAIRE_CONVERSION
};

/// The Legionnaire's conversion time, ticks, as its def gives it (`ModeToggleDef::ticks`): its name for the tests that
/// count the frames of a conversion.
pub const CONVERT_TICKS: u32 = LEGIONNAIRE_CONVERSION.ticks;
