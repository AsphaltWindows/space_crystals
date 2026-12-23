//! Placing, selecting and removing a side's objects on an Arena setup's screen (`core/arena.md > Setup`): each
//! side's palette, a placement by a press or by an input script's clicks, its refusals with their reasons, and the
//! Delete key.

use bevy::prelude::*;
use sc_sim::scenario::arena::placeable;
use sc_sim::{Category, Faction, ObjectKind, PlayerId, TilePresetId};
use space_crystals::camera::{ViewportInsets, viewport_rect};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::arena::layout::SideKinds;
use space_crystals::editor::arena::placing::side_kinds;
use space_crystals::editor::state::{EditorSelection, EditorStatus, Selection};
use space_crystals::editor::tools::{EditorTools, Tool};
use space_crystals::editor::ui::UiAction;
use space_crystals::platform::SurfaceSize;
use space_crystals::qa::QaConfig;

use super::{act, arena_setup, arena_setup_with, at, editor_doc, sides, sim, tap, tile, tools};
use crate::front_end::menu_script::click;

/// The kinds a side's palette offers, from its `SideKinds` row's buttons.
fn palette(app: &mut App, side: PlayerId) -> Vec<ObjectKind> {
    let world = app.world_mut();
    let row = world
        .query::<(Entity, &SideKinds)>()
        .iter(world)
        .find(|(_, l)| l.side == side)
        .map(|(e, _)| e)
        .expect("a palette for the side");
    let children: Vec<Entity> = world
        .get::<Children>(row)
        .map(|c| c.iter().collect())
        .unwrap_or_default();
    children
        .into_iter()
        .filter_map(|c| match world.get::<UiAction>(c) {
            Some(UiAction(A::SetSideKind(s, kind))) if *s == side => Some(*kind),
            _ => None,
        })
        .collect()
}

fn status(app: &App) -> String {
    app.world().resource::<EditorStatus>().message.clone()
}

/// A unit of `faction` that can be placed.
fn unit_of(faction: Faction) -> ObjectKind {
    side_kinds(faction)
        .find(|k| k.def().category == Category::Unit)
        .expect("a unit")
}

fn other_faction(faction: Faction) -> Faction {
    *Faction::ALL.iter().find(|&&f| f != faction).unwrap()
}

/// Sets the factions of side 1 to `a` and side 2 to `b`.
fn factions(app: &mut App, a: Faction, b: Faction) {
    act(
        app,
        [A::SetSideFaction(PlayerId(1), a), A::SetSideFaction(PlayerId(2), b)],
    );
}

/// A side's palette lists its faction's placeable kinds and no other, and follows a faction change.
#[test]
fn a_sides_palette_lists_its_factions_placeable_kinds() {
    let mut app = arena_setup();
    let (a, b) = (Faction::Gdo, Faction::Cults);
    factions(&mut app, a, b);
    app.update();
    for (side, faction) in [(PlayerId(1), a), (PlayerId(2), b)] {
        let listed = palette(&mut app, side);
        assert_eq!(listed, side_kinds(faction).collect::<Vec<_>>());
        assert!(!listed.is_empty());
        assert!(listed.iter().all(|&k| placeable(k) && k.def().faction == Some(faction)));
    }
    factions(&mut app, b, a);
    app.update();
    assert_eq!(palette(&mut app, PlayerId(1)), side_kinds(b).collect::<Vec<_>>());
    assert_eq!(palette(&mut app, PlayerId(2)), side_kinds(a).collect::<Vec<_>>());
}

/// A press with Place puts a unit down for each side, each shown in the preview with its player.
#[test]
fn a_press_places_a_unit_for_each_side() {
    let mut app = arena_setup();
    let (a, b) = (Faction::Gdo, Faction::Cults);
    factions(&mut app, a, b);
    let (ka, kb) = (unit_of(a), unit_of(b));
    act(
        &mut app,
        [A::SetSideKind(PlayerId(1), ka), A::Press(at(10, 32)), A::Release],
    );
    act(
        &mut app,
        [A::SetSideKind(PlayerId(2), kb), A::Press(at(50, 32)), A::Release],
    );
    assert_eq!(sides(&app).sides[0].objects.len(), 1);
    assert_eq!(sides(&app).sides[1].objects.len(), 1);
    assert_eq!(sides(&app).sides[0].objects[0].kind, ka);
    assert_eq!(sides(&app).sides[1].objects[0].kind, kb);
    let owners: Vec<_> = sim(&app).objects().map(|o| (o.kind, o.owner)).collect();
    assert!(owners.contains(&(ka, Some(PlayerId(1)))), "{owners:?}");
    assert!(owners.contains(&(kb, Some(PlayerId(2)))), "{owners:?}");
}

/// Two clicks of an input script in consecutive steps (`space_crystals::qa::input_script`), either side of the map
/// view's middle, each place a unit: the setup's sim doesn't step, yet each click is read before the next one lands.
#[test]
fn an_input_scripts_clicks_in_consecutive_steps_each_place_a_unit() {
    let probe = arena_setup();
    let size = *probe.world().resource::<SurfaceSize>();
    let (position, viewport) = viewport_rect(size, *probe.world().resource::<ViewportInsets>());
    let middle = (position.as_vec2() + viewport.as_vec2() / 2.0) / size.scale_factor;
    let apart = Vec2::new(100.0, 0.0);
    let qa = QaConfig {
        input_script: vec![click(0, middle - apart), click(0, middle + apart)],
        ..Default::default()
    };
    let mut app = arena_setup_with(qa);
    act(
        &mut app,
        [
            A::SetSideFaction(PlayerId(1), Faction::Gdo),
            A::SetSideKind(PlayerId(1), unit_of(Faction::Gdo)),
        ],
    );
    for _ in 0..30 {
        app.update();
    }
    assert_eq!(
        sides(&app).sides[0].objects.len(),
        2,
        "{:?}",
        sides(&app).sides[0].objects
    );
}

/// A GDO side's palette lists the mine, which it places on its own, and no drone of an operator.
#[test]
fn a_mine_is_in_its_factions_palette_and_placeable_through_it() {
    let mut app = arena_setup();
    factions(&mut app, Faction::Gdo, Faction::Cults);
    app.update();
    let listed = palette(&mut app, PlayerId(1));
    assert!(listed.contains(&ObjectKind::Mine), "{listed:?}");
    assert!(!listed.contains(&ObjectKind::OperatorDrone), "{listed:?}");
    act(
        &mut app,
        [
            A::SetSideKind(PlayerId(1), ObjectKind::Mine),
            A::Press(at(10, 32)),
            A::Release,
        ],
    );
    assert_eq!(sides(&app).sides[0].objects.len(), 1);
    assert_eq!(sides(&app).sides[0].objects[0].kind, ObjectKind::Mine);
}

/// An overlap is refused with its reason, with a side's own object and with the other side's.
#[test]
fn an_overlapping_placement_is_refused() {
    let mut app = arena_setup();
    let (a, b) = (Faction::Gdo, Faction::Cults);
    factions(&mut app, a, b);
    let (ka, kb) = (unit_of(a), unit_of(b));
    act(
        &mut app,
        [A::SetSideKind(PlayerId(1), ka), A::Press(at(10, 32)), A::Release],
    );
    let depth = editor_doc(&app).undo_depth();
    act(&mut app, [A::Press(at(10, 32)), A::Release]);
    assert_eq!(sides(&app).sides[0].objects.len(), 1, "its own object");
    assert!(status(&app).contains("overlaps"), "{}", status(&app));
    act(
        &mut app,
        [A::SetSideKind(PlayerId(2), kb), A::Press(at(10, 32)), A::Release],
    );
    assert!(sides(&app).sides[1].objects.is_empty(), "the other side's object");
    assert!(status(&app).contains("overlaps"), "{}", status(&app));
    assert_eq!(editor_doc(&app).undo_depth(), depth, "no edit made");
}

/// A kind that can't be placed is refused through the action, and through the tools' kind and a press.
#[test]
fn a_kind_that_cannot_be_placed_is_refused() {
    let mut app = arena_setup();
    let (a, b) = (Faction::Gdo, Faction::Cults);
    factions(&mut app, a, b);
    let unplaceable = ObjectKind::ALL
        .iter()
        .copied()
        .find(|&k| !placeable(k) && k.def().faction == Some(a))
        .expect("an unplaceable kind of the faction");
    let foreign = unit_of(b);

    let (chosen, depth) = (tools(&app).kind, editor_doc(&app).undo_depth());
    act(&mut app, [A::SetSideKind(PlayerId(1), unplaceable)]);
    assert_eq!(tools(&app).kind, chosen, "the kind is not chosen");
    assert!(status(&app).contains("neither a unit"), "{}", status(&app));
    act(&mut app, [A::SetSideKind(PlayerId(1), foreign)]);
    assert_eq!(tools(&app).kind, chosen);
    assert!(status(&app).contains("another faction"), "{}", status(&app));

    for kind in [unplaceable, foreign] {
        app.world_mut().resource_mut::<EditorTools>().kind = kind;
        act(&mut app, [A::SetTool(Tool::Place), A::Press(at(10, 32)), A::Release]);
        assert!(sides(&app).sides[0].objects.is_empty(), "{kind:?} is not placed");
        assert!(status(&app).starts_with("Can't place"), "{}", status(&app));
    }
    assert_eq!(editor_doc(&app).undo_depth(), depth, "no edit made");
}

/// Select, press and release picks the object, and the Delete key removes it as one undo step.
#[test]
fn select_then_delete_removes_an_object() {
    let mut app = arena_setup();
    let a = Faction::Gdo;
    factions(&mut app, a, other_faction(a));
    act(
        &mut app,
        [
            A::SetSideKind(PlayerId(1), unit_of(a)),
            A::Press(at(10, 32)),
            A::Release,
        ],
    );
    act(&mut app, [A::SetTool(Tool::Select), A::Press(at(10, 32)), A::Release]);
    assert_eq!(
        app.world().resource::<EditorSelection>().0,
        Some(Selection::ArenaObject {
            side: PlayerId(1),
            index: 0
        })
    );
    tap(&mut app, &[], KeyCode::Delete);
    assert!(sides(&app).sides[0].objects.is_empty());
    assert_eq!(sim(&app).objects().count(), 0);
    assert_eq!(app.world().resource::<EditorSelection>().0, None);
    tap(&mut app, &[KeyCode::ControlLeft], KeyCode::KeyZ);
    assert_eq!(sides(&app).sides[0].objects.len(), 1, "one undo restores it");
}

/// After a Paint stroke and a placement, one Undo takes back the placement only, a second the stroke.
#[test]
fn undo_takes_back_a_placement_then_a_stroke() {
    let mut app = arena_setup();
    let a = Faction::Gdo;
    factions(&mut app, a, other_faction(a));
    let base = editor_doc(&app).undo_depth();
    act(
        &mut app,
        [A::SetPreset(TilePresetId::WATER), A::Press(at(5, 5)), A::Release],
    );
    act(
        &mut app,
        [
            A::SetSideKind(PlayerId(1), unit_of(a)),
            A::Press(at(30, 40)),
            A::Release,
        ],
    );
    assert_eq!(editor_doc(&app).undo_depth(), base + 2);
    act(&mut app, [A::Undo]);
    assert!(sides(&app).sides[0].objects.is_empty());
    assert_eq!(tile(&app, 5, 5).preset, TilePresetId::WATER, "the stroke stays");
    act(&mut app, [A::Undo]);
    assert_ne!(tile(&app, 5, 5).preset, TilePresetId::WATER);
}
