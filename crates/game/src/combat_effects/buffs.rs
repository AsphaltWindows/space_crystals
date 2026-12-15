//! The marks of the buffs under way (`factions/cults/structures/shrine.md > Abilities`): beside the place of its HP
//! bar, right of it, a mark for each buff a unit has (`sc_sim::Object::buffs`), in its abilities' order, whether its
//! bars show or not. Perseverance's is a green cross, Empowerment's a violet one, the energy bar's
//! (`super::draw`); the Prayer-mobile's Inspire's a gold chevron pointing up, its Suppress's a red X, on every unit
//! Suppress took in, of any player; the Sonic Grenade's slow two pink upright bars, a pause
//! (`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`); the Null Chamber exit buff's a pale blue diamond, an eye's shape for its sight
//! range bonus (`sc_sim::network::services`); the sludge's slow a murky green chevron pointing down, Inspire's turned
//! over (`sc_sim::patches`), on every unit the sludge holds back, of any player; an Overcharge's a cross in the shield
//! bar's blue (`sc_sim::overcharge`). Every player who sees the unit sees them, as its bars: **Placeholder (not in the
//! design: who sees a buff, and its look)**.
//!
//! A poisoned object (`sc_sim::Object::blight`), a building too, shows a blight mark after its buffs' ([`BlightMark`]):
//! a blot in the blight's yellow-green (`crate::blight_view`), seen by every player who sees the object; its owner also
//! sees its timer, a short bar under the mark, as long as the seconds it has left over [`TIMER_FULL_SECONDS`], full
//! beyond (`systems/mechanics/blight.md > Poisoned`). Placeholder (not in the design: the mark's look, and the
//! timer's).

use bevy::prelude::*;
use sc_sim::buffs::BuffKind;
use sc_sim::{AreaAbility, Object, Sim, TICKS_PER_SECOND};

use super::hp_bar;
use crate::coords::view_to_world;
use crate::fog::Sight;
use crate::shapes::ColorMesh;
use crate::tuning::ClientTuning;

/// A mark's cross: its arms' half length and half width, its dark rim, and the gap between the bar's place and the
/// first mark, and between two marks, su (placeholders).
const ARM: f32 = 4.5;
const THICK: f32 = 1.6;
const RIM: f32 = 1.2;
const GAP: f32 = 4.0;
/// Perseverance's colour: a green brighter than the HP bar's.
const HEALTH_COLOR: Color = Color::srgb(0.45, 1.0, 0.50);
/// Empowerment's: the energy bar's violet.
const ENERGY_COLOR: Color = Color::srgb(0.72, 0.45, 1.0);
/// Inspire's gold and Suppress's red (placeholders).
const INSPIRE_COLOR: Color = Color::srgb(1.0, 0.80, 0.25);
const SUPPRESS_COLOR: Color = Color::srgb(1.0, 0.28, 0.22);
/// The Null Chamber exit buff's pale blue (a placeholder).
const NULL_CHAMBER_COLOR: Color = Color::srgb(0.45, 0.85, 1.0);
/// The sludge's slow's murky green, the trail's (a placeholder).
const SLUDGE_COLOR: Color = Color::srgb(0.55, 0.70, 0.22);
/// The Sonic Grenade's slow's pink, the burst's (`super::casts`; a placeholder).
const SONIC_COLOR: Color = Color::srgb(1.0, 0.35, 0.75);
const RIM_COLOR: Color = Color::srgb(0.05, 0.05, 0.05);

/// The seconds of blight a full timer bar shows, and its height, su (placeholders, module docs).
pub const TIMER_FULL_SECONDS: f32 = 20.0;
const TIMER_HEIGHT: f32 = 1.6;
/// The blot's corners.
const BLOT_SIDES: usize = 8;

/// A poisoned object's blight mark (module docs): centred on `center` (view space), after its buffs' marks; with its
/// timer, the seconds it has left (`sc_sim::blight::Poisoned::ticks`), for its owner alone.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BlightMark {
    pub center: Vec2,
    pub seconds: Option<f32>,
}

/// A buff's mark: centred on `center` (view space), of the buff `ability` (`sc_sim::buffs::Buff::ability`): an
/// ability's, or the Null Chamber's.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BuffMark {
    pub center: Vec2,
    pub ability: BuffKind,
}

/// The marks to draw: those of the buffs of each object `sight` sees, at its interpolated position (module docs), its
/// bar's place being where [`hp_bar`] puts it, as `tuning` sizes the bars.
pub fn buff_marks(sim: &Sim, sight: &Sight, alpha: f32, tuning: &ClientTuning) -> Vec<BuffMark> {
    let mut marks = Vec::new();
    for o in sim.objects().filter(|o| !o.buffs.is_empty() && sight.sees(o)) {
        // A unit's buffs are in their kinds' order, one of each (`sc_sim::buffs::Buff`).
        for (i, buff) in o.buffs.iter().enumerate() {
            marks.push(BuffMark {
                center: mark_center(sim, o, i, alpha, tuning),
                ability: buff.ability,
            });
        }
    }
    marks
}

/// The blight marks to draw (module docs): one for each poisoned object `sight` sees, after its buffs' marks, with its
/// timer for its owner, the player `sight` is for.
pub fn blight_marks(sim: &Sim, sight: &Sight, alpha: f32, tuning: &ClientTuning) -> Vec<BlightMark> {
    (sim.objects())
        .filter(|o| sight.sees(o))
        .filter_map(|o| {
            let timer = o.blight?;
            let own = o.owner == Some(sight.player());
            Some(BlightMark {
                center: mark_center(sim, o, o.buffs.len(), alpha, tuning),
                seconds: own.then(|| timer.ticks() / TICKS_PER_SECOND as f32),
            })
        })
        .collect()
}

/// The centre of `o`'s mark number `i` (view space): right of its HP bar's place, where [`hp_bar`] puts it as
/// `tuning` sizes the bars, at its interpolated position.
fn mark_center(sim: &Sim, o: &Object, i: usize, alpha: f32, tuning: &ClientTuning) -> Vec2 {
    let bar = hp_bar(sim.map(), o, alpha, (1.0, (None, None)), &tuning.look);
    let first = bar.center + Vec2::new(bar.width / 2.0 + GAP + ARM, 0.0);
    first + Vec2::new(i as f32 * (2.0 * ARM + GAP), 0.0)
}

/// Draws `mark` (module docs): the blot inside a dark rim, and under it, with its timer, the timer's bar on a dark
/// ground as wide as the blot.
pub(super) fn blight_shape(mesh: &mut ColorMesh, mark: BlightMark, z: f32) {
    let center = view_to_world(mark.center);
    for (grow, color) in [(RIM, RIM_COLOR), (0.0, crate::blight_view::BLIGHT)] {
        let points: Vec<Vec2> = (0..BLOT_SIDES)
            .map(|i| {
                let angle = (i as f32 + 0.5) * std::f32::consts::TAU / BLOT_SIDES as f32;
                center + (ARM * 0.8 + grow) * Vec2::from_angle(angle)
            })
            .collect();
        mesh.polygon(&points, z, color);
    }
    let Some(seconds) = mark.seconds else {
        return;
    };
    let top = center.y - ARM - RIM - 1.0;
    let span = (center.x - ARM, center.x + ARM);
    timer_bar(
        mesh,
        span,
        top,
        seconds / TIMER_FULL_SECONDS,
        crate::blight_view::BLIGHT,
        z,
    );
}

/// Draws a timer's bar on a dark ground (the blight mark's, the disabled look's): `share` of the way across `span`
/// (an x range, world space), hanging from `top`.
pub(super) fn timer_bar(mesh: &mut ColorMesh, (left, right): (f32, f32), top: f32, share: f32, color: Color, z: f32) {
    let ground = (Vec2::new(left, top - TIMER_HEIGHT), Vec2::new(right, top));
    mesh.rect(
        ground.0 - Vec2::splat(RIM / 2.0),
        ground.1 + Vec2::splat(RIM / 2.0),
        z,
        RIM_COLOR,
    );
    let end = Vec2::new(left + share.clamp(0.0, 1.0) * (right - left), top);
    mesh.rect(ground.0, end, z, color);
}

/// Draws `mark` in its buff's colour inside a dark rim: a cross, Inspire's chevron and Suppress's X,
/// the Null Chamber's diamond, the sludge's chevron pointing down.
pub(super) fn mark_shape(mesh: &mut ColorMesh, mark: BuffMark, z: f32) {
    let center = view_to_world(mark.center);
    let ability = match mark.ability {
        BuffKind::Area(ability) => ability,
        BuffKind::Sludge => {
            chevron(mesh, center, -1.0, SLUDGE_COLOR, z);
            return;
        }
        BuffKind::Overcharge => {
            cross(mesh, center, super::draw::SHIELD_FILL, z);
            return;
        }
        BuffKind::NullChamber => {
            let corners = [
                Vec2::new(0.0, ARM),
                Vec2::new(ARM, 0.0),
                Vec2::new(0.0, -ARM),
                Vec2::new(-ARM, 0.0),
            ]
            .map(|corner| center + corner);
            let sides = |from: usize| {
                [
                    (corners[from], corners[from + 1]),
                    (corners[from + 1], corners[(from + 2) % 4]),
                ]
            };
            strokes(mesh, sides(0), NULL_CHAMBER_COLOR, z);
            strokes(mesh, sides(2), NULL_CHAMBER_COLOR, z);
            return;
        }
    };
    match ability {
        // Scan gives no buff, so no mark: its sight is its owner's (`sc_sim::vision::scans`).
        AreaAbility::Scan => {}
        // The EMP Grenade gives no buff either: its burst disables (`sc_sim::grenades`).
        AreaAbility::EmpGrenade => {}
        AreaAbility::Perseverance => cross(mesh, center, HEALTH_COLOR, z),
        AreaAbility::Empowerment => cross(mesh, center, ENERGY_COLOR, z),
        AreaAbility::Inspire => chevron(mesh, center, 1.0, INSPIRE_COLOR, z),
        // Two upright bars, a pause: the slow.
        AreaAbility::SonicGrenade => {
            let bar = |x: f32| (center + Vec2::new(x, -ARM), center + Vec2::new(x, ARM));
            strokes(mesh, [bar(-ARM * 0.5), bar(ARM * 0.5)], SONIC_COLOR, z);
        }
        AreaAbility::Suppress => {
            let corners = [
                Vec2::new(-ARM, -ARM),
                Vec2::new(ARM, ARM),
                Vec2::new(-ARM, ARM),
                Vec2::new(ARM, -ARM),
            ];
            let strokes_of = [(corners[0], corners[1]), (corners[2], corners[3])];
            strokes(
                mesh,
                strokes_of.map(|(a, b)| (center + a, center + b)),
                SUPPRESS_COLOR,
                z,
            );
        }
    }
}

/// A chevron round `center` (Bevy world space) in `color` inside a dark rim, pointing up the screen (Bevy world space:
/// +y) for an `up` of 1, down for -1: two arms from its tip.
fn chevron(mesh: &mut ColorMesh, center: Vec2, up: f32, color: Color, z: f32) {
    let tip = center + Vec2::new(0.0, ARM * 0.7 * up);
    let arms = [Vec2::new(-ARM, -ARM * 0.5 * up), Vec2::new(ARM, -ARM * 0.5 * up)];
    strokes(mesh, arms.map(|arm| (tip, center + arm)), color, z);
}

/// A cross round `center` (Bevy world space) in `color` inside a dark rim.
fn cross(mesh: &mut ColorMesh, center: Vec2, color: Color, z: f32) {
    for (grow, color) in [(RIM, RIM_COLOR), (0.0, color)] {
        for half in [Vec2::new(ARM, THICK), Vec2::new(THICK, ARM)] {
            let half = half + Vec2::splat(grow);
            mesh.rect(center - half, center + half, z, color);
        }
    }
}

/// The strokes `lines` (Bevy world space), each as thick as a cross's arm, in `color` inside a dark rim.
fn strokes(mesh: &mut ColorMesh, lines: [(Vec2, Vec2); 2], color: Color, z: f32) {
    for (grow, color) in [(RIM, RIM_COLOR), (0.0, color)] {
        for (a, b) in lines {
            let along = (b - a).normalize_or_zero() * grow;
            mesh.segment(a - along, b + along, 2.0 * (THICK + grow), z, color);
        }
    }
}
