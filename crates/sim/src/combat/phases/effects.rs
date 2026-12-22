//! What an attack sequence does as its Firing ends (`super::end`; `systems/combat.md > Firing`): a single-target hit
//! ([`fire`]), a TailDisjointed strike at the spot locked ([`strike`]) or a projectile's launch ([`launch`]), a
//! DoublyDisjointed one's to the spot locked, a HeadDisjointed one's at its target.

use glam::Vec2;

use super::super::area::{self, Blast};
use super::super::damage::{Hit, directional_multiplier};
use super::super::projectiles::Projectile;
use super::super::ramp::Holding;
use super::super::targeting::{TargetView, Targets};
use super::{Shooter, Volley};
use crate::defs::TargetType;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::units::gu;

/// `systems/combat.md > Firing`: the attack's effect takes place, at the end of the phase (a placeholder reading:
/// the design says only "during" it; TailDisjointed attacks apply theirs at its end). A FullyConnected attack can't
/// miss (`systems/combat.md > FullyConnected`): it lands on the target wherever the target is now. A
/// HeadDisjointed attack launches its projectile instead ([`launch`]).
pub(super) fn fire(
    shooter: &Shooter,
    t: &TargetView,
    holding: &mut Holding,
    hits: &mut Vec<Hit>,
    events: &mut Vec<SimEvent>,
) {
    hit(shooter, t, holding, hits);
    events.push(SimEvent::Attacked {
        attacker: shooter.id,
        target: t.id,
        from: shooter.muzzle(t.pos),
        to: t.pos,
    });
}

/// The single-target hit of `shooter`'s attack on `t` (`systems/combat.md > SingleTargetDamage`): its damage
/// ([`Shooter::damage`], by distance for an attack with a falloff, across its distance to `t` as it lands) against
/// `t`'s PointArmor, from the side the shooter stands on (`systems/units.md > UnitBase > DirectionalArmor`), where its
/// shot leaves from (`Shooter::muzzle`). A damage ramp counts the hit and adds its steps to that damage, before armour
/// (`super::super::ramp`).
fn hit(shooter: &Shooter, t: &TargetView, holding: &mut Holding, hits: &mut Vec<Hit>) {
    let directional = if t.directional_armor {
        directional_multiplier(t.facing, shooter.muzzle(t.pos) - t.pos)
    } else {
        1.0
    };
    hits.push(Hit::single(
        shooter.id,
        t.id,
        holding.damage(shooter.attrs.ramp, t.id, shooter.damage(t)),
        t.pre_armor,
        t.point_armor,
        directional,
    ));
}

/// `systems/combat.md > TailDisjointed`: lands at `at`, the location locked at the end of Aiming (where the object aimed at, `target`,
/// stood then, or the location aimed at). Nothing asks whether
/// the shooter's owner sees what is there.
/// - **A single-target attack** (the Gunner's) hits the object at the spot ([`at_the_spot`]) with its single-target
///   hit: an `Attacked` on it, its path drawn to the spot. With nothing there it misses (`systems/combat.md >
///   CanMiss`), its damage lost: a `Missed`, drawn to the spot as well.
/// - **An area attack** (no kind has one yet: the GDO's Artillery Rig, `factions/gdo/units/artillery_rig.md >
///   AttackAttributes`) blasts the spot, as a projectile that lands does (`super::area`: everything in the circle,
///   whoever owns it). So does a FullyConnected one at the end of its Firing, round its attacker
///   (`super::Shooter::bursts`: the operator's drone's explosion).
pub(super) fn strike(
    shooter: &Shooter,
    at: Vec2,
    target: Option<ObjectId>,
    targets: &Targets,
    holding: &mut Holding,
    hits: &mut Vec<Hit>,
    events: &mut Vec<SimEvent>,
) {
    if let TargetType::AoE { radius, .. } = shooter.attrs.target_type {
        // In the target's domain, for an attack whose blast takes it (`area::blast_domain`).
        let aimed = target.and_then(|id| targets.get(id)).map(|t| t.domain);
        let blast = Blast {
            attacker: shooter.id,
            at,
            radius: gu(radius),
            damage: shooter.attrs.damage,
            domain: area::blast_domain(shooter.attrs, aimed),
        };
        events.push(SimEvent::Blast {
            at,
            radius: blast.radius,
            attacker: Some(shooter.id),
        });
        area::strike(&blast, targets, hits);
        return;
    }
    let (from, to) = (shooter.muzzle(at), at);
    match at_the_spot(shooter, at, target, targets) {
        Some(t) => {
            hit(shooter, t, holding, hits);
            events.push(SimEvent::Attacked {
                attacker: shooter.id,
                target: t.id,
                from,
                to,
            });
        }
        None => events.push(SimEvent::Missed {
            attacker: shooter.id,
            target,
            from,
            to,
        }),
    }
}

/// What a single-target TailDisjointed shot at the spot `at` strikes ([`strike`]): an object that covers the point and
/// that the attack can target at all (`systems/combat.md > ValidTarget` 3: its TargetDomain allows it; not the shooter
/// itself), a structure too (a Gunner may be ordered to attack one), whoever owns it, the shooter's owner's own
/// included; of several, the one it was aimed at, `target`, while it covers the spot (`Targets::at_the_spot`). None: it
/// misses.
pub(super) fn at_the_spot<'t>(
    shooter: &Shooter,
    at: Vec2,
    target: Option<ObjectId>,
    targets: &'t Targets,
) -> Option<&'t TargetView> {
    targets.at_the_spot(at, target, |t| shooter.can_target(t))
}

/// `systems/combat.md > DoublyDisjointed`: runs from the shooter's centre (`Shooter::muzzle`) to `at`, the location locked.
/// `target`: the object it was aimed at, if any, as the phase's snapshot has it, whose domain the
/// Rocketman's missile keeps (`area::blast_domain`). A HeadDisjointed attack's shot (`systems/combat.md >
/// HeadDisjointed`) leaves for `at`, its target's centre, and homes in on `target`
/// (`super::super::projectiles::Homing`).
pub(super) fn launch(
    shooter: &Shooter,
    at: Vec2,
    target: Option<&TargetView>,
    volley: &mut Volley,
    events: &mut Vec<SimEvent>,
) {
    let mut projectile = Projectile::launch(
        shooter.id,
        shooter.owner,
        shooter.attrs,
        shooter.muzzle(at),
        at,
        target,
        volley.tick,
    );
    // Its payload, loaded now (`crate::blight`): a later switch doesn't reach it.
    projectile.blight = shooter.blight;
    events.push(projectile.launched());
    volley.launched.push(projectile);
}
