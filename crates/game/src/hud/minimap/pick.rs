//! Picking a unit on the minimap for a targeted unit cast (`systems/controls/hud.md > Minimap > Using it`, Picking a
//! unit on the minimap): [`pick_unit`].

use bevy::math::Vec2;
use sc_sim::ObjectId;

use super::frame::MinimapFrame;
use super::raster::dot_texels;

/// How far past a dot's drawn edge a click still touches it, in texels (`systems/controls/hud.md > Minimap > Using
/// it`).
pub const PICK_SLACK_TEXELS: f32 = 1.0;

/// The unit a click at the ground point `ground` on the minimap of `frame` picks among `units` (each with the ground
/// point its dot is drawn at, `super::raster::dot_at`): of those whose dot the click touches, its drawn square
/// ([`dot_texels`]) and [`PICK_SLACK_TEXELS`] around it, and that `valid` takes as the target, the one nearest the
/// clicked point; ties go to the lower id. `None` when the click touches no valid unit's dot.
pub fn pick_unit(
    frame: &MinimapFrame,
    ground: Vec2,
    units: impl IntoIterator<Item = (ObjectId, Vec2)>,
    mut valid: impl FnMut(ObjectId) -> bool,
) -> Option<ObjectId> {
    let reach = dot_texels(frame) / 2.0 + PICK_SLACK_TEXELS;
    let click = frame.texel_at(ground);
    let mut touched: Vec<(f32, ObjectId)> = units
        .into_iter()
        .filter(|(_, at)| (frame.texel_at(*at) - click).abs().max_element() <= reach)
        .map(|(id, at)| (at.distance_squared(ground), id))
        .collect();
    touched.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    touched.into_iter().map(|(_, id)| id).find(|id| valid(*id))
}

#[cfg(test)]
mod tests {
    use bevy::math::Rect;

    use super::*;

    /// A 64 × 64 su map drawn 128 texels square: 2 texels a space unit.
    fn frame() -> MinimapFrame {
        MinimapFrame::in_box(Rect::new(0.0, 0.0, 128.0, 128.0), 1.0, Vec2::splat(64.0))
    }

    fn id(n: u32) -> ObjectId {
        ObjectId(n)
    }

    #[test]
    fn a_click_on_a_dot_or_its_slack_picks_it_and_one_past_it_none() {
        let frame = frame();
        let reach_su = (dot_texels(&frame) / 2.0 + PICK_SLACK_TEXELS) / 2.0;
        let unit = [(id(1), Vec2::new(20.0, 20.0))];
        assert_eq!(pick_unit(&frame, Vec2::new(20.0, 20.0), unit, |_| true), Some(id(1)));
        assert_eq!(
            pick_unit(&frame, Vec2::new(20.0 + reach_su - 0.01, 20.0), unit, |_| true),
            Some(id(1))
        );
        assert_eq!(
            pick_unit(&frame, Vec2::new(20.0, 20.0 + reach_su + 0.5), unit, |_| true),
            None
        );
    }

    #[test]
    fn in_a_clump_the_nearest_valid_unit_is_picked() {
        let frame = frame();
        let clump = [
            (id(3), Vec2::new(20.5, 20.0)),
            (id(1), Vec2::new(21.0, 20.0)),
            (id(2), Vec2::new(19.5, 20.0)),
        ];
        let click = Vec2::new(20.4, 20.0);
        assert_eq!(pick_unit(&frame, click, clump, |_| true), Some(id(3)));
        assert_eq!(pick_unit(&frame, click, clump, |n| n != id(3)), Some(id(1)));
        assert_eq!(pick_unit(&frame, click, clump, |_| false), None);
    }
}
