//! The ammo of the units that carry it (`systems/controls/hud.md > Ammo display`), shown to their owner alone: the
//! InfoPanel's ammo line ([`ammo_line`]) and, while several objects are selected, a row of pips under each portrait
//! ([`spawn_pips`], from [`portrait_ammo`]). Placeholder (not in the design: the art pass): the pips' look, which is
//! the pips on the unit's (`crate::combat_effects`), and the payloads' names ([`payload_name`]).

use bevy::prelude::*;
use sc_sim::{Object, ObjectKind, PlayerId, Sim};

use super::selection_panel::PortraitCell;

/// A round left's pip: the amber of the pips on the unit; a spent round's is the dark frame alone.
const PIP_FILL: Color = Color::srgb(1.0, 0.68, 0.15);
const PIP_FRAME: Color = Color::srgb(0.05, 0.05, 0.05);
/// A pip's side as a share of its square's.
const PIP_SIDE: f32 = 0.11;

/// The rounds `o` has left and the most it carries, if it is a unit with ammo that `viewer` owns.
pub fn ammo_of(o: &Object, viewer: PlayerId) -> Option<(u32, u32)> {
    if o.owner != Some(viewer) {
        return None;
    }
    let def = sc_sim::aircraft::def_of(o.kind)?;
    Some((o.aircraft?.ammo.min(def.max), def.max))
}

/// What a unit of `kind` drops or fires, for its ammo line. Placeholder (not in the design: no name is given): by kind.
fn payload_name(kind: ObjectKind) -> &'static str {
    match kind {
        ObjectKind::Specter => "Bomb",
        _ => "Missiles",
    }
}

/// The ammo line: `Bomb: 1/1`, or `Unarmed` once none is left.
pub fn ammo_line(kind: ObjectKind, (left, max): (u32, u32)) -> String {
    match left {
        0 => "Unarmed".to_string(),
        _ => format!("{}: {left}/{max}", payload_name(kind)),
    }
}

/// The ammo of each portrait cell, in its order, as `viewer` may read it.
pub fn portrait_ammo(cells: &[PortraitCell], sim: &Sim, viewer: PlayerId) -> Vec<Option<(u32, u32)>> {
    cells
        .iter()
        .map(|cell| match cell {
            PortraitCell::Object { id, .. } => sim.object(*id).and_then(|o| ammo_of(o, viewer)),
            PortraitCell::More { .. } => None,
        })
        .collect()
}

/// A row of pips under a square of `side` px, one for each round: the first `left` filled.
pub(super) fn spawn_pips(commands: &mut Commands, cell: Entity, (left, max): (u32, u32), side: f32) {
    let row = commands
        .spawn((
            Node {
                column_gap: px(side * 0.04),
                ..default()
            },
            ChildOf(cell),
        ))
        .id();
    for pip in 0..max {
        let fill = if pip < left { PIP_FILL } else { PIP_FRAME };
        commands.spawn((
            Node {
                width: px(side * PIP_SIDE),
                height: px(side * PIP_SIDE),
                border: UiRect::all(px(1.0)),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(PIP_FRAME),
            ChildOf(row),
        ));
    }
}

#[cfg(test)]
mod tests;
