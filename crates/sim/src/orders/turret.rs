//! A unit's turret's behaviour in phase 5a (`systems/controls/behaviors.md > TurretBehavior`). It runs for every unit
//! with a turret (`combat::turret`), right after its base's behaviour ([`run`]), whatever that is: during a Move too
//! (`systems/controls/behaviors.md > BaseAutoTargeting > Not active during`). It never moves the unit or stops it.

use super::world::{Scan, Unit, View, World};
use crate::combat::{domain_allows, turret};
use crate::defs::{AttackAttrs, TurretAttrs};
use crate::ids::ObjectId;

/// One tick of the turret of `unit`, after its base's behaviour has set or left its LockedTarget
/// (`systems/controls/commands.md > TurretCommandState`).
/// - **When a lock ends** (`systems/controls/commands.md > TurretCommandState > When a lock ends`): its base engages
///   that very object (`AttackState::target`: its Attack's, AttackMove's CurrentTarget, the enemy its idle
///   auto-targeting acquired) until the engagement's own rules end it (out of sight, beyond the leash, destroyed); any
///   other LockedTarget, one its scan locked or one an order before left it, it keeps while it can fire at it
///   ([`fireable`]): a Move keeps the lock an earlier Attack set (firing on the move). A Stop clears it, and the turret
///   scans in that tick (`orders::run::start`).
/// - **A base backing off from its Attack's target** inside MinRange, `backs_off` (`orders::engage::backing_off_from`;
///   `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`), is still engaging it
///   (`systems/controls/commands.md > TurretCommandState > When a lock ends`), though it engages nothing meanwhile so
///   that phase 5e doesn't aim at the target (`orders::engage::too_close`, which locks it): the turret keeps that lock,
///   scanning for nothing else, and phase 5e fires on the target the moment the unit is clear of its MinRange.
/// - **With nothing locked it scans** (`systems/controls/behaviors.md > TurretAutonomousScanning`,
///   [`World::turret_pick`]) and locks what it finds. Nothing while auto-targeting is off
///   (`DebugCommand::SetAutoTargeting`).
/// - **While an Attack Ground engages a location**, nothing: the turret fires at the location, not a unit
///   (`systems/controls/command_behaviors.md > AttackingLocation`).
/// - **A unit that can't attack now** (its Riot Shield up, `Unit::weapons`) locks nothing.
pub(super) fn run(unit: &mut Unit, backs_off: Option<ObjectId>, world: &World) {
    let Some(turret) = unit.turret() else {
        return;
    };
    let Some(attack) = unit.attack.as_deref() else {
        return;
    };
    if attack.location.is_some() {
        return;
    }
    let (locked, engaged) = (attack.locked(), attack.target);
    let weapons = unit.weapons();
    if !weapons.armed() {
        unit.lock(None);
        return;
    }
    if let Some(id) = locked {
        // Each candidate by the weapon that would fire at it (`systems/mechanics/multiple_weapons.md > Rules`).
        let keeps = Some(id) == engaged
            || Some(id) == backs_off
            || world.get(id).is_some_and(|t| {
                (weapons.for_target(t.domain)).is_some_and(|attrs| fireable(unit, attrs, &turret, t, world))
            });
        if keeps {
            return;
        }
        unit.lock(None);
    }
    if let Some(target) = world.turret_pick(unit, &turret) {
        unit.lock(Some(target));
    }
}

/// Whether the turret `turret` of `unit`, attacking with `attrs`, can fire at `target` from where the unit stands
/// (`systems/controls/commands.md > TurretCommandState > When a lock ends`): its owner sees the target
/// (`systems/combat.md > ValidTarget` 2), which is another object, destructible, in a domain the attack can target
/// (`> ValidTarget` 1 and 3, of any owner: an Attack's target needn't be an enemy), within Range and beyond MinRange
/// ([`Scan::Weapon`]), and within the turret's arc (`combat::turret::in_arc`).
fn fireable(unit: &Unit, attrs: &AttackAttrs, turret: &TurretAttrs, target: &View, world: &World) -> bool {
    target.id != unit.id
        && target.destructible
        && domain_allows(attrs.target_domain, target.domain)
        && world.sees(unit.owner, target)
        && world.within(unit, attrs, Scan::Weapon, target)
        && turret::in_arc(turret, unit.facing, unit.pos, &target.shape)
}

#[cfg(test)]
mod tests;
