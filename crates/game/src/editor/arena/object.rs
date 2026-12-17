//! A placed object's settings in an Arena setup: a caster's starting energy (`core/arena.md > Vision and energy`,
//! Casters' starting energy) and a Cults unit's Augmentations, each on or off (`core/arena.md > Setup`, Research per
//! side). The selected object's panel shows its kind and its settings; each edit is one undo step, refused with its
//! reason in the status line when it gives the setup a problem it hadn't (`Scenario::validate`), as placing is.

use std::collections::BTreeSet;

use bevy::prelude::*;
use sc_sim::augmentation::is_augmentable;
use sc_sim::defs::PoolUse;
use sc_sim::{ArenaObject, ArenaStart, Augmentation, ObjectKind, PlayerId, Scenario, ScenarioProblem, Tech, energy};
use serde::{Deserialize, Serialize};

use super::placing::side_index;
use crate::ClientMode;
use crate::editor::actions::{Editor, EditorAction};
use crate::editor::doc::EditorDoc;
use crate::editor::state::{EditorSelection, Selection};
use crate::editor::ui::fields::{TextField, text_field};
use crate::editor::ui::{
    BORDER, DIM_TEXT, GAP_VH, LEFT_PANEL_VH, PANEL_BACKGROUND, SMALL_VH, STATUS_VH, ShownIn, column, header, label,
    row, small_button,
};
use crate::front_end::AppScreen;

/// One of the two Augmentations a placed Cults unit has on or off.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Augment {
    Constitution,
    Metabolism,
}

impl Augment {
    /// Both, in the order of their buttons.
    pub const ALL: [Augment; 2] = [Augment::Constitution, Augment::Metabolism];

    pub fn name(self) -> &'static str {
        match self {
            Augment::Constitution => "Enhanced Constitution",
            Augment::Metabolism => "Improved Metabolism",
        }
    }

    /// Whether `augmentation` has it.
    pub fn is_on(self, augmentation: Augmentation) -> bool {
        match self {
            Augment::Constitution => augmentation.constitution,
            Augment::Metabolism => augmentation.metabolism,
        }
    }

    /// Switches it in `augmentation`.
    fn toggle(self, augmentation: &mut Augmentation) {
        match self {
            Augment::Constitution => augmentation.constitution = !augmentation.constitution,
            Augment::Metabolism => augmentation.metabolism = !augmentation.metabolism,
        }
    }
}

/// The energy, in points, an object of `kind` starts with unless set: its kind's start (`energy::start`); none for a
/// kind without energy.
pub fn start_energy(kind: ObjectKind) -> Option<u32> {
    energy::start(kind).map(|units| units / energy::ONE)
}

/// The energy, in points, `object` starts the fight with: as set, else its kind's start.
pub fn starting_energy(object: &ArenaObject) -> Option<u32> {
    object.energy.or_else(|| start_energy(object.kind))
}

/// The most energy, in points, an object of `kind` may start with for a side with `techs`: its kind's maximum and the
/// room the side's research gives it, as the sim's check of a setup counts them; none for a kind without energy.
pub fn max_energy(kind: ObjectKind, techs: &BTreeSet<Tech>) -> Option<u32> {
    let effects = techs.iter().flat_map(|tech| tech.def().effects.iter());
    let raised = energy::units(sc_sim::tech_effects::capacity(effects, kind, PoolUse::Energy));
    energy::max(kind).map(|max| max.saturating_add(raised) / energy::ONE)
}

/// Object `index` of `side` in `start`.
pub fn arena_object(start: &ArenaStart, side: PlayerId, index: usize) -> Option<&ArenaObject> {
    start.sides.get(side_index(side))?.objects.get(index)
}

/// The selected object's panel, over the ground's bottom left corner, in view whatever the side panels scroll to:
/// the object's kind and side, then its energy's field for a kind with energy, and a button for each Augmentation,
/// lit while on (`crate::editor::ui::UiState::is_lit`), for a unit that can take them. Hidden while nothing is
/// selected or the selected object has no settings.
#[derive(Component, Default)]
pub struct ObjectPanel {
    shown: Option<Shown>,
}

/// What the panel shows: the object, and its most energy (which follows its side's research).
#[derive(Copy, Clone, PartialEq, Debug)]
struct Shown {
    side: PlayerId,
    index: usize,
    kind: ObjectKind,
    max_energy: Option<u32>,
}

pub(super) fn spawn_object_panel(commands: &mut Commands) {
    commands.spawn((
        Name::new("Arena object panel"),
        ObjectPanel::default(),
        DespawnOnExit(AppScreen::ArenaSetup),
        ShownIn(ClientMode::Editor),
        Node {
            position_type: PositionType::Absolute,
            left: vh(LEFT_PANEL_VH + 1.0),
            bottom: vh(STATUS_VH + 1.0),
            display: Display::None,
            padding: UiRect::all(vh(1.0)),
            row_gap: vh(GAP_VH),
            border: UiRect::all(px(1)),
            ..column()
        },
        BackgroundColor(PANEL_BACKGROUND),
        BorderColor::all(BORDER),
    ));
}

/// The selected object's panel's contents, when the selected object or its most energy differs from what it shows.
/// The energy field's text and the buttons' light follow the setup by themselves (`crate::editor::ui::fields`).
pub fn rebuild_object_panel(
    mut commands: Commands,
    doc: Res<EditorDoc>,
    selection: Res<EditorSelection>,
    mut panels: Query<(Entity, &mut ObjectPanel, &mut Node)>,
) {
    let wanted = shown(&doc, &selection);
    for (entity, mut panel, mut node) in &mut panels {
        if panel.shown == wanted {
            continue;
        }
        panel.shown = wanted;
        node.display = if wanted.is_some() { Display::Flex } else { Display::None };
        let mut panel = commands.entity(entity);
        panel.despawn_children();
        let Some(Shown {
            side,
            index,
            kind,
            max_energy,
        }) = wanted
        else {
            continue;
        };
        panel.with_children(|c| {
            c.spawn(header(format!("{} of side {}", kind.def().name, side.0)));
            if let Some(max) = max_energy {
                c.spawn(row()).with_children(|r| {
                    r.spawn(label("Energy", SMALL_VH, DIM_TEXT));
                    // The text arrives with the next refresh of the fields.
                    r.spawn(text_field(TextField::ArenaEnergy { side, index }, "", 6.0));
                    r.spawn(label(format!("0 to {max}"), SMALL_VH, DIM_TEXT));
                });
            }
            if is_augmentable(kind) {
                c.spawn(row()).with_children(|r| {
                    for augment in Augment::ALL {
                        let action = EditorAction::ToggleArenaAugmentation { side, index, augment };
                        r.spawn(small_button(augment.name(), action));
                    }
                });
            }
        });
    }
}

/// What the panel shows for the selection: the selected object, when it has settings.
fn shown(doc: &EditorDoc, selection: &EditorSelection) -> Option<Shown> {
    let Some(Selection::ArenaObject { side, index }) = selection.0 else {
        return None;
    };
    let start = doc.arena()?;
    let kind = arena_object(start, side, index)?.kind;
    let techs = &start.sides.get(side_index(side))?.techs;
    let max_energy = max_energy(kind, techs);
    (max_energy.is_some() || is_augmentable(kind)).then_some(Shown {
        side,
        index,
        kind,
        max_energy,
    })
}

impl Editor<'_> {
    /// Sets object `index` of `side` to start the fight with `energy` points (`core/arena.md > Vision and energy`,
    /// Casters' starting energy), as one undo step.
    pub(in crate::editor) fn set_arena_energy(&mut self, side: PlayerId, index: usize, energy: u32) {
        if let Some(name) = self.edit_arena_object(side, index, "energy", |o| o.energy = Some(energy)) {
            self.status
                .info(format!("The {name} of side {} starts with {energy} energy", side.0));
        }
    }

    /// Switches `augment` of object `index` of `side` (`core/arena.md > Setup`, Research per side), as one undo step.
    pub(in crate::editor) fn toggle_arena_augmentation(&mut self, side: PlayerId, index: usize, augment: Augment) {
        let what = augment.name();
        let mut on = false;
        let changed = self.edit_arena_object(side, index, what, |o| {
            augment.toggle(&mut o.augmentation);
            on = augment.is_on(o.augmentation);
        });
        if let Some(name) = changed {
            let state = if on { "on" } else { "off" };
            self.status
                .info(format!("The {name} of side {}: {what} {state}", side.0));
        }
    }

    /// Changes object `index` of `side` through `change`, as one undo step, unless the setup with the change has a
    /// problem it hadn't: refused then, the problem in the status line as a change of `what`. The object's kind's
    /// name when it changed.
    fn edit_arena_object(
        &mut self,
        side: PlayerId,
        index: usize,
        what: &str,
        change: impl FnOnce(&mut ArenaObject),
    ) -> Option<&'static str> {
        let start = self.doc.arena()?;
        let Some(current) = arena_object(start, side, index) else {
            self.status.warn(format!("Side {} has no object #{index}", side.0));
            return None;
        };
        let name = current.kind.def().name;
        let mut object = current.clone();
        change(&mut object);
        if object == *current {
            return None;
        }
        let i = side_index(side);
        let mut with = start.clone();
        with.sides[i].objects[index] = object.clone();
        let ground = self.doc.map();
        let before = Scenario::arena(ground.clone(), start.clone()).validate();
        let after = Scenario::arena(ground.clone(), with).validate();
        if let Some(problem) = after.iter().find(|p| !before.contains(p)) {
            let reason = match problem {
                ScenarioProblem::ArenaObject { problem, .. } => problem.to_string(),
                other => other.to_string(),
            };
            self.status.warn(format!("Can't set the {name}'s {what}: {reason}"));
            return None;
        }
        self.finish_gesture();
        self.doc.edit_arena(|start| start.sides[i].objects[index] = object);
        Some(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Disciple has energy and Augmentations; its start is within its maximum, which research may raise but never
    /// lowers. An Augment switches only its own.
    #[test]
    fn a_disciples_settings() {
        let kind = ObjectKind::Disciple;
        let max = max_energy(kind, &BTreeSet::new()).expect("a Disciple has energy");
        assert!(start_energy(kind).is_some_and(|start| start <= max));
        let all: BTreeSet<Tech> = Tech::ALL.iter().copied().collect();
        assert!(max_energy(kind, &all).is_some_and(|raised| raised >= max));
        assert!(is_augmentable(kind));

        let mut augmentation = Augmentation::NONE;
        Augment::Metabolism.toggle(&mut augmentation);
        assert!(Augment::Metabolism.is_on(augmentation) && !Augment::Constitution.is_on(augmentation));
        Augment::Metabolism.toggle(&mut augmentation);
        assert!(augmentation.is_none());
    }
}
