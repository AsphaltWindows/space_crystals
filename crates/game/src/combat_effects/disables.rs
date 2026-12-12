//! A Disable's looks (`systems/mechanics/disable.md > Rules`, **Shown**): a dashed violet tether from the caster to
//! its target while the Disable lasts, seen by a player who sees either end, and a violet ring crossed through on the
//! target, seen by whoever sees it. Both are **Placeholder (not in the design: the disable's look)**, distinct from
//! the stasis shell's cyan and from the beams.

use bevy::prelude::*;
use sc_sim::{Object, Sim};

use super::blasts::ring;
use super::locks::{body_center, reach};
use crate::coords::view_to_world;
use crate::fog::Sight;
use crate::shapes::ColorMesh;
use crate::tuning::ClientTuning;

const DISABLE_COLOR: Srgba = Srgba::rgb(0.75, 0.3, 1.0);
const TETHER_WIDTH: f32 = 2.5;
/// The length of a dash of the tether and of the gap after it, su.
const DASH: f32 = 10.0;
const GAP: f32 = 6.0;
const MARK_WIDTH: f32 = 2.5;
const MARK_GAP: f32 = 4.0;

/// A tether: its two ends (view space).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Tether {
    pub from: Vec2,
    pub to: Vec2,
}

/// A disabled look: the target's middle (view space) and how far its body reaches, su.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct DisabledMark {
    pub center: Vec2,
    pub radius: f32,
}

/// The tethers to draw: one from the caster to each disabled target, where `sight` sees either.
pub fn tethers(sim: &Sim, sight: &Sight, alpha: f32, tuning: &ClientTuning) -> Vec<Tether> {
    (sim.objects())
        .filter_map(|target| {
            let caster = sim.object(sim.disabled_of(target.id)?.caster)?;
            tether(sim, sight, alpha, tuning, caster, target)
        })
        .collect()
}

/// The tether from `caster` to its disabled `target`, if `sight` sees either.
pub fn tether(
    sim: &Sim,
    sight: &Sight,
    alpha: f32,
    tuning: &ClientTuning,
    caster: &Object,
    target: &Object,
) -> Option<Tether> {
    (sight.sees(target) || sight.sees(caster)).then(|| Tether {
        from: body_center(sim, caster, alpha, &tuning.look),
        to: body_center(sim, target, alpha, &tuning.look),
    })
}

/// The looks to draw: one on each disabled object `sight` sees.
pub fn disabled_marks(sim: &Sim, sight: &Sight, alpha: f32, tuning: &ClientTuning) -> Vec<DisabledMark> {
    (sim.objects())
        .filter(|o| sim.disabled_of(o.id).is_some())
        .filter_map(|o| disabled_mark(sim, sight, alpha, tuning, o))
        .collect()
}

/// The look on disabled `o`, if `sight` sees it.
pub fn disabled_mark(sim: &Sim, sight: &Sight, alpha: f32, tuning: &ClientTuning, o: &Object) -> Option<DisabledMark> {
    sight.sees(o).then(|| DisabledMark {
        center: body_center(sim, o, alpha, &tuning.look),
        radius: reach(o) + MARK_GAP,
    })
}

/// Draws `tether` as dashes.
pub(super) fn tether_shape(mesh: &mut ColorMesh, tether: Tether, z: f32) {
    let (a, b) = (view_to_world(tether.from), view_to_world(tether.to));
    let length = a.distance(b);
    let mut at = 0.0;
    while at < length {
        let end = (at + DASH).min(length);
        mesh.segment(
            a.lerp(b, at / length),
            a.lerp(b, end / length),
            TETHER_WIDTH,
            z,
            DISABLE_COLOR.with_alpha(0.9).into(),
        );
        at += DASH + GAP;
    }
}

/// Draws `mark`: a ring with a slash across it.
pub(super) fn disabled_shape(mesh: &mut ColorMesh, mark: DisabledMark, z: f32) {
    let c = view_to_world(mark.center);
    let color = DISABLE_COLOR.with_alpha(0.85);
    ring(mesh, c, mark.radius, MARK_WIDTH, color.into(), z);
    let d = Vec2::new(1.0, 1.0).normalize() * mark.radius;
    mesh.segment(c - d, c + d, MARK_WIDTH, z, color.into());
}
