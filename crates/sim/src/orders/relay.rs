//! The Relay order's behaviour (`OrderKind::Relay`, `crate::relay`):
//! `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`, "The Batteries are **locked in**:
//! they do nothing else". The unit stands and engages nothing, its weapon held (`orders::run::update`), until another
//! order replaces this one or its chain breaks, which the relay step right before phase 5e sees to, ending the order
//! (`crate::relay::step`).

use super::world::Unit;

/// One tick of a relaying unit: it engages nothing, and the order never completes by itself.
pub(super) fn run(unit: &mut Unit) -> bool {
    unit.engage(None);
    false
}
