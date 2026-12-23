//! What the client shows of the structures and resources the local player remembers (`core/vision.md > Explored`):
//! Explored tiles show their records, as last seen, never the live objects there; only a GDO player may select a
//! remembered SupplyDeliveryStation (`> Explored Selectability`), whose InfoPanel shows it as last seen but with the
//! station's real delivery timer; and a shot from the fog shows from the fog edge, a shooter's it revealed too
//! (replaced, which drew those at the player's own objects whole); and the markers on a remembered target stay on its
//! record. Headless, one tick per update, as in `fog.rs`.
//!
//! One test binary: `records` (the records drawn on Explored tiles, an enemy structure's as placed, a Tunnel's at the
//! tier last seen, a site's at the progress last seen), `station` (the remembered SupplyDeliveryStation: who may select
//! it, its frame and its InfoPanel), `shots` (a shot from the fog), `markers` (the markers on a remembered target),
//! `area_attacks` (projectiles and blasts in the fog, and a hidden victim) and `neutral` (a neutral expansion, seen by
//! everyone; a neutral Laser Turret, drawn lowered, and its record too) and `explored_start` (the map explored from the
//! start).

mod area_attacks;
mod explored_start;
mod markers;
mod neutral;
mod records;
mod shots;
mod station;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;

const FOG_DELAY_TICKS: sc_sim::Tick = sc_sim::tuning::vision::BUILTIN.fog_delay_ticks;
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand, PlayerId, Spawn, SpawnAt, SpawnSettings, Tick,
    TilePos, scenarios,
};
use space_crystals::fog::Sight;
use space_crystals::object_render::{ObjectVisuals, RememberedVisual, RememberedVisuals};
use space_crystals::platform::DisplayMode;
use space_crystals::selection::Selectables;
use space_crystals::sim_driver::{LocalPlayer, PendingCommands, SimRes};
use space_crystals::{AppConfig, build_app};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
/// The objects of [`world`], by id.
const PATCH: u32 = 1;
const STATION: u32 = 2;
const SCOUT: u32 = 3;

fn headless(mut config: AppConfig) -> App {
    config.display = DisplayMode::Headless;
    let mut app = build_app(config);
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn tick(app: &App) -> Tick {
    app.world().resource::<SimRes>().tick()
}

fn run_until(app: &mut App, until: Tick) {
    while tick(app) < until {
        app.update();
    }
}

fn submit(app: &mut App, player: PlayerId, command: Command) {
    app.world_mut()
        .resource_mut::<PendingCommands>()
        .0
        .push(PlayerCommand { player, command });
}

fn debug(app: &mut App, command: DebugCommand) {
    submit(app, P1, Command::Debug(command));
}

fn centre(x: i32, y: i32) -> Vec2 {
    TilePos::new(x, y).center()
}

fn spawn_unit(app: &mut App, owner: PlayerId, x: i32, y: i32) {
    spawn_kind(app, ObjectKind::Peacekeeper, owner, x, y);
}

/// The unit shot at: a Lancer (SightRange 6, a near-ellipse 84 su long and 60 su wide), so that its shooter stays in
/// the fog. An infantry unit sees 7 grid units, further than any infantry shooter but a Rocketman reaches, even from
/// level 1 down to level 0 (`systems/units.md > Infantry relationships > Base range and speed tiers`); the Lancer sees
/// 6, 5 up to level 1.
const VICTIM: ObjectKind = ObjectKind::Lancer;
/// How far west of a Peacekeeper's centre (on the high ground) [`spawn_victim`] puts the victim, in grid units. Sight
/// and Range are measured from the eye's or the shooter's centre to the other's edge (`core/vision.md > Visible >
/// Objects seen by their edge`): the Peacekeeper's edge (a 24 su square, 0.19 grid units) is beyond the victim's
/// sight (5 up to level 1: 5.28 less 0.19 is over 5) and the victim's edge (0.656, half its 84 su length, along its
/// facing) within the Reinforced Barrels' range (5 down to level 0: 5.28 less 0.656 is under 5).
const VICTIM_GAP: f32 = 5.28;

/// A [`VICTIM`] of player 1's at the x of `x` grid units on the centre line of row 2, in the next tick.
fn spawn_victim(app: &mut App, x: f32) {
    let at = SpawnAt::Point(Vec2::new(x * 64.0, centre(0, 2).y));
    debug(
        app,
        DebugCommand::Spawn {
            kind: VICTIM,
            owner: Some(P1),
            at,
            orientation: Default::default(),
        },
    );
}
/// A Peacekeeper of `owner`'s with Reinforced Barrels (Range 4, 5 down from level 1): what shoots from beyond the
/// victim's sight.
fn shooter(app: &mut App, owner: PlayerId, x: i32, y: i32) {
    debug(
        app,
        DebugCommand::CompleteResearch {
            player: owner,
            tech: sc_sim::defs::Tech::ReinforcedBarrels,
        },
    );
    spawn_unit(app, owner, x, y);
}

/// [`spawn_unit`] of a `kind`.
fn spawn_kind(app: &mut App, kind: ObjectKind, owner: PlayerId, x: i32, y: i32) {
    let at = SpawnAt::Point(centre(x, y));
    debug(
        app,
        DebugCommand::Spawn {
            kind,
            owner: Some(owner),
            at,
            orientation: Default::default(),
        },
    );
}

/// A flat 24 × 16 map with a crystal patch on tile (8, 4) and a station on (8, 10)–(9, 11); player 1, of `faction`,
/// has a scout (a Peacekeeper, SightRange 5) on (5, 7), which sees both. The station has its default values: empty,
/// counting down to its first delivery.
fn world(faction: Faction) -> App {
    let station = SpawnSettings::defaults(ObjectKind::SupplyDeliveryStation).unwrap();
    world_with(faction, station)
}

/// [`world`], with the station's values.
fn world_with(faction: Faction, station: SpawnSettings) -> App {
    let mut scenario = scenarios::empty(24, 16);
    let tile = |kind, x, y| Spawn::new(kind, None, SpawnAt::Tile(TilePos::new(x, y)));
    let mut station_spawn = tile(ObjectKind::SupplyDeliveryStation, 8, 10);
    station_spawn.settings = Some(station);
    scenario.map.spawns = vec![tile(ObjectKind::CrystalPatch, 8, 4), station_spawn];
    scenario.setup.players[0].faction = faction;
    let mut app = headless(AppConfig::new(scenario));
    spawn_unit(&mut app, P1, 5, 7);
    app.update();
    app
}

/// Moves player 1's scout to tile (`x`, `y`) in the next tick, and runs on through the fog delay,
/// until the tiles it left are Explored: (20, 7) sees neither the patch nor the station.
fn scout_to(app: &mut App, x: i32, y: i32) {
    move_to(app, ObjectId(SCOUT), x, y);
}

/// [`scout_to`] for unit `id`.
fn move_to(app: &mut App, id: ObjectId, x: i32, y: i32) {
    let pos = centre(x, y);
    debug(app, DebugCommand::SetPosition { id, pos });
    app.update();
    let moved = tick(app);
    run_until(app, moved + FOG_DELAY_TICKS);
}

/// Whether the visual of live object `id` is drawn; `false` once the object is gone.
fn drawn(app: &App, id: u32) -> bool {
    let world = app.world();
    let Some(&entity) = world.resource::<ObjectVisuals>().by_id.get(&ObjectId(id)) else {
        return false;
    };
    *world.get::<Visibility>(entity).expect("visuals get a Visibility") != Visibility::Hidden
}

/// The objects whose records are drawn, by id, checked against their visuals' entities.
fn remembered(app: &App) -> Vec<u32> {
    let world = app.world();
    let visuals = &world.resource::<RememberedVisuals>().by_id;
    for (id, &entity) in visuals {
        assert_eq!(world.get::<RememberedVisual>(entity), Some(&RememberedVisual(*id)));
        assert_eq!(world.get::<Visibility>(entity), Some(&Visibility::Inherited));
    }
    visuals.keys().map(|id| id.0).collect()
}

fn translation(app: &App, entity: Entity) -> Vec3 {
    app.world().get::<Transform>(entity).unwrap().translation
}

/// What the local player can select, as the client decides it.
fn selectable(app: &App) -> Vec<u32> {
    let world = app.world();
    let sim = world.resource::<SimRes>();
    let sight = Sight::new(sim, world.resource::<LocalPlayer>().0, true);
    Selectables::new(sim, &sight, 1.0).iter().map(|o| o.id.0).collect()
}
