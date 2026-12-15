//! The shimmer of a unit in a Transport's delay (`factions/colonists/units/transporter.md > Transport`): while a unit
//! waits out its delay (`sc_sim::transport::in_delay`), a pale ring round its body pulses where it stands, seen by
//! every player who sees the unit. It is gone at the unit's arrival, or once its delay ends otherwise; the arrival
//! itself draws nothing.
//!
//! The shimmer of a Refract's cast (`systems/mechanics/refract.md > Rules`): the same ring round a unit that has just
//! refracted (`sc_sim::refract::left`), fading out over a short time ([`REFRACT_SHIMMER_TICKS`]), seen by every player
//! who sees the unit or is shown its refraction (`Sight::refracts`), then gone.
//!
//! Placeholder (not in the design: the art direction): a pale cyan ring, its brightness pulsing a few times a second;
//! at a Refract's cast, at its brightest, fading out.

use bevy::prelude::*;
use sc_sim::defs::OnSelfEffect;
use sc_sim::transport::in_delay;
use sc_sim::{Object, ObjectId, Sim, TICKS_PER_SECOND, refract, secs};

use super::locks::{body_center, reach};
use crate::coords::view_to_world;
use crate::fog::Sight;
use crate::shapes::ColorMesh;
use crate::tuning::ClientTuning;

/// The ring's gap outside the unit's silhouette and its width, su; its colour; its faintest and brightest alpha; and
/// its pulses a second (placeholders).
const GAP: f32 = 6.0;
const WIDTH: f32 = 2.0;
const TINT: Srgba = Srgba::rgb(0.7, 0.95, 1.0);
const DIM: f32 = 0.2;
const BRIGHT: f32 = 0.8;
const PULSES_PER_SECOND: f32 = 3.0;
/// The segments of the ring.
const SEGMENTS: usize = 32;
/// The ticks a Refract's cast shimmers, from its cast. Placeholder (not in the design: the shimmer's time).
pub const REFRACT_SHIMMER_TICKS: u32 = secs(0.5);

/// A unit's shimmer (module docs), view space.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shimmer {
    /// The unit in its delay, or that has just refracted.
    pub id: ObjectId,
    /// The middle of its body as drawn now, and the ring's radius round it.
    pub center: Vec2,
    pub radius: f32,
    /// The ring's alpha now, between its faintest and its brightest, by the sim's time.
    pub alpha: f32,
}

/// The shimmers to draw (module docs): one on each unit in a Transport's delay that `sight`'s player sees, and on each
/// that has just refracted that it sees or is shown the refraction of, at the render's `alpha` between the last two
/// ticks.
pub fn shimmers(sim: &Sim, sight: &Sight, alpha: f32, tuning: &ClientTuning) -> Vec<Shimmer> {
    let seconds = (sim.tick() as f32 + alpha) / TICKS_PER_SECOND as f32;
    let pulse = 0.5 + 0.5 * (seconds * PULSES_PER_SECOND * std::f32::consts::TAU).sin();
    (sim.objects())
        .filter_map(|o| {
            let alpha_now = if in_delay(o) && sight.sees(o) {
                DIM + (BRIGHT - DIM) * pulse
            } else {
                let since = refracted_since(o)?;
                if !(sight.sees(o) || sight.refracts(o)) {
                    return None;
                }
                BRIGHT * (1.0 - (since as f32 + alpha) / REFRACT_SHIMMER_TICKS as f32).max(0.0)
            };
            Some(Shimmer {
                id: o.id,
                center: body_center(sim, o, alpha, &tuning.look),
                radius: reach(o) + GAP,
                alpha: alpha_now,
            })
        })
        .collect()
}

/// The ticks since `o`'s Refract was cast, its cast's tick 0, while they are fewer than [`REFRACT_SHIMMER_TICKS`]:
/// the cast's time less the ticks left of it (`sc_sim::refract::left`, which the cast's tick took one off).
fn refracted_since(o: &Object) -> Option<u32> {
    let left = refract::left(o)?;
    let spells = o.kind.def().unit.as_ref().map_or(&[][..], |unit| unit.spells);
    let time = spells
        .iter()
        .find_map(|spell| spell.on_self(OnSelfEffect::Refract))?
        .time;
    let since = time.checked_sub(left)?.checked_sub(1)?;
    (since < REFRACT_SHIMMER_TICKS).then_some(since)
}

/// Draws `shimmer` (module docs).
pub(super) fn shimmer_shape(mesh: &mut ColorMesh, shimmer: &Shimmer, z: f32) {
    let center = view_to_world(shimmer.center);
    let (inner, outer) = (shimmer.radius - WIDTH / 2.0, shimmer.radius + WIDTH / 2.0);
    let along = |i: usize| Vec2::from_angle(i as f32 * std::f32::consts::TAU / SEGMENTS as f32);
    let color: Color = TINT.with_alpha(shimmer.alpha).into();
    for i in 0..SEGMENTS {
        let (a, b) = (along(i), along(i + 1));
        let corners = [
            center + a * inner,
            center + a * outer,
            center + b * outer,
            center + b * inner,
        ];
        mesh.quad(corners.map(|p| p.extend(z)), color);
    }
}
