//! A placed object's settings in an Arena setup: a caster's starting energy (`core/arena.md > Vision and energy`,
//! Casters' starting energy), a Cults unit's Augmentations, each on or off (`core/arena.md > Setup`, Research per
//! side), and the units a structure holds from the start, each with those settings of its own (`core/arena.md > Setup`,
//! What can be placed). The selected object's panel shows its kind and its settings; each edit is one undo step,
//! refused with its reason in the status line when it gives the setup a problem it hadn't (`Scenario::validate`), as
//! placing is.

use std::collections::BTreeSet;

use bevy::prelude::*;
use sc_sim::augmentation::is_augmentable;
use sc_sim::defs::PoolUse;
use sc_sim::tunnel;
use sc_sim::{ArenaObject, ArenaOccupant, ArenaStart, Augmentation, ObjectKind, PlayerId, Tech, energy};
use serde::{Deserialize, Serialize};

use super::placing::{new_problem, side_index, side_kinds};
use crate::ClientMode;
use crate::editor::actions::{Editor, EditorAction};
use crate::editor::doc::EditorDoc;
use crate::editor::state::{EditorSelection, Selection};
use crate::editor::ui::fields::{TextField, text_field};
use crate::editor::ui::{
    BORDER, DIM_TEXT, GAP_VH, LEFT_PANEL_VH, PANEL_BACKGROUND, SMALL_VH, STATUS_VH, ShownIn, TEXT, column, header,
    label, row, small_button,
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

/// The energy, in points, `unit` starts the fight with: as set, else its kind's start.
pub fn starting_energy(unit: &ArenaOccupant) -> Option<u32> {
    unit.energy.or_else(|| start_energy(unit.kind))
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

/// Object `index` of `side` in `start`, or its occupant `occupant`, named as its panel names it: its kind and side, an
/// occupant's kind in its structure's.
pub fn object_name(start: &ArenaStart, side: PlayerId, index: usize, occupant: Option<usize>) -> Option<String> {
    let object = arena_object(start, side, index)?;
    let structure = object.kind.def().name;
    let name = match occupant {
        None => structure.to_string(),
        Some(n) => format!("{} in the {structure}", object.occupants.get(n)?.kind.def().name),
    };
    Some(format!("{name} of side {}", side.0))
}

/// Object `index` of `side` in `start`, or its occupant `occupant`, as a unit with settings: its kind, energy and
/// Augmentations.
pub fn arena_unit(start: &ArenaStart, side: PlayerId, index: usize, occupant: Option<usize>) -> Option<ArenaOccupant> {
    let object = arena_object(start, side, index)?;
    match occupant {
        None => Some(ArenaOccupant {
            kind: object.kind,
            energy: object.energy,
            augmentation: object.augmentation,
        }),
        Some(n) => object.occupants.get(n).cloned(),
    }
}

/// Whether a structure of kind `structure` takes in a unit of kind `unit` from the start, as the sim's check of a
/// setup has it: a kind its doors accept (`HoldsDef::accepts`).
pub fn admits(structure: ObjectKind, unit: ObjectKind) -> bool {
    (structure.def().doors()).is_some_and(|holds| holds.accepts.contains(&unit))
}

/// The energy and Augmentations of `object`, or of its occupant `occupant`.
fn settings_mut(object: &mut ArenaObject, occupant: Option<usize>) -> Option<(&mut Option<u32>, &mut Augmentation)> {
    match occupant {
        None => Some((&mut object.energy, &mut object.augmentation)),
        Some(n) => (object.occupants.get_mut(n)).map(|o| (&mut o.energy, &mut o.augmentation)),
    }
}

/// The selected object's panel, over the ground's bottom left corner, in view whatever the side panels scroll to:
/// the object's kind and side, then its energy's field for a kind with energy, and a button for each Augmentation,
/// lit while on (`crate::editor::ui::UiState::is_lit`), for a unit that can take them; for a structure that holds
/// units, a row for each occupant, with its kind, those settings of its own and a button that takes it out, then a
/// button for each of its side's kinds the structure takes in, which adds one. Hidden while nothing is selected or the
/// selected object has no settings.
#[derive(Component, Default)]
pub struct ObjectPanel {
    shown: Option<Shown>,
}

/// What the panel shows: the object, its most energy (which follows its side's research), and a structure's
/// occupants.
#[derive(Clone, PartialEq, Debug)]
struct Shown {
    side: PlayerId,
    index: usize,
    kind: ObjectKind,
    max_energy: Option<u32>,
    /// A Tunnel's tier and how many tiers its table has.
    tier: Option<(u8, u8)>,
    holding: Option<Holding>,
}

/// A structure's occupants as the panel shows them: how many it holds, each occupant's kind and most energy, and the
/// kinds of its side it takes in.
#[derive(Clone, PartialEq, Debug)]
struct Holding {
    /// Its room, `None` for a Tunnel's Network, which has no limit.
    capacity: Option<u32>,
    occupants: Vec<(ObjectKind, Option<u32>)>,
    offered: Vec<ObjectKind>,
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

/// The selected object's panel's contents, when the selected object, its most energy or its occupants differ from
/// what it shows. The energy fields' text and the buttons' light follow the setup by themselves
/// (`crate::editor::ui::fields`).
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
        panel.shown.clone_from(&wanted);
        node.display = if wanted.is_some() { Display::Flex } else { Display::None };
        let mut panel = commands.entity(entity);
        panel.despawn_children();
        if let Some(shown) = &wanted {
            panel.with_children(|c| spawn_contents(c, shown));
        }
    }
}

/// The panel's contents for `shown`: the object's kind and side and its settings, then a structure's occupants, each
/// in a row with its kind, its settings and Remove, and a row of the kinds it takes in, each adding one.
fn spawn_contents(c: &mut ChildSpawnerCommands, shown: &Shown) {
    let &Shown {
        side,
        index,
        kind,
        max_energy,
        tier,
        ref holding,
    } = shown;
    c.spawn(header(format!("{} of side {}", kind.def().name, side.0)));
    spawn_settings(c, (side, index, None), kind, max_energy);
    if let Some((_, tiers)) = tier {
        c.spawn(row()).with_children(|r| {
            r.spawn(label("Tier", SMALL_VH, DIM_TEXT));
            for tier in 1..=tiers {
                r.spawn(small_button(
                    tier.to_string(),
                    EditorAction::SetArenaTier { side, index, tier },
                ));
            }
        });
    }
    let Some(holding) = holding else {
        return;
    };
    let held = holding.occupants.len();
    let holds = match holding.capacity {
        Some(capacity) => format!("Holds {held} of {capacity} units"),
        None => format!("{held} units in the Network"),
    };
    c.spawn(label(holds, SMALL_VH, DIM_TEXT));
    for (n, &(unit, max_energy)) in holding.occupants.iter().enumerate() {
        c.spawn(row()).with_children(|r| {
            r.spawn(label(unit.def().name, SMALL_VH, TEXT));
            spawn_settings(r, (side, index, Some(n)), unit, max_energy);
            let remove = EditorAction::RemoveArenaOccupant {
                side,
                index,
                occupant: n,
            };
            r.spawn(small_button("Remove", remove));
        });
    }
    c.spawn(row()).with_children(|r| {
        r.spawn(label("Add", SMALL_VH, DIM_TEXT));
        for &unit in &holding.offered {
            r.spawn(small_button(
                unit.def().name,
                EditorAction::AddArenaOccupant {
                    side,
                    index,
                    kind: unit,
                },
            ));
        }
    });
}

/// The settings of the unit at `(side, index, occupant)` (object `index` of `side`, or its occupant `occupant`), of
/// `kind`, into `c`: its energy's field for a kind with energy (most `max_energy`), and a button for each Augmentation
/// for a unit that can take them.
fn spawn_settings(
    c: &mut ChildSpawnerCommands,
    (side, index, occupant): (PlayerId, usize, Option<usize>),
    kind: ObjectKind,
    max_energy: Option<u32>,
) {
    if let Some(max) = max_energy {
        c.spawn(row()).with_children(|r| {
            r.spawn(label("Energy", SMALL_VH, DIM_TEXT));
            // The text arrives with the next refresh of the fields.
            r.spawn(text_field(TextField::ArenaEnergy { side, index, occupant }, "", 6.0));
            r.spawn(label(format!("0 to {max}"), SMALL_VH, DIM_TEXT));
        });
    }
    if is_augmentable(kind) {
        c.spawn(row()).with_children(|r| {
            for augment in Augment::ALL {
                let action = EditorAction::ToggleArenaAugmentation {
                    side,
                    index,
                    occupant,
                    augment,
                };
                r.spawn(small_button(augment.name(), action));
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
    let object = arena_object(start, side, index)?;
    let kind = object.kind;
    let s = start.sides.get(side_index(side))?;
    let tier = object
        .tunnel_tier()
        .zip(tunnel::def_of(kind).map(|def| u8::try_from(def.tiers.len()).unwrap_or(u8::MAX)));
    let occupants = || {
        (object.occupants.iter())
            .map(|o| (o.kind, max_energy(o.kind, &s.techs)))
            .collect()
    };
    let holding = if tier.is_some() {
        Some(Holding {
            capacity: None,
            occupants: occupants(),
            offered: side_kinds(s.faction).filter(|&unit| s.network_admits(unit)).collect(),
        })
    } else {
        kind.def().doors().map(|holds| Holding {
            capacity: Some(holds.capacity),
            occupants: occupants(),
            offered: side_kinds(s.faction).filter(|&unit| admits(kind, unit)).collect(),
        })
    };
    let max_energy = max_energy(kind, &s.techs);
    (max_energy.is_some() || is_augmentable(kind) || holding.is_some()).then_some(Shown {
        side,
        index,
        kind,
        max_energy,
        tier,
        holding,
    })
}

impl Editor<'_> {
    /// Sets object `index` of `side`, or its occupant `occupant`, to start the fight with `energy` points
    /// (`core/arena.md > Vision and energy`, Casters' starting energy), as one undo step.
    pub(in crate::editor) fn set_arena_energy(
        &mut self,
        side: PlayerId,
        index: usize,
        occupant: Option<usize>,
        energy: u32,
    ) {
        let set = |o: &mut ArenaObject| {
            if let Some((e, _)) = settings_mut(o, occupant) {
                *e = Some(energy);
            }
        };
        if let Some(name) = self.edit_arena_object(side, index, occupant, "energy", set) {
            self.status
                .info(format!("The {name} of side {} starts with {energy} energy", side.0));
        }
    }

    /// Sets the tier the Tunnel `index` of `side` starts the fight at (`core/arena.md > Setup`, What can be placed), as
    /// one undo step, refused when it gives the setup a problem it hadn't (the Network's tier rules).
    pub(in crate::editor) fn set_arena_tier(&mut self, side: PlayerId, index: usize, tier: u8) {
        let set = |o: &mut ArenaObject| {
            if o.tunnel_tier().is_some() {
                o.tier = (tier != tunnel::BASE_TIER).then_some(tier);
            }
        };
        if let Some(name) = self.edit_arena_object(side, index, None, "tier", set) {
            self.status
                .info(format!("The {name} of side {} starts at tier {tier}", side.0));
        }
    }

    /// Switches `augment` of object `index` of `side`, or of its occupant `occupant` (`core/arena.md > Setup`,
    /// Research per side), as one undo step.
    pub(in crate::editor) fn toggle_arena_augmentation(
        &mut self,
        side: PlayerId,
        index: usize,
        occupant: Option<usize>,
        augment: Augment,
    ) {
        let what = augment.name();
        let mut on = false;
        let changed = self.edit_arena_object(side, index, occupant, what, |o| {
            if let Some((_, augmentation)) = settings_mut(o, occupant) {
                augment.toggle(augmentation);
                on = augment.is_on(*augmentation);
            }
        });
        if let Some(name) = changed {
            let state = if on { "on" } else { "off" };
            self.status
                .info(format!("The {name} of side {}: {what} {state}", side.0));
        }
    }

    /// Puts a unit of `kind` in object `index` of `side` from the start (`core/arena.md > Setup`, What can be placed),
    /// last, at its kind's starting energy and without Augmentations, as one undo step.
    pub(in crate::editor) fn add_arena_occupant(&mut self, side: PlayerId, index: usize, kind: ObjectKind) {
        let add = |o: &mut ArenaObject| o.occupants.push(ArenaOccupant::new(kind));
        if let Some(name) = self.edit_arena_object(side, index, None, "occupants", add) {
            let unit = kind.def().name;
            self.status.info(format!("{unit} put in the {name} of side {}", side.0));
        }
    }

    /// Takes occupant `occupant` out of object `index` of `side`, as one undo step. Never refused: a removal gives the
    /// setup no problem it hadn't, and comparing the problems would read a later occupant's, at its shifted index, as
    /// new.
    pub(in crate::editor) fn remove_arena_occupant(&mut self, side: PlayerId, index: usize, occupant: usize) {
        self.finish_gesture();
        let Some(structure) = self.doc.arena().and_then(|start| arena_object(start, side, index)) else {
            return;
        };
        let Some(unit) = structure.occupants.get(occupant).map(|u| u.kind) else {
            return;
        };
        let name = structure.kind.def().name;
        let i = side_index(side);
        self.doc
            .edit_arena(|start| start.sides[i].objects[index].occupants.remove(occupant));
        self.status.info(format!(
            "{} taken out of the {name} of side {}",
            unit.def().name,
            side.0
        ));
    }

    /// Changes object `index` of `side` through `change`, as one undo step, unless the setup with the change has a
    /// problem it hadn't ([`new_problem`]): refused then, the problem in the status line as a change of `what` of the
    /// object, or of its occupant `occupant`. When it changed, the unit as the status line names it: the object's
    /// kind's name, or the occupant's in its structure's (a Disciple in the Garrison).
    pub(super) fn edit_arena_object(
        &mut self,
        side: PlayerId,
        index: usize,
        occupant: Option<usize>,
        what: &str,
        change: impl FnOnce(&mut ArenaObject),
    ) -> Option<String> {
        // A drag in progress ends first, so the edit never writes where the drag left the object mid-way.
        self.finish_gesture();
        let start = self.doc.arena()?;
        let Some(current) = arena_object(start, side, index) else {
            self.status.warn(format!("Side {} has no object #{index}", side.0));
            return None;
        };
        let structure = current.kind.def().name;
        let (name, named) = match occupant {
            None => (structure, structure.to_string()),
            Some(n) => {
                let Some(unit) = current.occupants.get(n) else {
                    self.status
                        .warn(format!("The {structure} of side {} has no occupant #{n}", side.0));
                    return None;
                };
                let name = unit.kind.def().name;
                (name, format!("{name} in the {structure}"))
            }
        };
        let mut object = current.clone();
        change(&mut object);
        if object == *current {
            return None;
        }
        let i = side_index(side);
        let mut with = start.clone();
        with.sides[i].objects[index] = object.clone();
        if let Some(reason) = new_problem(self.doc.map(), start, &with, side, index) {
            self.status.warn(format!("Can't set the {name}'s {what}: {reason}"));
            return None;
        }
        self.doc.edit_arena(|start| start.sides[i].objects[index] = object);
        Some(named)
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
