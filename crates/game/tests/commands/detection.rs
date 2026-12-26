//! Detection in the client (`systems/mechanics/stealth_and_detection.md`): the owner's invisible unit as an outline, an
//! enemy's undetected one as a refraction that nothing picks, targets or marks on the minimap, a detected one as
//! any enemy object, and an undetected mine as nothing at all. The fog of war is on; player 1 (the GDO) has a Rocketman
//! (1) that sees and attacks, player 2's objects come next, and a detector, player 1's Observer, is spawned or sent
//! away as a test needs.

use bevy::prelude::*;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Command, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerId, Scenario, SpawnAt, Target};
use space_crystals::fog::Sight;
use space_crystals::hud::minimap::raster::{Shape, marks};
use space_crystals::object_render::{ObjectVisual, Refraction};
use space_crystals::sim_driver::SimRes;
use space_crystals::{AppConfig, build_app};

use super::*;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

const ROCKETMAN_AT: Vec2 = Vec2::new(1400.0, 900.0);
/// Where player 2's objects stand, in the Rocketman's sight. [`poke`]'s right-click on a mine sets the Rocketman off
/// towards it for a few frames, up to 70 su at 4 su a tick: a mine 300 su away is not reached.
const ENEMY_AT: Vec2 = Vec2::new(1700.0, 900.0);
/// Far from every sight at the start.
const FAR_AT: Vec2 = Vec2::new(3800.0, 300.0);

fn point(at: Vec2) -> SpawnAt {
    SpawnAt::Point(at)
}

/// A game of `scenario` as player 1 with the fog of war on, the camera at [`VIEW_CENTER`], run through the first ticks.
fn fog_on(scenario: Scenario) -> App {
    let mut config = AppConfig::new(scenario);
    config.display = space_crystals::platform::DisplayMode::Headless;
    let mut app = build_app(config);
    app.insert_resource(bevy::time::TimeUpdateStrategy::FixedTimesteps(1));
    app.finish();
    app.cleanup();
    submit(
        &mut app,
        P1,
        Command::Debug(DebugCommand::SetAutoTargeting { on: false }),
    );
    app.update();
    app.world_mut().resource_mut::<CameraView>().center = VIEW_CENTER;
    updates(&mut app, 10);
    app
}

/// Player 1's Rocketman (1), then `others`, ids 2 on.
fn field(others: &[(ObjectKind, PlayerId, Vec2)]) -> App {
    let mut builder = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Colonists)
        .spawn(ObjectKind::Rocketman, Some(P1), point(ROCKETMAN_AT));
    for &(kind, owner, at) in others {
        builder = builder.spawn(kind, Some(owner), point(at));
    }
    fog_on(builder.build())
}

/// The objects whose refraction is drawn.
fn refractions(app: &mut App) -> Vec<u32> {
    let mut query = app.world_mut().query::<&Refraction>();
    let mut ids: Vec<u32> = query.iter(app.world()).map(|r| r.0.0).collect();
    ids.sort();
    ids
}

/// Whether object `id`'s own visual is shown.
fn shown(app: &mut App, id: u32) -> bool {
    let mut query = app.world_mut().query::<(&ObjectVisual, &Visibility)>();
    query
        .iter(app.world())
        .any(|(visual, visibility)| visual.0 == ObjectId(id) && *visibility != Visibility::Hidden)
}

/// The minimap's dots and footprints' centres.
fn minimap_points(app: &App) -> Vec<Vec2> {
    let sim = app.world().resource::<SimRes>();
    let sight = Sight::new(sim.sim(), P1, true);
    marks(sim.sim(), &sight)
        .iter()
        .map(|m| match m.shape {
            Shape::Dot(p) => p,
            Shape::Footprint(r) => r.center(),
        })
        .collect()
}

fn on_minimap(app: &App, id: u32) -> bool {
    let at = pos(app, id);
    minimap_points(app).iter().any(|p| p.distance(at) < 40.0)
}

/// What a click, a box and a right-click on object `id` do for player 1: what is selected, and the orders the
/// Rocketman is given by a right-click on it.
fn poke(app: &mut App, id: u32) -> (Vec<u32>, Vec<OrderKind>) {
    let at = drawn_at(app, id);
    click(app, at, &[]);
    let mut picked = selected(app);
    drag(app, at - Vec2::splat(30.0), at + Vec2::splat(30.0));
    picked.extend(selected(app));
    click(app, Vec2::new(1000.0, 1000.0), &[]);
    assert_eq!(selected(app), Vec::<u32>::new());
    click(app, ROCKETMAN_AT, &[]);
    assert_eq!(selected(app), [1]);
    let before = orders(app).len();
    right_click(app, at, &[]);
    let given_orders: Vec<OrderKind> = orders(app)[before..].iter().map(|o| o.kind).collect();
    // Back to where it stood, for the next poke.
    send(app, P1, 1, ROCKETMAN_AT);
    updates(app, 150);
    assert!(pos(app, 1).distance(ROCKETMAN_AT) < 10.0, "{}", pos(app, 1));
    click(app, Vec2::new(1000.0, 1000.0), &[]);
    (picked, given_orders)
}

/// Where object `id`'s own visual is drawn, hidden or not: a flying unit's above its place on the ground.
pub(super) fn drawn_at(app: &mut App, id: u32) -> Vec2 {
    let mut query = app.world_mut().query::<(&ObjectVisual, &Transform)>();
    query
        .iter(app.world())
        .find(|(visual, _)| visual.0 == ObjectId(id))
        .map(|(_, transform)| space_crystals::coords::world_to_view(transform.translation.truncate()))
        .unwrap_or_else(|| pos(app, id))
}

fn send(app: &mut App, player: PlayerId, unit: u32, to: Vec2) {
    submit(
        app,
        player,
        Command::Order {
            units: vec![ObjectId(unit)],
            kind: OrderKind::Move(Target::Point(to)),
            queue: false,
        },
    );
}

/// An enemy Observer in the viewer's sight with no detector near: a refraction at its position as it moves; its own
/// visual hidden; a click and a box select nothing, a right-click on it is a move to the ground there; not on the
/// minimap.
#[test]
fn an_enemy_observer_in_sight_is_a_refraction_nothing_picks() {
    let mut app = field(&[(ObjectKind::Observer, P2, ENEMY_AT)]);
    assert_eq!(refractions(&mut app), [2]);
    assert!(!shown(&mut app, 2));
    assert!(!on_minimap(&app, 2));
    assert!(on_minimap(&app, 1));
    let (picked, given_orders) = poke(&mut app, 2);
    assert_eq!(picked, Vec::<u32>::new());
    assert!(
        matches!(&given_orders[..], [OrderKind::Move(Target::Point(_))]),
        "{given_orders:?}"
    );

    // It flies on: the refraction follows it, within the sight.
    send(&mut app, P2, 2, ENEMY_AT + Vec2::new(0.0, 150.0));
    updates(&mut app, 40);
    assert!(pos(&app, 2).distance(ENEMY_AT) > 50.0);
    let moved = drawn_at(&mut app, 2);
    assert_eq!(refractions(&mut app), [2]);
    let mut query = app.world_mut().query::<(&Refraction, &Transform)>();
    let (_, transform) = query.iter(app.world()).next().unwrap();
    assert!(
        space_crystals::coords::world_to_view(transform.translation.truncate()).distance(moved) < 20.0,
        "{transform:?} {moved}"
    );
}

/// Out of the viewer's sight nothing is drawn; once its sight reaches it, the refraction appears.
#[test]
fn out_of_sight_nothing_is_drawn() {
    let mut app = field(&[(ObjectKind::Observer, P2, FAR_AT)]);
    assert_eq!(refractions(&mut app), Vec::<u32>::new());
    assert!(!shown(&mut app, 2));
    assert!(!on_minimap(&app, 2));
    send(&mut app, P2, 2, ROCKETMAN_AT + Vec2::new(150.0, 0.0));
    updates(&mut app, 800);
    assert_eq!(refractions(&mut app), [2]);
}

/// The viewer's own Observer is drawn (as an outline: `object_render`'s tests), selectable, on the minimap and no
/// refraction.
#[test]
fn the_viewers_own_observer_is_drawn_and_selectable() {
    let mut app = field(&[(ObjectKind::Observer, P1, ENEMY_AT)]);
    assert_eq!(refractions(&mut app), Vec::<u32>::new());
    assert!(shown(&mut app, 2));
    assert!(on_minimap(&app, 2));
    let (picked, _) = poke(&mut app, 2);
    assert_eq!(picked, [2, 2]);
}

/// A detector of the viewer's near an enemy Observer: drawn normally, selectable, attackable, on the minimap; flown
/// away: a refraction again. The Rocketman's rockets, while the poke ends, shoot the first Observer down (30 HP and 10
/// shields), so the detector leaves another one (4) where it stood.
#[test]
fn a_detected_observer_is_drawn_and_targetable_until_the_detector_leaves() {
    let mut app = field(&[
        (ObjectKind::Observer, P2, ENEMY_AT),
        (ObjectKind::Observer, P1, ENEMY_AT + Vec2::new(0.0, 250.0)),
    ]);
    updates(&mut app, 5);
    assert_eq!(refractions(&mut app), Vec::<u32>::new());
    assert!(shown(&mut app, 2) && on_minimap(&app, 2));
    let (picked, given_orders) = poke(&mut app, 2);
    assert_eq!(picked, [2, 2]);
    assert_eq!(given_orders, [OrderKind::Attack(ObjectId(2))]);
    assert!(
        app.world().resource::<SimRes>().object(ObjectId(2)).is_none(),
        "shot down"
    );
    let another = DebugCommand::Spawn {
        kind: ObjectKind::Observer,
        owner: Some(P2),
        at: point(ENEMY_AT),
        orientation: Default::default(),
    };
    submit(&mut app, P1, Command::Debug(another));
    updates(&mut app, 2);
    assert!(shown(&mut app, 4), "detected");

    send(&mut app, P1, 3, Vec2::new(ENEMY_AT.x, 2900.0));
    updates(&mut app, 600);
    assert!(pos(&app, 3).distance(ENEMY_AT) > 11.0 * 64.0);
    assert_eq!(refractions(&mut app), [4]);
    assert!(!shown(&mut app, 4) && !on_minimap(&app, 4));
    let (picked, given_orders) = poke(&mut app, 4);
    assert_eq!(picked, Vec::<u32>::new());
    assert!(
        matches!(&given_orders[..], [OrderKind::Move(Target::Point(_))]),
        "{given_orders:?}"
    );
}

/// An enemy mine in sight, undetected: nothing at all (no visual, no refraction, no minimap, no pick, no target);
/// detected: drawn and attackable.
#[test]
fn an_undetected_mine_shows_nothing_and_a_detected_one_is_a_target() {
    let mut app = field(&[
        (ObjectKind::Mine, P2, ENEMY_AT),
        (ObjectKind::Observer, P1, ENEMY_AT + Vec2::new(0.0, 1000.0)),
    ]);
    assert_eq!(refractions(&mut app), Vec::<u32>::new());
    assert!(!shown(&mut app, 2) && !on_minimap(&app, 2));
    let (picked, given_orders) = poke(&mut app, 2);
    assert_eq!(picked, Vec::<u32>::new());
    assert!(
        matches!(&given_orders[..], [OrderKind::Move(Target::Point(_))]),
        "{given_orders:?}"
    );

    send(&mut app, P1, 3, ENEMY_AT + Vec2::new(0.0, 250.0));
    updates(&mut app, 400);
    assert!(shown(&mut app, 2) && on_minimap(&app, 2));
    let (picked, given_orders) = poke(&mut app, 2);
    assert_eq!(picked, [2, 2]);
    assert_eq!(given_orders, [OrderKind::Attack(ObjectId(2))]);
}

/// A death shows where it shows today: an undetected Observer's to its owner and to no enemy, though the enemy sees the
/// tiles; a detected one's to the enemy that detects it too (the `Hiding` its death carries, `Sighting::of`).
#[test]
fn an_undetected_observers_death_shows_to_its_owner_alone() {
    use space_crystals::viewer_events::{Perception, Sighting};
    let sees = |app: &App, player: PlayerId| {
        let sim = app.world().resource::<SimRes>();
        let observer = sim.object(ObjectId(2)).unwrap();
        Sighting::of(observer, sim.vision()).perceived_by(&Sight::new(sim.sim(), player, true))
    };
    let app = field(&[(ObjectKind::Observer, P2, ENEMY_AT)]);
    assert_eq!(sees(&app, P2), Perception::Whole, "its owner");
    assert_eq!(sees(&app, P1), Perception::Nothing, "the enemy that sees the tiles");

    let mut app = field(&[
        (ObjectKind::Observer, P2, ENEMY_AT),
        (ObjectKind::Observer, P1, ENEMY_AT + Vec2::new(0.0, 250.0)),
    ]);
    assert_eq!(sees(&app, P1), Perception::Whole, "the enemy whose detector reveals it");
    updates(&mut app, 1);
}
