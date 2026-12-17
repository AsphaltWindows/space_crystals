//! Turning the structure about to be placed (`core/entities.md > Structure Instance`, "FlipHorizontal",
//! "FlipVertical"). `core/map_editor.md` gives the editor no keys for it, so the Place and Layout tools
//! take those of the game's placement ghost (`factions/gdo/structures/deployment_center.md >
//! ObjectInterfaceState[DeploymentCenter] > AwaitingPlacement`). The flips are as seen on the map,
//! whatever the turn already is. On a map only structures turn; units and map resources are placed as they are. An
//! Arena setup's units turn too, by their facing ([`Turn::apply_facing`]; `crate::editor::arena::moving`).

use std::f32::consts::FRAC_PI_2;

use sc_sim::{BuildingOrientation, Category, ObjectKind, Rotation};
use serde::{Deserialize, Serialize};

use crate::input::{EditorInput, InputAction};

/// A quarter turn or a flip of the structure being placed.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Turn {
    /// R: a quarter turn clockwise.
    Clockwise,
    /// Shift+R: a quarter turn counter-clockwise.
    CounterClockwise,
    /// F: mirrored left and right.
    FlipHorizontal,
    /// Shift+F: mirrored top and bottom.
    FlipVertical,
}

impl Turn {
    pub const ALL: [Turn; 4] = [
        Turn::Clockwise,
        Turn::CounterClockwise,
        Turn::FlipHorizontal,
        Turn::FlipVertical,
    ];

    /// The turn of a placement key ([`InputAction::is_placement`]): R, Shift+R, F and Shift+F while a structure is
    /// being placed, in the editor and in the game's AwaitingPlacement alike (`crate::command_ui`). `None` for every
    /// other action.
    pub fn of_action(action: InputAction) -> Option<Turn> {
        use EditorInput as E;
        match action {
            InputAction::Editor(E::RotateClockwise) => Some(Turn::Clockwise),
            InputAction::Editor(E::RotateCounterClockwise) => Some(Turn::CounterClockwise),
            InputAction::Editor(E::FlipHorizontal) => Some(Turn::FlipHorizontal),
            InputAction::Editor(E::FlipVertical) => Some(Turn::FlipVertical),
            _ => None,
        }
    }

    /// The button's label, with its key.
    pub fn label(self) -> &'static str {
        match self {
            Turn::Clockwise => "Turn R",
            Turn::CounterClockwise => "Back Shift+R",
            Turn::FlipHorizontal => "Flip F",
            Turn::FlipVertical => "Flip Shift+F",
        }
    }

    /// `orientation` turned this way. A building is flipped in its own frame first, then rotated clockwise
    /// (`sc_sim::Orientation::of_building`), so a turn adds to its rotation, and a flip as seen mirrors its rotation
    /// too: mirroring after a turn by `a` is mirroring before a turn by `-a`.
    pub fn apply(self, orientation: BuildingOrientation) -> BuildingOrientation {
        let quarters = quarters(orientation.rotation);
        let mut turned = orientation;
        match self {
            Turn::Clockwise => turned.rotation = rotation(quarters + 1),
            Turn::CounterClockwise => turned.rotation = rotation(quarters + 3),
            Turn::FlipHorizontal => {
                turned.rotation = rotation(4 - quarters);
                turned.flip_h = !turned.flip_h;
            }
            Turn::FlipVertical => {
                turned.rotation = rotation(4 - quarters);
                turned.flip_v = !turned.flip_v;
            }
        }
        turned
    }

    /// A unit's `facing` (`sc_sim::ArenaObject::facing`: east turned clockwise by quarter turns) turned this way: a
    /// quarter turn, or mirrored as seen, as a flip mirrors a structure.
    pub fn apply_facing(self, facing: Rotation) -> Rotation {
        let quarters = quarters(facing);
        rotation(match self {
            Turn::Clockwise => quarters + 1,
            Turn::CounterClockwise => quarters + 3,
            // East and west swap, north and south stay.
            Turn::FlipHorizontal => 6 - quarters,
            // North and south swap, east and west stay.
            Turn::FlipVertical => 4 - quarters,
        })
    }
}

/// The compass point a unit facing `facing` faces (`sc_sim::ArenaObject::facing`).
pub fn facing_name(facing: Rotation) -> &'static str {
    match facing {
        Rotation::R0 => "east",
        Rotation::R90 => "south",
        Rotation::R180 => "west",
        Rotation::R270 => "north",
    }
}

/// Clockwise quarter turns of `rotation`, 0 to 3.
fn quarters(rotation: Rotation) -> u8 {
    match rotation {
        Rotation::R0 => 0,
        Rotation::R90 => 1,
        Rotation::R180 => 2,
        Rotation::R270 => 3,
    }
}

/// The angle of a unit facing `facing`, in radians as the sim gives a unit's facing (0 east, clockwise on screen):
/// how an Arena setup's unit starts.
pub fn facing_angle(facing: Rotation) -> f32 {
    f32::from(quarters(facing)) * FRAC_PI_2
}

/// The rotation of `quarters` clockwise quarter turns, whole turns left out.
fn rotation(quarters: u8) -> Rotation {
    match quarters % 4 {
        0 => Rotation::R0,
        1 => Rotation::R90,
        2 => Rotation::R180,
        _ => Rotation::R270,
    }
}

/// Whether objects of `kind` are turned when placed: structures (`core/entities.md > Structure Type`).
pub fn turns(kind: ObjectKind) -> bool {
    kind.def().category == Category::Structure
}

/// What an orientation is, in words: `unturned`, `turned 90`, `turned 180, flipped left/right`.
pub fn describe(orientation: BuildingOrientation) -> String {
    let mut parts = Vec::new();
    if orientation.rotation != Rotation::R0 {
        parts.push(format!("turned {}", u32::from(quarters(orientation.rotation)) * 90));
    }
    if orientation.flip_h {
        parts.push("flipped left/right".to_string());
    }
    if orientation.flip_v {
        parts.push("flipped top/bottom".to_string());
    }
    if parts.is_empty() {
        "unturned".into()
    } else {
        parts.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sc_sim::Orientation;

    fn all_orientations() -> Vec<BuildingOrientation> {
        let mut all = Vec::new();
        for q in 0..4 {
            for flip_h in [false, true] {
                for flip_v in [false, true] {
                    all.push(BuildingOrientation {
                        rotation: rotation(q),
                        flip_h,
                        flip_v,
                    });
                }
            }
        }
        all
    }

    fn of(o: BuildingOrientation) -> Orientation {
        Orientation::of_building(o.rotation, o.flip_h, o.flip_v)
    }

    /// Each turn is the matching map orientation applied after the building's own, as seen: clockwise turns
    /// east into south (y grows southwards), and the flips mirror x and y.
    #[test]
    fn turns_follow_the_sims_orientations_as_seen() {
        assert_eq!(Orientation::ROTATE_90.apply((1, 0)), (0, 1), "clockwise on the map");
        let seen = [
            (Turn::Clockwise, Orientation::ROTATE_90),
            (Turn::CounterClockwise, Orientation::ROTATE_270),
            (Turn::FlipHorizontal, Orientation::MIRROR_X),
            (Turn::FlipVertical, Orientation::MIRROR_Y),
        ];
        for o in all_orientations() {
            for (turn, map) in seen {
                assert_eq!(of(turn.apply(o)), map.after(of(o)), "{turn:?} of {o:?}");
            }
        }
    }

    #[test]
    fn turns_undo_each_other_and_four_quarters_are_a_whole_turn() {
        for o in all_orientations() {
            assert_eq!(Turn::CounterClockwise.apply(Turn::Clockwise.apply(o)), o);
            assert_eq!(Turn::FlipHorizontal.apply(Turn::FlipHorizontal.apply(o)), o);
            assert_eq!(Turn::FlipVertical.apply(Turn::FlipVertical.apply(o)), o);
            let whole = (0..4).fold(o, |o, _| Turn::Clockwise.apply(o));
            assert_eq!(whole, o);
        }
        let quarter = Turn::Clockwise.apply(BuildingOrientation::default());
        assert!(quarter.swaps_axes());
        assert_eq!(describe(quarter), "turned 90");
        assert_eq!(describe(BuildingOrientation::default()), "unturned");
        assert_eq!(
            describe(Turn::FlipHorizontal.apply(quarter)),
            "turned 270, flipped left/right"
        );
        assert!(turns(ObjectKind::Barracks) && !turns(ObjectKind::CrystalPatch) && !turns(ObjectKind::Peacekeeper));
    }

    /// A unit's facing turns a quarter clockwise from east to south, back to east, and whole in four; a flip mirrors
    /// it as seen.
    #[test]
    fn a_facing_turns_by_quarters_and_flips_as_seen() {
        let compass = [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270];
        assert_eq!(compass.map(facing_name), ["east", "south", "west", "north"]);
        for f in compass {
            assert_eq!(Turn::CounterClockwise.apply_facing(Turn::Clockwise.apply_facing(f)), f);
            assert_eq!((0..4).fold(f, |f, _| Turn::Clockwise.apply_facing(f)), f);
        }
        let turned = |turn: Turn| compass.map(|f| facing_name(turn.apply_facing(f)));
        assert_eq!(turned(Turn::Clockwise), ["south", "west", "north", "east"]);
        assert_eq!(turned(Turn::FlipHorizontal), ["west", "south", "east", "north"]);
        assert_eq!(turned(Turn::FlipVertical), ["east", "north", "west", "south"]);
    }
}
