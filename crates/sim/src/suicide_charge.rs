//! The suicide charge, `systems/mechanics/suicide_charge.md > Rules`: the Seeker's and the Sparrow's Last Resort
//! (`factions/cults/units/seeker.md > Last Resort (ability)`, `factions/cults/units/sparrow.md > Last Resort
//! (ability)`). A unit whose type has a [`SuicideChargeDef`] (`UnitDef::suicide_charge`) takes the order.
//!
//! - **The order** (`OrderKind::SuicideCharge`, `orders::suicide_charge`): as an Attack, it replaces the unit's orders
//!   (Shift queues it), every unit of the group that may take it takes it, and it goes by what its owner knows of the
//!   target. Its gate (`Sim::check_suicide_charge`) asks for an object the owner knows, a destructible one, not the
//!   unit itself, of the domain the charge reaches ([`reaches`]), and the def's technology (`Reject::RequiresTech`).
//! - **The approach**: the unit goes to its target until the gap between them, edge to edge, is within
//!   [`CONTACT_SU`] (`MoveGoal::Object`, following a target that moves). A target out of its owner's sight ends the
//!   order, the unit standing, unless the owner remembers it (a structure): then it walks to where it last saw it.
//! - **The detonation** (`Sim::step_charges`, right after phase 5d): a unit charging an object it [`touches`] where
//!   5d left them is destroyed, with a `SimEvent::Died`, and its blast ([`blast`]) lands in that tick's phase 5e
//!   through the area rule (`combat::area`), centred on the point of the target nearest to it (`Shape::nearest_to`),
//!   hitting everything of its blast's domain there, whoever owns it. A charger in stasis or disabled, or a target in
//!   stasis, waits.

use glam::Vec2;

use crate::combat::{Projectile, domain_allows};
use crate::defs::{Domain, MELEE_CONTACT_GU, ObjectKind, SuicideChargeDef};
use crate::object::Object;
use crate::shape::Shape;
use crate::units::{SU_PER_GU, Tick};

/// How far apart, edge to edge, a charging unit and its target count as touching, space units. Placeholder (not in the
/// design: the movement step may stop a unit a rounding error, or a ground unit a step, short of a building's wall):
/// the melee contact gap (`MELEE_CONTACT_GU`).
pub const CONTACT_SU: f32 = MELEE_CONTACT_GU * SU_PER_GU;

/// The suicide charge of `kind`'s type, if it has one.
pub fn def_of(kind: ObjectKind) -> Option<&'static SuicideChargeDef> {
    kind.def().unit.as_ref()?.suicide_charge.as_ref()
}

/// Whether the charge `def` reaches an object of domain `target`: as a single-target attack of its domain targets it
/// (`combat::domain_allows`), a structure standing on the ground.
pub fn reaches(def: &SuicideChargeDef, target: Domain) -> bool {
    domain_allows(def.targets, target)
}

/// Whether a unit of shape `unit` touches a target of shape `target` (module docs): within [`CONTACT_SU`], edge to
/// edge.
pub fn touches(unit: &Shape, target: &Shape) -> bool {
    unit.gap(target) <= CONTACT_SU
}

/// The blast of `o`'s charge `def` at `at`, in tick `tick` (module docs): it lands in that tick's phase 5e, of the
/// def's Damage over its AoERadius, in its blast's domain, whatever became of the unit.
pub(crate) fn blast(o: &Object, def: &SuicideChargeDef, at: Vec2, tick: Tick) -> Projectile {
    Projectile {
        shooter: o.id,
        owner: o.owner,
        target: None,
        from: at,
        to: at,
        lands_at: tick,
        damage: def.damage,
        radius: def.radius,
        domain: def.blast,
        homing: None,
        burst: None,
        blight: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::TargetDomain;

    #[test]
    fn the_seeker_charges_ground_objects_and_the_sparrow_air_units() {
        let seeker = def_of(ObjectKind::Seeker).expect("the Seeker's Last Resort");
        let sparrow = def_of(ObjectKind::Sparrow).expect("the Sparrow's Last Resort");
        assert!(reaches(seeker, Domain::Ground) && !reaches(seeker, Domain::Air));
        assert!(reaches(sparrow, Domain::Air) && !reaches(sparrow, Domain::Ground));
        assert_eq!((seeker.blast, sparrow.blast), (TargetDomain::Ground, TargetDomain::Air));
        assert!(def_of(ObjectKind::Gunner).is_none());
    }

    #[test]
    fn touching_allows_the_contact_gap() {
        let wall = Shape::rect(Vec2::ZERO, Vec2::splat(64.0));
        let at = |x: f32| Shape::rect(Vec2::new(x, 0.0), Vec2::splat(20.0));
        assert!(touches(&at(84.0), &wall));
        assert!(touches(&at(84.0 + CONTACT_SU), &wall));
        assert!(!touches(&at(85.0 + CONTACT_SU), &wall));
    }
}
