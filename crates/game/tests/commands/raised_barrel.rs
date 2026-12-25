//! A click on a raised barrel (`systems/controls/selection.md > What a click picks`), with the render tool's layer
//! fixtures as the sprites folder (`tests/fixtures/layers`): a Twister drawn by `tools/render/tests/assets/test_rig`,
//! whose turret's long barrel is raised while it stands and level, in the plain order, while it moves. Where no
//! Silhouette is under the cursor, a click on the raised barrel's pixels beyond its Silhouette picks the Twister; a box
//! still selects by Silhouettes alone.

use std::path::Path;

use space_crystals::fog::Sight;
use space_crystals::object_render::ObjectVisuals;
use space_crystals::selection::Selectables;
use space_crystals::sim_driver::{RenderAlpha, SimControl};
use space_crystals::sprites::{RaisedReaches, SpritedVisual, Sprites};

use super::*;

/// Player 1's Twister and Peacekeeper, player 2's Twister.
const TWISTER: u32 = 1;
const ENEMY_TWISTER: u32 = 2;
const PK: u32 = 3;
/// The Twister's sheets' turret part.
const TURRET: usize = 1;

/// Where object `id` stands (the map is flat), each facing east, the way it is spawned facing: player 2's Twister
/// within player 1's Twister's sight, so that player 1 may target it.
fn place(id: u32) -> Vec2 {
    match id {
        TWISTER => Vec2::new(1300.0, 900.0),
        ENEMY_TWISTER => Vec2::new(1650.0, 900.0),
        PK => Vec2::new(1300.0, 1100.0),
        _ => panic!("no object {id}"),
    }
}

/// A headless game on a flat 64 × 48 map of the objects above, as player 1, drawn by the layer fixtures, debug
/// commands on, the camera at [`VIEW_CENTER`], without the fog of war and without auto-targeting.
fn layered_game() -> App {
    use ObjectKind::{Peacekeeper, Twister};
    let mut scenario = scenarios::empty(64, 48);
    let unit = |kind, slot, id| Spawn::new(kind, Some(SlotId(slot)), SpawnAt::Point(place(id)));
    scenario.map.spawns.extend([
        unit(Twister, 1, TWISTER),
        unit(Twister, 2, ENEMY_TWISTER),
        unit(Peacekeeper, 1, PK),
    ]);
    let mut config = AppConfig::new(scenario);
    config.display = DisplayMode::Headless;
    config.qa.no_fog = true;
    config.sprites = Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/layers"));
    let mut app = build_app(config);
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.finish();
    app.cleanup();
    submit(
        &mut app,
        PlayerId(1),
        Command::Debug(DebugCommand::SetAutoTargeting { on: false }),
    );
    app.update();
    app.world_mut().resource_mut::<CameraView>().center = VIEW_CENTER;
    updates(&mut app, 2);
    app
}

/// Where Twister `id`'s barrel is drawn near its far end, nine tenths of the way from its breech to its muzzle (view
/// space): its drawn ground point, plus its turret's offset and each point lifted to its height, as its turret's cell
/// shows them.
fn far_end(app: &App, id: u32) -> Vec2 {
    let visual = app.world().resource::<ObjectVisuals>().by_id[&ObjectId(id)];
    let cell = app.world().get::<SpritedVisual>(visual).unwrap().cells[TURRET];
    let sprites = app.world().resource::<Sprites>().of(ObjectKind::Twister).unwrap();
    let turret = &sprites.file.parts[TURRET];
    let point = |name| Vec2::from(turret.lifted_point(name, cell.row, cell.column).unwrap());
    let object = app.world().resource::<SimRes>().object(ObjectId(id)).unwrap();
    let drawn = object
        .prev_pos
        .lerp(object.pos, app.world().resource::<RenderAlpha>().0);
    drawn + (cell.offset + point("breech").lerp(point("muzzle"), 0.9)) * sprites.su_per_px
}

/// What a click at `view` picks by the drawn boxes alone, the Silhouettes.
fn silhouette_at(app: &App, view: Vec2) -> Option<u32> {
    let sim = app.world().resource::<SimRes>();
    let objects = Selectables::new(
        sim,
        &Sight::new(sim, PlayerId(1), false),
        app.world().resource::<RenderAlpha>().0,
    );
    objects.at(view).map(|o| o.id.0)
}

/// Whether Twister `id`'s barrel is drawn raised this frame.
fn raised(app: &App, id: u32) -> bool {
    app.world()
        .resource::<RaisedReaches>()
        .0
        .iter()
        .any(|r| r.id == ObjectId(id))
}

/// A left click on the raised barrel's far end, over empty ground, selects its Twister.
#[test]
fn a_click_on_a_raised_barrel_over_empty_ground_selects_its_vehicle() {
    let mut app = layered_game();
    let far = far_end(&app, TWISTER);
    assert!(raised(&app, TWISTER));
    assert_eq!(
        silhouette_at(&app, far),
        None,
        "no Silhouette under the barrel's far end"
    );
    assert_eq!(selected(&app), Vec::<u32>::new());
    click(&mut app, far, &[]);
    assert_eq!(selected(&app), vec![TWISTER]);
}

/// The same spot with player 1's Peacekeeper standing under the barrel: the click selects the Peacekeeper.
#[test]
fn a_click_on_a_raised_barrel_over_a_unit_selects_the_unit() {
    let mut app = layered_game();
    let far = far_end(&app, TWISTER);
    let spawn = DebugCommand::Spawn {
        kind: ObjectKind::Peacekeeper,
        owner: Some(PlayerId(1)),
        at: SpawnAt::Point(far),
        orientation: Default::default(),
    };
    submit(&mut app, PlayerId(1), Command::Debug(spawn));
    updates(&mut app, 2);
    let under = silhouette_at(&app, far).expect("the Peacekeeper's Silhouette under the cursor");
    assert_ne!(under, TWISTER);
    click(&mut app, far, &[]);
    assert_eq!(selected(&app), vec![under]);
}

/// With player 1's Peacekeeper selected, a right click on player 2's raised barrel, over empty ground, orders an
/// attack on that Twister.
#[test]
fn a_right_click_on_an_enemy_s_raised_barrel_orders_an_attack_on_it() {
    let mut app = layered_game();
    click(&mut app, place(PK), &[]);
    assert_eq!(selected(&app), vec![PK]);
    let far = far_end(&app, ENEMY_TWISTER);
    assert_eq!(
        silhouette_at(&app, far),
        None,
        "no Silhouette under the barrel's far end"
    );
    right_click(&mut app, far, &[]);
    assert_eq!(
        orders(&app).last(),
        Some(&given(&[PK], OrderKind::Attack(ObjectId(ENEMY_TWISTER)), false))
    );
}

/// A box around the raised barrel's far end alone selects nothing: boxes select by Silhouettes.
#[test]
fn a_box_over_a_raised_barrel_alone_selects_nothing() {
    let mut app = layered_game();
    let far = far_end(&app, TWISTER);
    drag(&mut app, far - Vec2::splat(12.0), far + Vec2::splat(12.0));
    assert_eq!(selected(&app), Vec::<u32>::new());
}

/// A Twister moving draws its turret in the plain order, its barrel level: a click on the barrel's pixels beyond its
/// Silhouette selects nothing, as on any plain turret. The sim is paused mid-move, so that it is drawn moving still.
#[test]
fn a_click_on_a_plain_turret_beyond_its_silhouette_selects_nothing() {
    let mut app = layered_game();
    let goal = Target::Point(place(TWISTER) + Vec2::new(800.0, 0.0));
    submit(
        &mut app,
        PlayerId(1),
        Command::Order {
            units: vec![ObjectId(TWISTER)],
            kind: OrderKind::Move(goal),
            queue: false,
        },
    );
    let moving = |app: &App| {
        let object = app
            .world()
            .resource::<SimRes>()
            .object(ObjectId(TWISTER))
            .unwrap()
            .clone();
        object.pos != object.prev_pos
    };
    for _ in 0..60 {
        app.update();
        if moving(&app) {
            break;
        }
    }
    assert!(moving(&app), "the Twister moves");
    app.world_mut().resource_mut::<SimControl>().paused = true;
    updates(&mut app, 2);
    assert!(moving(&app) && !raised(&app, TWISTER), "drawn moving, its turret plain");
    let far = far_end(&app, TWISTER);
    assert_eq!(
        silhouette_at(&app, far),
        None,
        "no Silhouette under the barrel's far end"
    );
    click(&mut app, far, &[]);
    assert_eq!(selected(&app), Vec::<u32>::new());
}
