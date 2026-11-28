//! A falling passenger's parachute (`factions/cults/units/pilgrim.md > Carrying`: "each falls for **3 s** [...] as an
//! **air target**"; `sc_sim::paradrop`): the passenger is drawn above its landing spot at its fall's height
//! ([`super::flight::object_lift`]: `sc_sim::paradrop::height` of the flight's height), under a canopy.
//!
//! **Placeholder (not in the design: the look of a falling passenger, Q0001)**: a pale half-disc canopy over the unit's
//! box with two cords down to it, a child of the visual of every light infantry unit (what a Pilgrim carries), shown
//! only while the unit falls.

use bevy::prelude::*;
use sc_sim::defs::UnitBase;
use sc_sim::{ObjectId, ObjectKind, paradrop};

use crate::shapes::ColorMesh;
use crate::sim_driver::SimRes;

/// The canopy of the falling object `.0`: a child of its visual.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct Parachute(pub ObjectId);

/// How far over the unit's centre the canopy's flat edge is, and the canopy's radius, su.
const RISE: f32 = 26.0;
const RADIUS: f32 = 22.0;

/// Whether a `kind` unit can be dropped: light infantry, the Pilgrim's passengers (`CarrierDef::places`).
pub fn drops(kind: ObjectKind) -> bool {
    kind.def()
        .unit
        .as_ref()
        .is_some_and(|unit| unit.base == UnitBase::LightInfantry)
}

/// The canopy's mesh, drawn over the unit's body.
pub(super) fn mesh() -> Mesh {
    let mut mesh = ColorMesh::triangles();
    let canopy = Color::srgb(0.92, 0.92, 0.85);
    let cord = Color::srgb(0.35, 0.35, 0.3);
    let arc: Vec<Vec2> = (0..=10)
        .map(|i| {
            let a = std::f32::consts::PI * i as f32 / 10.0;
            Vec2::new(RADIUS * a.cos(), RISE + RADIUS * 0.7 * a.sin())
        })
        .collect();
    mesh.polygon(&arc, 0.01, canopy);
    for side in [-1.0, 1.0] {
        let top = Vec2::new(side * RADIUS, RISE);
        let tri = [Vec2::ZERO, top, top + Vec2::new(2.0, 0.0)];
        mesh.polygon(&tri, 0.005, cord);
    }
    mesh.into_mesh()
}

/// Shows each canopy while its unit falls.
pub(super) fn place_parachutes(sim: Res<SimRes>, mut canopies: Query<(&Parachute, &mut Visibility)>) {
    for (canopy, mut visibility) in &mut canopies {
        let falling = sim.object(canopy.0).is_some_and(paradrop::falling);
        visibility.set_if_neq(if falling {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
