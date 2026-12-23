//! The acquisition reach for tests (`systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`,
//! Acquisition reach): the sim's own radius (`orders::world::Acquisition`), so that a test places its units by it
//! rather than by a copy of its rule. (`tests/behaviours_soak.rs` keeps a computation of its own: its invariant
//! checks the sim against it.)

use glam::Vec2;

use crate::combat::weapon_of;
use crate::defs::ObjectKind;
use crate::elevation::Elevation;
use crate::orders::world::Acquisition;

/// The acquisition reach of a unit of `kind` (its type's weapon, unbuffed) on `source` against a target on `target`:
/// how far from its centre a target's edge may lie for its scans to take it, space units. Panics for a type without
/// an attack.
pub fn acquisition_reach_on(kind: ObjectKind, source: Elevation, target: Elevation) -> f32 {
    let attrs = weapon_of(kind).unwrap_or_else(|| panic!("a {kind:?} has no attack"));
    Acquisition::of(kind, attrs).radius(source, target)
}

/// [`acquisition_reach_on`] on level ground.
pub fn acquisition_reach(kind: ObjectKind) -> f32 {
    acquisition_reach_on(kind, Elevation::Level(0), Elevation::Level(0))
}

/// Where a unit of `kind` on level ground stands, seen from a target's edge at `edge` in the direction `dir`, for that
/// edge to lie `margin` su inside its acquisition reach (`margin` > 0: just inside) or outside it (`margin` < 0).
pub fn at_reach(kind: ObjectKind, edge: Vec2, dir: Vec2, margin: f32) -> Vec2 {
    edge + dir.normalize() * (acquisition_reach(kind) - margin)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Guard's reach is its sight part (SightRange 7 less 1 grid unit), beyond its Range 4; a Peacekeeper's is its
    /// sight part too, beyond its Range 3; from higher ground both parts gain the ElevationModifier.
    #[test]
    fn the_reach_is_the_sims() {
        assert_eq!(acquisition_reach(ObjectKind::Guard), 384.0);
        assert_eq!(acquisition_reach(ObjectKind::Peacekeeper), 384.0);
        let (high, low) = (Elevation::Level(1), Elevation::Level(0));
        assert_eq!(acquisition_reach_on(ObjectKind::Peacekeeper, high, low), 448.0);
        let at = at_reach(ObjectKind::Guard, Vec2::new(100.0, 50.0), Vec2::new(2.0, 0.0), 1.0);
        assert_eq!(at, Vec2::new(483.0, 50.0));
    }

    /// A Raptor's (Range 5, SightRange 7) and a Lancer's (Range 2, SightRange 6) reach is their sight part (the sight
    /// less 1 grid unit), the larger of it and the Range (`factions/gdo/units/raptor.md > AttackAttributes`), not a
    /// number listed for them.
    #[test]
    fn the_raptors_and_the_lancers_reach_follows_their_sight_beyond_the_range() {
        assert_eq!(acquisition_reach(ObjectKind::Raptor), 384.0);
        assert_eq!(acquisition_reach(ObjectKind::Lancer), 320.0);
    }
}
