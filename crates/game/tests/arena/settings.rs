//! A placed object's settings on an Arena setup's screen: a caster's starting energy
//! (`core/arena.md > Vision and energy`, Casters' starting energy) and a Cults unit's Augmentations
//! (`core/arena.md > Setup`, Research per side), shown while the object is selected; each edit one undo step, refused
//! with its reason; and the fight and a saved setup keeping them.

use std::collections::BTreeSet;

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::text::EditableText;
use sc_sim::augmentation::is_augmentable;
use sc_sim::{ArenaObject, Category, Faction, ObjectKind, PlayerId, Tech, energy};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::arena::layout::SideTotals;
use space_crystals::editor::arena::object::{Augment, ObjectPanel, max_energy, start_energy};
use space_crystals::editor::arena::placing::side_kinds;
use space_crystals::editor::files;
use space_crystals::editor::state::{EditorSelection, EditorStatus, Selection, StatusLevel};
use space_crystals::editor::tools::Tool;
use space_crystals::editor::ui::fields::TextField;
use space_crystals::editor::ui::{UiAction, UiState};
use space_crystals::front_end::AppScreen;

use super::after::start;
use super::{act, arena_dir, arena_setup, at, editor_doc, enter, place, shown, sides, sim};

const ONE: PlayerId = PlayerId(1);
const TWO: PlayerId = PlayerId(2);
const DISCIPLE: ObjectKind = ObjectKind::Disciple;
/// The energy field of side 1's first object, the Disciple.
const ENERGY: TextField = TextField::ArenaEnergy {
    side: ONE,
    index: 0,
    occupant: None,
};

/// A unit of the GDO's with neither energy nor Augmentations: an object without settings.
fn plain_unit() -> ObjectKind {
    side_kinds(Faction::Gdo)
        .find(|&k| {
            k.def().category == Category::Unit && max_energy(k, &BTreeSet::new()).is_none() && !is_augmentable(k)
        })
        .expect("a GDO unit without energy")
}

/// A setup with a Disciple for side 1, of the Cults, at tile (10, 32) and a unit without settings for side 2, of the
/// GDO, at (50, 32); nothing selected. Its text fields take the keyboard as a click gives it.
fn setup() -> App {
    let mut app = arena_setup();
    app.init_resource::<InputFocus>();
    act(
        &mut app,
        [
            A::SetSideFaction(ONE, Faction::Cults),
            A::SetSideFaction(TWO, Faction::Gdo),
        ],
    );
    place(&mut app, 0, DISCIPLE, at(10, 32));
    place(&mut app, 1, plain_unit(), at(50, 32));
    app
}

/// Picks the object at `pos` with Select, then runs the frame that fills its panel's fields.
pub(super) fn select(app: &mut App, pos: Vec2) {
    act(app, [A::SetTool(Tool::Select), A::Press(pos), A::Release]);
    app.update();
}

fn selection(app: &App) -> Option<Selection> {
    app.world().resource::<EditorSelection>().0
}

/// The Disciple as the setup has it.
fn disciple(app: &App) -> &ArenaObject {
    &sides(app).sides[0].objects[0]
}

/// The Disciple's most energy, after its side's research.
fn disciple_max(app: &App) -> u32 {
    let techs: &BTreeSet<Tech> = &sides(app).sides[0].techs;
    max_energy(DISCIPLE, techs).expect("a Disciple has energy")
}

/// The button switching the Disciple's `augment`.
fn toggle(augment: Augment) -> A {
    A::ToggleArenaAugmentation {
        side: ONE,
        index: 0,
        occupant: None,
        augment,
    }
}

/// Whether each of the Disciple's Augmentations is on, in `Augment::ALL`'s order.
fn augments_on(app: &App) -> [bool; 2] {
    Augment::ALL.map(|augment| augment.is_on(disciple(app).augmentation))
}

/// Whether `action`'s button is lit.
pub(super) fn lit(app: &mut App, action: A) -> bool {
    app.world_mut()
        .run_system_cached_with(|In(action): In<A>, state: UiState| state.is_lit(&action), action)
        .expect("the editor's state")
}

/// The selected object's panel.
fn panel(app: &mut App) -> Entity {
    let world = app.world_mut();
    let mut panels = world.query_filtered::<Entity, With<ObjectPanel>>();
    panels.single(world).expect("one object panel")
}

/// Whether the selected object's panel shows.
fn panel_shown(app: &mut App) -> bool {
    let panel = panel(app);
    app.world().get::<Node>(panel).expect("the panel's node").display != Display::None
}

/// Whether `entity` is in `ancestor`'s tree.
fn under(world: &World, mut entity: Entity, ancestor: Entity) -> bool {
    while let Some(parent) = world.get::<ChildOf>(entity).map(ChildOf::parent) {
        if parent == ancestor {
            return true;
        }
        entity = parent;
    }
    false
}

/// The texts of the selected object's panel.
fn panel_texts(app: &mut App) -> Vec<String> {
    let panel = panel(app);
    let world = app.world_mut();
    let mut texts = world.query::<(Entity, &Text)>();
    let world = &*world;
    (texts.iter(world))
        .filter(|&(entity, _)| under(world, entity, panel))
        .map(|(_, text)| text.0.clone())
        .collect()
}

/// The actions of the selected object's panel's buttons.
pub(super) fn panel_actions(app: &mut App) -> Vec<A> {
    let panel = panel(app);
    let world = app.world_mut();
    let mut buttons = world.query::<(Entity, &UiAction)>();
    let world = &*world;
    (buttons.iter(world))
        .filter(|&(entity, _)| under(world, entity, panel))
        .map(|(_, action)| action.0.clone())
        .collect()
}

/// The text fields shown, wherever they are.
fn fields(app: &mut App) -> Vec<TextField> {
    let world = app.world_mut();
    world.query::<&TextField>().iter(world).copied().collect()
}

/// The entity of the text field `which`.
pub(super) fn field(app: &mut App, which: TextField) -> Entity {
    let world = app.world_mut();
    let mut fields = world.query::<(Entity, &TextField)>();
    let found = fields.iter(world).find(|(_, f)| **f == which).map(|(e, _)| e);
    found.unwrap_or_else(|| panic!("no {which:?} field"))
}

fn field_text(app: &App, entity: Entity) -> String {
    app.world().get::<EditableText>(entity).unwrap().value().to_string()
}

/// Gives `entity` the keyboard, as a click on it does, and types `text` over its contents.
pub(super) fn type_into(app: &mut App, entity: Entity, text: &str) {
    app.world_mut()
        .resource_mut::<InputFocus>()
        .set(entity, FocusCause::Pressed);
    app.update();
    app.world_mut()
        .get_mut::<EditableText>(entity)
        .unwrap()
        .editor
        .set_text(text);
}

/// Types `text` into the Disciple's energy field, then takes the keyboard from it, which commits the text, and runs
/// the frame that applies it.
fn type_energy(app: &mut App, text: &str) {
    let energy = field(app, ENERGY);
    type_into(app, energy, text);
    app.world_mut().resource_mut::<InputFocus>().clear();
    app.update();
}

/// Side `side`'s army total as its panel shows it.
pub(super) fn army(app: &mut App, side: PlayerId) -> String {
    let world = app.world_mut();
    let mut texts = world.query::<(&SideTotals, &Text)>();
    let mut lines = (texts.iter(world)).filter(|(totals, _)| totals.side == side && !totals.research);
    let (_, text) = lines.next().expect("the side's army total");
    text.0.clone()
}

/// Whether the last status message is a warning that contains `text`.
#[track_caller]
pub(super) fn assert_warned(app: &App, text: &str) {
    let status = app.world().resource::<EditorStatus>();
    assert_eq!(status.level, StatusLevel::Warning, "{}", status.message);
    assert!(status.message.contains(text), "{:?} lacks {text:?}", status.message);
}

/// The panel shows only while an object with settings is selected: neither with nothing selected nor for a unit
/// without energy or Augmentations.
#[test]
fn the_panel_shows_only_for_a_selected_object_with_settings() {
    let mut app = setup();
    assert!(!panel_shown(&mut app), "nothing selected");
    select(&mut app, at(50, 32));
    assert_eq!(selection(&app), Some(Selection::ArenaObject { side: TWO, index: 0 }));
    assert!(!panel_shown(&mut app), "{:?} has no settings", plain_unit());
    select(&mut app, at(10, 32));
    assert!(panel_shown(&mut app), "the Disciple's settings");
    select(&mut app, at(50, 32));
    assert!(!panel_shown(&mut app), "{:?} has no settings", plain_unit());
    assert!(panel_texts(&mut app).is_empty() && panel_actions(&mut app).is_empty());
    let energy_fields = fields(&mut app)
        .into_iter()
        .filter(|f| matches!(f, TextField::ArenaEnergy { .. }));
    assert_eq!(energy_fields.count(), 0, "no energy field");
}

/// A selected Disciple's panel shows its kind, its energy's field with its kind's start till set and the range it may
/// take, and a button for each Augmentation, unlit while off.
#[test]
fn a_selected_disciple_shows_its_start_and_its_augmentations() {
    let mut app = setup();
    select(&mut app, at(10, 32));
    assert_eq!(selection(&app), Some(Selection::ArenaObject { side: ONE, index: 0 }));
    assert!(panel_shown(&mut app));
    let texts = panel_texts(&mut app);
    assert!(texts.iter().any(|t| t.contains(DISCIPLE.def().name)), "{texts:?}");
    let range = format!("0 to {}", disciple_max(&app));
    assert!(texts.contains(&range), "{texts:?} lacks {range:?}");

    assert_eq!(disciple(&app).energy, None, "its kind's start until set");
    let start = start_energy(DISCIPLE).expect("a Disciple's start");
    let energy = field(&mut app, ENERGY);
    assert_eq!(field_text(&app, energy), start.to_string());

    let actions = panel_actions(&mut app);
    assert_eq!(actions.len(), Augment::ALL.len(), "{actions:?}");
    for augment in Augment::ALL {
        assert!(actions.contains(&toggle(augment)), "{actions:?} lacks {augment:?}");
        assert!(!lit(&mut app, toggle(augment)), "{augment:?} is off");
    }
}

/// Energy typed into the selected Disciple's field sets what it starts with, from 0 to its maximum, each value one undo
/// step; the fight starts it with the energy and the Augmentation set (`core/arena.md > Vision and energy`).
#[test]
fn typed_energy_is_what_the_disciple_starts_the_fight_with() {
    let mut app = setup();
    select(&mut app, at(10, 32));
    let depth = editor_doc(&app).undo_depth();
    let max = disciple_max(&app);
    for value in [max, 0, 200] {
        type_energy(&mut app, &value.to_string());
        assert_eq!(disciple(&app).energy, Some(value));
        let energy = field(&mut app, ENERGY);
        assert_eq!(field_text(&app, energy), value.to_string());
    }
    assert_eq!(editor_doc(&app).undo_depth(), depth + 3, "one undo step each");
    act(&mut app, [toggle(Augment::Constitution)]);

    start(&mut app);
    let fighting = sim(&app).objects().find(|o| o.kind == DISCIPLE && o.owner == Some(ONE));
    let fighting = fighting.expect("side 1's Disciple in the fight");
    assert_eq!(
        fighting.energy,
        Some(200 * energy::ONE),
        "at tick {:?}",
        sim(&app).tick()
    );
    assert_eq!(Augment::ALL.map(|a| a.is_on(fighting.augmentation)), [true, false]);
}

/// Energy above the Disciple's maximum is refused with the sim's reason, and a text that isn't a whole number with
/// the field's: the setup and its undo steps unchanged, the field showing the energy kept.
#[test]
fn energy_above_the_maximum_or_not_a_number_is_refused() {
    let mut app = setup();
    select(&mut app, at(10, 32));
    type_energy(&mut app, "200");
    let depth = editor_doc(&app).undo_depth();
    let max = disciple_max(&app);

    type_energy(&mut app, &(max + 1).to_string());
    assert_warned(&app, &format!("Can't set the {}'s energy", DISCIPLE.def().name));
    assert_warned(&app, &max.to_string());
    for text in ["lots", "-1", "2.5"] {
        type_energy(&mut app, text);
        assert_warned(&app, "whole number");
    }
    assert_eq!(disciple(&app).energy, Some(200));
    assert_eq!(editor_doc(&app).undo_depth(), depth, "no edit made");
    let energy = field(&mut app, ENERGY);
    assert_eq!(field_text(&app, energy), "200");
}

/// Each of a Cults unit's Augmentations switches on and off by its button, each switch one undo step, the button lit
/// while on, and the side's army total counts them (`core/arena.md > Setup`, Research per side).
#[test]
fn a_cults_units_augmentations_switch_on_and_off_and_the_army_total_follows() {
    let mut app = setup();
    select(&mut app, at(10, 32));
    let depth = editor_doc(&app).undo_depth();
    let none = army(&mut app, ONE);

    act(&mut app, [toggle(Augment::Constitution)]);
    assert_eq!(augments_on(&app), [true, false]);
    assert!(lit(&mut app, toggle(Augment::Constitution)) && !lit(&mut app, toggle(Augment::Metabolism)));
    let constitution = army(&mut app, ONE);
    assert_ne!(constitution, none, "the army total counts it");

    act(&mut app, [toggle(Augment::Metabolism)]);
    assert_eq!(augments_on(&app), [true, true]);
    assert!(lit(&mut app, toggle(Augment::Constitution)) && lit(&mut app, toggle(Augment::Metabolism)));
    let both = army(&mut app, ONE);
    assert_ne!(both, constitution, "the army total counts both");

    act(&mut app, [toggle(Augment::Constitution)]);
    assert_eq!(augments_on(&app), [false, true]);
    assert!(!lit(&mut app, toggle(Augment::Constitution)) && lit(&mut app, toggle(Augment::Metabolism)));
    assert_ne!(army(&mut app, ONE), both);

    act(&mut app, [toggle(Augment::Metabolism)]);
    assert_eq!(augments_on(&app), [false, false]);
    assert_eq!(army(&mut app, ONE), none, "the army total without them");
    assert_eq!(editor_doc(&app).undo_depth(), depth + 4, "one undo step each");
}

/// Undo takes back an Augmentation, then the energy, each one step, and Redo gives both back. Undo clears the
/// selection, so the panel hides.
#[test]
fn each_setting_undoes_and_redoes_as_one_step() {
    let mut app = setup();
    select(&mut app, at(10, 32));
    type_energy(&mut app, "200");
    act(&mut app, [toggle(Augment::Metabolism)]);
    let set = disciple(&app).clone();
    assert_eq!((set.energy, augments_on(&app)), (Some(200), [false, true]));

    act(&mut app, [A::Undo]);
    assert!(!panel_shown(&mut app), "Undo clears the selection");
    assert_eq!((disciple(&app).energy, augments_on(&app)), (Some(200), [false, false]));
    act(&mut app, [A::Undo]);
    assert_eq!(disciple(&app).energy, None);
    act(&mut app, [A::Redo, A::Redo]);
    assert_eq!(disciple(&app), &set);
}

/// A setup saved and loaded keeps each object's energy and Augmentations.
#[test]
fn a_saved_setup_keeps_the_objects_settings() {
    let mut app = setup();
    act(
        &mut app,
        [
            A::SetName("Settings kept".into()),
            A::SetArenaEnergy {
                side: ONE,
                index: 0,
                occupant: None,
                energy: 200,
            },
            toggle(Augment::Constitution),
            toggle(Augment::Metabolism),
        ],
    );
    let kept = sides(&app).clone();
    assert_eq!((disciple(&app).energy, augments_on(&app)), (Some(200), [true, true]));

    act(&mut app, [A::Save]);
    let path = arena_dir(&app).join("settings_kept.json");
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
