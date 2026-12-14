//! The Sonic Grenade's looks: its burst's flash (`super::casts`) and its slow's mark (`super::buffs`).

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use sc_sim::buffs::BuffKind;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{AreaAbility, Faction, ObjectKind, PlayerId, SU_PER_GU, SpawnAt};

use super::buffs::{BuffMark, mark_shape};
use super::casts::{CastFlash, cast_shape, shows_cast};
use crate::coords::{drawn_at_height, view_to_world};
use crate::fog::Sight;
use crate::shapes::ColorMesh;
use crate::tuning::ClientTuning;
use crate::viewer_events::Sighting;

const P1: PlayerId = PlayerId(1);
const NEAR: Vec2 = Vec2::new(800.0, 800.0);
const FAR: Vec2 = Vec2::new(2800.0, 1800.0);

/// The positions of `mesh`'s vertices.
fn positions(mesh: ColorMesh) -> Vec<[f32; 3]> {
    match mesh.into_mesh().attribute(Mesh::ATTRIBUTE_POSITION).cloned() {
        Some(VertexAttributeValues::Float32x3(points)) => points,
        _ => Vec::new(),
    }
}

/// A thrown cast's burst shows, at its point and the ability's radius, to a viewer who sees the tile it burst on, and
/// to none who doesn't.
#[test]
fn a_grenade_burst_flashes_at_its_point_where_the_viewer_sees() {
    assert!(CastFlash::shown_for(AreaAbility::SonicGrenade));
    let mut t = ScenarioBuilder::new(&vec![".".repeat(48); 32].join("\n"))
        .faction(P1, Faction::Syndicate)
        .spawn(ObjectKind::Grenadier, Some(P1), SpawnAt::Point(NEAR))
        .start();
    t.run_until(10);
    let (sim, tuning) = (t.sim(), ClientTuning::BUILTIN);
    let sight = Sight::new(sim, P1, true);
    let burst = |at| CastFlash {
        tick: sim.tick(),
        ability: AreaAbility::SonicGrenade,
        at,
        facing: 0.0,
        seen: Sighting::at(at),
    };
    assert!(shows_cast(sim, &sight, &burst(NEAR), &tuning), "seen");
    assert!(!shows_cast(sim, &sight, &burst(FAR), &tuning), "fogged");
    let mut mesh = ColorMesh::triangles();
    cast_shape(&mut mesh, sim.map(), &burst(NEAR), 0.5, 0.0);
    let radius = AreaAbility::SonicGrenade.def().radius * SU_PER_GU;
    let center = view_to_world(drawn_at_height(NEAR, 0.0));
    let reach = (positions(mesh).iter())
        .map(|p| Vec2::new(p[0], p[1]).distance(center))
        .fold(0.0_f32, f32::max);
    assert!((reach - radius).abs() <= 4.0, "reach {reach} of radius {radius}");
}

/// The slow's mark is drawn, and unlike each other area ability's.
#[test]
fn the_sonic_slow_has_a_mark_of_its_own() {
    let drawn = |ability| {
        let mut mesh = ColorMesh::triangles();
        let mark = BuffMark {
            center: Vec2::ZERO,
            ability: BuffKind::Area(ability),
        };
        mark_shape(&mut mesh, mark, 0.0);
        positions(mesh)
    };
    let sonic = drawn(AreaAbility::SonicGrenade);
    assert!(!sonic.is_empty(), "drawn");
    for other in [
        AreaAbility::HealthRegeneration,
        AreaAbility::EnergyRegeneration,
        AreaAbility::Inspire,
        AreaAbility::Suppress,
    ] {
        assert_ne!(sonic, drawn(other), "{other:?}");
    }
}
