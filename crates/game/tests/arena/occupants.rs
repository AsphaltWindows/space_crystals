//! A structure's occupants on an Arena setup's screen (`core/arena.md > Setup`, What can be placed): the selected
//! structure's panel lists them, adds the kinds it takes in and takes them out, each occupant with its own energy
//! (`core/arena.md > Vision and energy`) and Augmentations; each edit one undo step, refused with the sim's reason; the
//! army total counting them; and the fight and a saved setup keeping them.

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use sc_sim::{ArenaObject, ArenaOccupant, ArenaProblem, Category, Faction, ObjectId, ObjectKind, PlayerId, SimEvent};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::arena::object::{Augment, admits, max_energy};
use space_crystals::editor::arena::placing::side_kinds;
use space_crystals::editor::files;
use space_crystals::editor::ui::fields::TextField;
use space_crystals::front_end::AppScreen;

use super::after::start;
use super::settings::{army, assert_warned, field, lit, panel_actions, select, type_into};
use super::{act, arena_dir, arena_setup, at, editor_doc, enter, shown, sides, sim};

pub(super) const ONE: PlayerId = PlayerId(1);
pub(super) const TWO: PlayerId = PlayerId(2);
const BUNKER: ObjectKind = ObjectKind::Bunker;
const GARRISON: ObjectKind = ObjectKind::Garrison;
const PEACEKEEPER: ObjectKind = ObjectKind::Peacekeeper;
const DISCIPLE: ObjectKind = ObjectKind::Disciple;
/// The tile side 1's structure is placed on.
pub(super) const HERE: (i32, i32) = (20, 32);
/// The most frames the fight runs before an occupant must have fired.
const FIRE_FRAMES: usize = 200;

/// A setup with side 1 of `faction` and side 2 of the GDO, side 1's `structure` placed at [`HERE`] and selected. Its
/// text fields take the keyboard as a click gives it.
pub(super) fn holding(faction: Faction, structure: ObjectKind) -> App {
    let mut app = arena_setup();
    app.init_resource::<InputFocus>();
    act(
        &mut app,
        [A::SetSideFaction(ONE, faction), A::SetSideFaction(TWO, Faction::Gdo)],
    );
    let (x, y) = HERE;
    act(
        &mut app,
        [A::SetSideKind(ONE, structure), A::Press(at(x, y)), A::Release],
    );
    assert_eq!(sides(&app).sides[0].objects.len(), 1, "{structure:?} placed");
    select(&mut app, at(x, y));
    app
}

/// Side 1's structure as the setup has it.
pub(super) fn structure(app: &App) -> &ArenaObject {
    &sides(app).sides[0].objects[0]
}

/// The kinds of side 1's structure's occupants, in order.
pub(super) fn occupants(app: &App) -> Vec<ObjectKind> {
    structure(app).occupants.iter().map(|o| o.kind).collect()
}

pub(super) fn add(kind: ObjectKind) -> A {
    A::AddArenaOccupant {
        side: ONE,
        index: 0,
        kind,
    }
}

fn remove(occupant: usize) -> A {
    A::RemoveArenaOccupant {
        side: ONE,
        index: 0,
        occupant,
    }
}

fn toggle(occupant: Option<usize>, augment: Augment) -> A {
    A::ToggleArenaAugmentation {
        side: ONE,
        index: 0,
        occupant,
        augment,
    }
}

/// The energy field of side 1's structure's occupant `occupant`.
fn energy_field(occupant: usize) -> TextField {
    TextField::ArenaEnergy {
        side: ONE,
        index: 0,
        occupant: Some(occupant),
    }
}

/// The kinds the panel offers to add, after a frame that brings it up to date.
pub(super) fn offered(app: &mut App) -> Vec<ObjectKind> {
    app.update();
    let actions = panel_actions(app).into_iter();
    actions
        .filter_map(|a| match a {
            A::AddArenaOccupant { kind, .. } => Some(kind),
            _ => None,
        })
        .collect()
}

/// The occupants the panel has a row (its Remove) for, after a frame that brings it up to date.
fn rows(app: &mut App) -> Vec<usize> {
    app.update();
    let actions = panel_actions(app).into_iter();
    actions
        .filter_map(|a| match a {
            A::RemoveArenaOccupant { occupant, .. } => Some(occupant),
            _ => None,
        })
        .collect()
}

/// Types `text` into occupant `occupant`'s energy field, then takes the keyboard from it, which commits the text, and
/// runs the frame that applies it.
fn type_energy(app: &mut App, occupant: usize, text: &str) {
    app.update();
    let entity = field(app, energy_field(occupant));
    type_into(app, entity, text);
    app.world_mut().resource_mut::<InputFocus>().clear();
    app.update();
}

pub(super) fn undo_depth(app: &App) -> usize {
    editor_doc(app).undo_depth()
}

/// A Bunker takes occupants up to as many as it holds, each one undo step and a row of its own in the panel; the next
/// is refused with the sim's reason, and the setup keeps what it had. Undo takes the last one out.
#[test]
fn a_bunker_fills_to_its_capacity_and_the_next_is_refused() {
    let mut app = holding(Faction::Gdo, BUNKER);
    let capacity = BUNKER.def().doors().expect("a Bunker holds units").capacity;
    let full = capacity as usize;
    let depth = undo_depth(&app);
    for n in 1..=full {
        act(&mut app, [add(PEACEKEEPER)]);
        assert_eq!(occupants(&app), vec![PEACEKEEPER; n]);
        assert_eq!(rows(&mut app), (0..n).collect::<Vec<_>>(), "a row each");
    }
    assert_eq!(undo_depth(&app), depth + full, "one undo step each");
    act(&mut app, [add(PEACEKEEPER)]);
    assert_warned(&app, &ArenaProblem::NoRoom { capacity }.to_string());
    assert_eq!(occupants(&app).len(), full);
    assert_eq!(undo_depth(&app), depth + full);

    act(&mut app, [A::Undo]);
    assert_eq!(occupants(&app).len(), full - 1);
    act(&mut app, [A::Redo]);
    assert_eq!(occupants(&app).len(), full);
}

/// The panel offers the side's kinds the structure takes in, as the sim's check has them, and only those: each one
/// offered goes in, and a unit of the side's it doesn't take in is refused with the sim's reason. A structure that
/// holds no units offers none.
#[test]
fn only_the_kinds_the_structure_takes_in_are_offered() {
    for (faction, kind) in [(Faction::Gdo, BUNKER), (Faction::Cults, GARRISON)] {
        let mut app = holding(faction, kind);
        let wanted: Vec<ObjectKind> = side_kinds(faction).filter(|&unit| admits(kind, unit)).collect();
        let offered = offered(&mut app);
        assert!(!offered.is_empty(), "{kind:?} offers nothing");
        assert_eq!(offered, wanted, "{kind:?}");
        let accepts = kind.def().doors().expect("it holds units").accepts;
        assert!(offered.iter().all(|unit| accepts.contains(unit)), "{offered:?}");
        for &unit in &offered {
            act(&mut app, [add(unit)]);
            assert_eq!(occupants(&app), [unit], "{unit:?} goes in the {kind:?}");
            act(&mut app, [remove(0)]);
        }
        let refused =
            side_kinds(faction).find(|&unit| unit.def().category == Category::Unit && !accepts.contains(&unit));
        let refused = refused.expect("a unit it doesn't take in");
        act(&mut app, [add(refused)]);
        assert_warned(&app, &ArenaProblem::NotAdmitted.to_string());
        assert!(occupants(&app).is_empty(), "{refused:?} kept out of the {kind:?}");
    }

    let mut app = holding(Faction::Gdo, BUNKER);
    let (x, y) = HERE;
    act(
        &mut app,
        [A::SetSideKind(ONE, PEACEKEEPER), A::Press(at(x + 6, y)), A::Release],
    );
    select(&mut app, at(x + 6, y));
    assert!(offered(&mut app).is_empty(), "a unit holds none");
}

/// Remove takes its row's occupant out, the others keeping their order, as one undo step; Undo puts it back.
#[test]
fn remove_takes_an_occupant_out() {
    let mut app = holding(Faction::Gdo, BUNKER);
    let offered = offered(&mut app);
    let (a, b) = (offered[0], offered[1]);
    act(&mut app, [add(a), add(b), add(a)]);
    assert_eq!(rows(&mut app), [0, 1, 2]);
    let depth = undo_depth(&app);
    act(&mut app, [remove(1)]);
    assert_eq!(occupants(&app), [a, a]);
    assert_eq!(rows(&mut app), [0, 1]);
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");
    act(&mut app, [A::Undo]);
    assert_eq!(occupants(&app), [a, b, a]);
}

/// Each Disciple in a Garrison has its own energy, typed into its row's field from 0 to its maximum, and its own
/// Augmentations, switched by its row's buttons, lit while on; the other keeps its own, each edit is one undo step,
/// and Undo takes each back.
#[test]
fn an_occupants_energy_and_augmentations_are_its_own() {
    let mut app = holding(Faction::Cults, GARRISON);
    act(&mut app, [add(DISCIPLE), add(DISCIPLE)]);
    let depth = undo_depth(&app);
    type_energy(&mut app, 1, "200");
    let energies = |app: &App| structure(app).occupants.iter().map(|o| o.energy).collect::<Vec<_>>();
    assert_eq!(energies(&app), [None, Some(200)]);
    let max = max_energy(DISCIPLE, &sides(&app).sides[0].techs).expect("a Disciple has energy");
    type_energy(&mut app, 1, &(max + 1).to_string());
    assert_warned(&app, &format!("Can't set the {}'s energy", DISCIPLE.def().name));
    assert_eq!(energies(&app), [None, Some(200)]);

    let on = toggle(Some(1), Augment::Constitution);
    assert!(panel_actions(&mut app).contains(&on), "the occupant's own button");
    act(&mut app, [on.clone()]);
    assert!(lit(&mut app, on.clone()));
    assert!(
        !lit(&mut app, toggle(Some(0), Augment::Constitution)),
        "the other's stays off"
    );
    let held = &structure(&app).occupants;
    assert!(Augment::Constitution.is_on(held[1].augmentation) && !Augment::Metabolism.is_on(held[1].augmentation));
    assert!(held[0].augmentation.is_none());
    assert_eq!(undo_depth(&app), depth + 2, "one undo step each");

    act(&mut app, [A::Undo]);
    assert!(structure(&app).occupants[1].augmentation.is_none());
    act(&mut app, [A::Undo]);
    assert_eq!(energies(&app), [None, None]);
}

/// A side's army total counts the units in its structures, and their Augmentations, as it counts the same units placed
/// on their own; Undo of an occupant takes it out of the total.
#[test]
fn the_army_total_counts_the_occupants() {
    let mut app = holding(Faction::Cults, GARRISON);
    act(&mut app, [A::SetSideFaction(TWO, Faction::Cults)]);
    let empty = army(&mut app, ONE);
    act(&mut app, [add(DISCIPLE), toggle(Some(0), Augment::Constitution)]);
    assert_ne!(army(&mut app, ONE), empty);

    let (x, y) = HERE;
    act(
        &mut app,
        [A::SetSideKind(TWO, GARRISON), A::Press(at(x + 20, y)), A::Release],
    );
    act(
        &mut app,
        [A::SetSideKind(TWO, DISCIPLE), A::Press(at(x + 26, y)), A::Release],
    );
    let alone = A::ToggleArenaAugmentation {
        side: TWO,
        index: 1,
        occupant: None,
        augment: Augment::Constitution,
    };
    act(&mut app, [alone]);
    assert_eq!(sides(&app).sides[1].objects.len(), 2, "side 2's Garrison and Disciple");
    assert_eq!(army(&mut app, ONE), army(&mut app, TWO));

    act(&mut app, [A::Undo, A::Undo, A::Undo, A::Undo, A::Undo]);
    assert_eq!(occupants(&app), []);
    assert_eq!(army(&mut app, ONE), empty);
}

/// In the fight a Bunker's occupants start inside it, not on the ground, and fire from it at an enemy in reach
/// (`core/arena.md > Setup`, What can be placed).
#[test]
fn in_the_fight_the_occupants_start_inside_and_fire_from_it() {
    let mut app = holding(Faction::Gdo, BUNKER);
    act(&mut app, [add(PEACEKEEPER), add(PEACEKEEPER)]);
    let (x, y) = HERE;
    act(
        &mut app,
        [A::SetSideKind(TWO, PEACEKEEPER), A::Press(at(x + 3, y)), A::Release],
    );
    assert_eq!(sides(&app).sides[1].objects.len(), 1, "the enemy placed");

    start(&mut app);
    let bunker = sim(&app)
        .objects()
        .find(|o| o.kind == BUNKER)
        .expect("the Bunker in the fight");
    let held: Vec<ObjectId> = (sim(&app).held_in(bunker.id).iter()).map(|h| h.object.id).collect();
    assert_eq!(held.len(), 2, "both inside");
    let outside = sim(&app)
        .objects()
        .filter(|o| o.owner == Some(ONE) && o.kind == PEACEKEEPER)
        .count();
    assert_eq!(outside, 0, "none on the ground");
    for _ in 0..FIRE_FRAMES {
        app.update();
        let events = sim(&app).events();
        if events
            .iter()
            .any(|e| matches!(e, SimEvent::Attacked { attacker, .. } if held.contains(attacker)))
        {
            return;
        }
    }
    panic!("no occupant fired from the Bunker in {FIRE_FRAMES} frames");
}

/// A setup saved and loaded keeps each structure's occupants, with their energy and Augmentations.
#[test]
fn a_saved_setup_keeps_the_occupants() {
    let mut app = holding(Faction::Cults, GARRISON);
    act(
        &mut app,
        [
            A::SetName("Occupants kept".into()),
            add(DISCIPLE),
            add(DISCIPLE),
            A::SetArenaEnergy {
                side: ONE,
                index: 0,
                occupant: Some(1),
                energy: 200,
            },
            toggle(Some(0), Augment::Metabolism),
        ],
    );
    let kept = sides(&app).clone();
    let mut augmented = ArenaOccupant::new(DISCIPLE);
    augmented.augmentation.metabolism = true;
    let mut charged = ArenaOccupant::new(DISCIPLE);
    charged.energy = Some(200);
    assert_eq!(structure(&app).occupants, [augmented, charged]);

    act(&mut app, [A::Save]);
    let path = arena_dir(&app).join("occupants_kept.json");
    assert_eq!(files::load_arena(&path).map(|saved| saved.start), Ok(kept.clone()));
    act(&mut app, [A::Leave]);
    app.update();
    assert_eq!(shown(&app), AppScreen::MainMenu);
    enter(&mut app, AppScreen::ArenaSetup);
    assert!(
        sides(&app).sides.iter().all(|side| side.objects.is_empty()),
        "a new setup"
    );
    act(&mut app, [A::Open(path)]);
    assert_eq!(sides(&app), &kept, "loaded back");
    let _ = std::fs::remove_dir_all(arena_dir(&app));
}
