//! The Place tool's ghost on an Arena setup's screen (`core/arena.md > Setup`, Tools and Placement by hand): the object
//! a click would place, where and as it would be turned, green where the setup takes it and red where it doesn't, the
//! reason given by the click only (`core/map_editor.md > Starting Layouts`, as the Layout tool's ghost); worked out
//! again only when what it depends on changes.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use sc_sim::{BuildingOrientation, ObjectKind, PlayerId, Rotation, SU_PER_GU, TilePresetId};
use space_crystals::editor::actions::EditorAction as A;
use space_crystals::editor::arena::preview::{ArenaGhost, ArenaPreview};
use space_crystals::editor::orientation::Turn;
use space_crystals::editor::overlay::Ghost;
use space_crystals::editor::state::{EditorStatus, StatusLevel};

use super::moving::{place_at, setup};
use super::{act, at, sides};

const ONE: PlayerId = PlayerId(1);
const TWO: PlayerId = PlayerId(2);
const PEACEKEEPER: ObjectKind = ObjectKind::Peacekeeper;
const DISCIPLE: ObjectKind = ObjectKind::Disciple;
const BUNKER: ObjectKind = ObjectKind::Bunker;

/// The Arena's ghost.
fn ghost(app: &App) -> ArenaGhost {
    app.world().resource::<ArenaPreview>().0.clone().expect("a ghost")
}

/// The drawn ghost of the object to be placed: whether it shows, how it is turned, and whether it is red.
fn drawn(app: &mut App) -> (Visibility, Quat, bool) {
    let mut ghosts = app
        .world_mut()
        .query::<(&Ghost, &MeshMaterial2d<ColorMaterial>, &Visibility, &Transform)>();
    let (_, material, visibility, transform) = (ghosts.iter(app.world()))
        .find(|(g, ..)| g.image == 0)
        .expect("the ghost's entity");
    let materials = app.world().resource::<Assets<ColorMaterial>>();
    let color = materials.get(&material.0).expect("its material").color.to_srgba();
    (*visibility, transform.rotation, color.red > color.green)
}

/// Where a ghost turned by `rotation` points its east on screen (the world's y is up).
fn pointing(rotation: Quat) -> Vec2 {
    (rotation * Vec3::X).truncate()
}

/// A press and release at `pos`, then the status line's message, which must be a warning.
fn refused_click(app: &mut App, pos: Vec2) -> String {
    let before = sides(app).clone();
    act(app, [A::Press(pos), A::Release]);
    assert_eq!(*sides(app), before, "nothing placed");
    let status = app.world().resource::<EditorStatus>();
    assert_eq!(status.level, StatusLevel::Warning, "{}", status.message);
    status.message.clone()
}

/// Over free ground the ghost is green, and the click places what it shows. Over the object just placed it turns red,
/// the status line keeping the placement's message: the reason is the click's.
#[test]
fn over_free_ground_the_ghost_is_green_and_the_click_places_it() {
    let mut app = setup();
    act(&mut app, [A::SetSideKind(ONE, PEACEKEEPER), A::Hover(Some(at(10, 32)))]);
    let shown = ghost(&app);
    assert_eq!(
        (shown.side, shown.object.kind, &shown.refusal),
        (ONE, PEACEKEEPER, &None)
    );
    let (visibility, _, red) = drawn(&mut app);
    assert_eq!(visibility, Visibility::Inherited);
    assert!(!red, "green");
    act(&mut app, [A::Press(at(10, 32)), A::Release]);
    assert_eq!(sides(&app).sides[0].objects, [shown.object], "placed as shown");
    assert!(ghost(&app).refusal.is_some(), "refused over the Peacekeeper");
    assert!(drawn(&mut app).2, "red");
    let status = app.world().resource::<EditorStatus>();
    assert_eq!(status.message, "Placed a Peacekeeper for side 1");
}

/// Over another object, of either side, the ghost is red, and its reason is the one the click gives.
#[test]
fn over_another_object_the_ghost_is_red_with_the_clicks_reason() {
    let mut app = setup();
    place_at(&mut app, ONE, PEACEKEEPER, (10, 32));
    place_at(&mut app, ONE, BUNKER, (20, 40));
    act(&mut app, [A::SetSideKind(TWO, DISCIPLE), A::Hover(Some(at(10, 32)))]);
    let reason = ghost(&app).refusal.expect("refused");
    assert!(reason.contains("overlaps another unit's"), "{reason}");
    assert!(drawn(&mut app).2, "red");
    let message = refused_click(&mut app, at(10, 32));
    assert_eq!(message, format!("Can't place the Disciple there: {reason}"));

    act(&mut app, [A::SetSideKind(ONE, BUNKER), A::Hover(Some(at(20, 40)))]);
    let reason = ghost(&app).refusal.expect("refused");
    assert!(reason.contains("overlaps another object at tile"), "{reason}");
    let message = refused_click(&mut app, at(20, 40));
    assert_eq!(message, format!("Can't place the Bunker there: {reason}"));
}

/// Over water (painted on the ground) the ghost is red, and its reason is the one the click gives.
#[test]
fn over_blocked_ground_the_ghost_is_red_with_the_clicks_reason() {
    let mut app = setup();
    act(
        &mut app,
        [A::SetPreset(TilePresetId::WATER), A::Press(at(30, 20)), A::Release],
    );
    act(&mut app, [A::SetSideKind(ONE, PEACEKEEPER), A::Hover(Some(at(30, 20)))]);
    let reason = ghost(&app).refusal.expect("refused");
    assert!(reason.contains("impassable ground"), "{reason}");
    assert!(drawn(&mut app).2, "red");
    let message = refused_click(&mut app, at(30, 20));
    assert_eq!(message, format!("Can't place the Peacekeeper there: {reason}"));
}

/// A unit's ghost faces east until the tool is turned, then as the unit placed will: a quarter turn clockwise on
/// screen points it south.
#[test]
fn a_units_ghost_faces_as_the_tool_was_turned() {
    let mut app = setup();
    act(&mut app, [A::SetSideKind(ONE, PEACEKEEPER), A::Hover(Some(at(10, 32)))]);
    assert_eq!(ghost(&app).object.facing, Rotation::R0);
    assert!(pointing(drawn(&mut app).1).distance(Vec2::X) < 1e-4, "east");
    act(&mut app, [A::Turn(Turn::Clockwise)]);
    assert_eq!(ghost(&app).object.facing, Rotation::R90);
    let turned = pointing(drawn(&mut app).1);
    assert!(turned.distance(Vec2::NEG_Y) < 1e-4, "south: {turned}");
    act(&mut app, [A::Press(at(10, 32)), A::Release]);
    assert_eq!(sides(&app).sides[0].objects[0].facing, Rotation::R90);
}

/// A structure's ghost is turned as the tool turns structures, and faces as structures do.
#[test]
fn a_structures_ghost_is_turned_as_the_tool_is() {
    let mut app = setup();
    act(&mut app, [A::SetSideKind(ONE, BUNKER), A::Hover(Some(at(20, 40)))]);
    assert_eq!(ghost(&app).object.orientation, BuildingOrientation::default());
    act(&mut app, [A::Turn(Turn::Clockwise)]);
    let turned = Turn::Clockwise.apply(BuildingOrientation::default());
    assert!(turned.swaps_axes());
    let shown = ghost(&app);
    assert_eq!((shown.object.orientation, shown.object.facing), (turned, Rotation::R0));
    let rotation = drawn(&mut app).1;
    assert!(
        rotation.abs_diff_eq(Quat::from_rotation_z(FRAC_PI_2), 1e-6),
        "a quarter turn: {rotation}"
    );
    act(&mut app, [A::Press(at(20, 40)), A::Release]);
    assert_eq!(sides(&app).sides[0].objects, [shown.object], "placed as shown");
}

/// The ghost isn't checked again while nothing it depends on changes: a doctored ghost stays through a cursor moved
/// within the place the structure snaps to and frames that touch the tools and the setup without changing them; a
/// cursor moved to another place checks it again.
#[test]
fn nothing_is_checked_again_while_nothing_it_depends_on_changes() {
    let mut app = setup();
    act(&mut app, [A::SetSideKind(ONE, BUNKER), A::Hover(Some(at(20, 40)))]);
    let doctored = ArenaGhost {
        refusal: Some("doctored".to_string()),
        ..ghost(&app)
    };
    app.world_mut().resource_mut::<ArenaPreview>().0 = Some(doctored.clone());
    act(&mut app, [A::Hover(Some(at(20, 40) + Vec2::splat(0.3 * SU_PER_GU)))]);
    app.world_mut()
        .resource_mut::<space_crystals::editor::tools::EditorTools>()
        .set_changed();
    app.world_mut()
        .resource_mut::<space_crystals::editor::doc::EditorDoc>()
        .set_changed();
    app.update();
    app.update();
    assert_eq!(ghost(&app), doctored, "not checked again");
    act(&mut app, [A::Hover(Some(at(26, 40)))]);
    assert_eq!(ghost(&app).refusal, None, "checked again at another place");
}
