//! A unit drawn by its sprites (`docs/architecture/art-pipeline.md > In the client`), with the test fixtures as the
//! sprites folder (`--sprites`): a Raptor by its hull, turret and their shadows, each showing the row of its facing;
//! a Peacekeeper, which has none, by its placeholder shape.

use std::path::Path;

use space_crystals::sprites::{SpritePart, SpriteRole, SpritedVisual, nearest_row};
use space_crystals::{AppConfig, build_app};

use super::*;

/// The fixtures' Raptor: 4 facings a part (`tests/fixtures/sprites/raptor`).
const FACINGS: u32 = 4;

/// An empty map, drawn by the fixtures' sprites.
fn sprited_app() -> App {
    let mut config = AppConfig::new(scenarios::empty(16, 12));
    config.sprites = Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sprites"));
    config.display = space_crystals::platform::DisplayMode::Headless;
    let mut app = build_app(config);
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn spawn(app: &mut App, kind: ObjectKind, owner: u8, at: Vec2) -> ObjectId {
    let command = debug(DebugCommand::Spawn {
        kind,
        owner: Some(PlayerId(owner)),
        at: SpawnAt::Point(at),
        orientation: Default::default(),
    });
    app.world_mut().resource_mut::<PendingCommands>().0.push(command);
    app.update();
    let sim = app.world().resource::<SimRes>();
    sim.objects()
        .filter(|o| o.kind == kind)
        .map(|o| o.id)
        .max()
        .expect("spawned")
}

fn order(app: &mut App, owner: u8, unit: ObjectId, kind: OrderKind) {
    let command = PlayerCommand {
        player: PlayerId(owner),
        command: Command::Order {
            units: vec![unit],
            kind,
            queue: false,
        },
    };
    app.world_mut().resource_mut::<PendingCommands>().0.push(command);
}

/// The parts under `object`'s visual: (part, role, cell).
fn parts(app: &mut App, object: ObjectId) -> Vec<(usize, SpriteRole, (u32, u32))> {
    let mut query = app.world_mut().query::<&SpritePart>();
    let mut parts: Vec<_> = query
        .iter(app.world())
        .filter(|p| p.object == object)
        .map(|p| (p.part, p.role, p.cell))
        .collect();
    parts.sort_by_key(|&(part, role, _)| (part, role == SpriteRole::Shadow));
    parts
}

/// The row part `part` shows.
fn row(app: &mut App, object: ObjectId, part: usize) -> u32 {
    let parts = parts(app, object);
    let (_, _, (row, _)) = parts
        .iter()
        .find(|&&(p, role, _)| p == part && role == SpriteRole::Part)
        .unwrap();
    *row
}

/// A Raptor's visual has no shape of its own: its hull and its turret, each with its shadow, and no placeholder
/// barrel nor facing tick. A Peacekeeper's, a kind without sprites, keeps its shape.
#[test]
fn a_raptor_is_drawn_by_its_sprites_and_a_peacekeeper_by_its_shape() {
    let mut app = sprited_app();
    let raptor = spawn(&mut app, ObjectKind::Raptor, 1, Vec2::new(300.0, 300.0));
    let peacekeeper = spawn(&mut app, ObjectKind::Peacekeeper, 1, Vec2::new(600.0, 600.0));
    updates(&mut app, 2);
    let visuals = app.world().resource::<ObjectVisuals>().by_id.clone();
    let (raptor_visual, peacekeeper_visual) = (visuals[&raptor], visuals[&peacekeeper]);

    let world = app.world();
    assert!(world.get::<Mesh2d>(raptor_visual).is_none());
    assert_eq!(
        world.get::<SpritedVisual>(raptor_visual).unwrap().kind,
        ObjectKind::Raptor
    );
    let roles: Vec<_> = parts(&mut app, raptor)
        .into_iter()
        .map(|(part, role, _)| (part, role))
        .collect();
    assert_eq!(
        roles,
        [
            (0, SpriteRole::Part),
            (0, SpriteRole::Shadow),
            (1, SpriteRole::Part),
            (1, SpriteRole::Shadow)
        ]
    );
    let mut barrels = app.world_mut().query::<&space_crystals::object_render::TurretBarrel>();
    assert_eq!(barrels.iter(app.world()).filter(|b| b.0 == raptor).count(), 0);
    let mut ticks = app.world_mut().query::<&FacingTick>();
    assert_eq!(ticks.iter(app.world()).filter(|t| t.0 == raptor).count(), 0);

    let world = app.world();
    assert!(world.get::<Mesh2d>(peacekeeper_visual).is_some());
    assert!(world.get::<SpritedVisual>(peacekeeper_visual).is_none());
    assert_eq!(parts(&mut app, peacekeeper), []);
    // A sprited visual stands unturned: its parts show the facing.
    let rotation = app.world().get::<Transform>(raptor_visual).unwrap().rotation;
    assert_eq!(rotation, Quat::IDENTITY);
}

/// A Raptor ordered away shows its hull in the row of its new heading.
#[test]
fn a_raptor_s_hull_shows_its_heading() {
    let mut app = sprited_app();
    let raptor = spawn(&mut app, ObjectKind::Raptor, 1, Vec2::new(600.0, 300.0));
    updates(&mut app, 2);
    let before = row(&mut app, raptor, 0);
    order(
        &mut app,
        1,
        raptor,
        OrderKind::Move(Target::Point(Vec2::new(100.0, 300.0))),
    );
    // Long enough to finish its turn: its heading no longer moves between ticks.
    updates(&mut app, 48);
    let facing = app.world().resource::<SimRes>().object(raptor).unwrap().facing;
    let after = row(&mut app, raptor, 0);
    assert_eq!(after, nearest_row(facing, FACINGS), "facing {facing}");
    assert_ne!(after, before, "facing {facing}");
}

/// A Raptor's turret turned to an enemy beside it (an unarmed Prospector) shows the row of its own facing, not
/// its hull's. Its turret turns only ±30° from its hull (`factions/gdo/units/raptor.md`), and the fixture has 4 facings
/// (rows 90° apart), so the Raptor first drives to a heading between 17° and 45°, and its enemy stands 28° further
/// round: the hull shows row 0, its turret row 1.
#[test]
fn a_raptor_s_turret_shows_its_aim() {
    let mut app = sprited_app();
    let start = Vec2::new(150.0, 150.0);
    let raptor = spawn(&mut app, ObjectKind::Raptor, 1, start);
    let bearing = 35f32.to_radians();
    let goal = start + 600.0 * Vec2::new(bearing.cos(), bearing.sin());
    order(&mut app, 1, raptor, OrderKind::Move(Target::Point(goal)));
    let mut settled = false;
    for _ in 0..300 {
        app.update();
        let sim = app.world().resource::<SimRes>();
        let object = sim.object(raptor).unwrap();
        if sim.tick() > 20 && object.pos == object.prev_pos && object.facing == object.prev_facing {
            settled = true;
            break;
        }
    }
    assert!(settled, "the Raptor never stopped");
    let (pos, heading) = {
        let object = app.world().resource::<SimRes>().object(raptor).unwrap();
        (object.pos, object.facing)
    };
    assert!(
        (17f32.to_radians()..45f32.to_radians()).contains(&heading),
        "heading {heading}"
    );
    order(&mut app, 1, raptor, OrderKind::Hold);
    let side = heading + 28f32.to_radians();
    let enemy = spawn(
        &mut app,
        ObjectKind::Prospector,
        2,
        pos + 120.0 * Vec2::new(side.cos(), side.sin()),
    );
    order(&mut app, 2, enemy, OrderKind::Hold);
    // The turret turns toward the enemy by its turn rate (10° a tick), then holds.
    updates(&mut app, 32);
    let sim = app.world().resource::<SimRes>();
    let object = sim.object(raptor).unwrap();
    let (facing, aim) = (object.facing, sc_sim::combat::turret_facing(object).unwrap());
    let (hull, turret) = (row(&mut app, raptor, 0), row(&mut app, raptor, 1));
    assert_eq!(hull, nearest_row(facing, FACINGS), "facing {facing}");
    assert_eq!(turret, nearest_row(aim, FACINGS), "aim {aim}");
    assert_ne!(turret, hull, "facing {facing}, aim {aim}");
}
