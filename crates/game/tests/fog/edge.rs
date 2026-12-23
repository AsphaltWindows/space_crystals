//! Objects seen by their edge in the client (`core/vision.md > Visible > Objects seen by their edge`): an enemy unit
//! seen this way shows in full wherever it stands, its tiles Visible or not, with no gap while its edge goes in and
//! out of sight; a structure shows by its tiles, and while seen can be selected, its InfoPanel live.

use sc_sim::{SU_PER_GU, Shape, SpawnAt, VisibilityState, gu};
use space_crystals::hud::info_panel::info_text;

use super::*;

const FOG_DELAY_TICKS: Tick = sc_sim::tuning::vision::BUILTIN.fog_delay_ticks;

/// Spawns `kind` of `owner` at `at` in the next tick.
fn spawn_at(app: &mut App, kind: ObjectKind, owner: PlayerId, at: SpawnAt) {
    let command = DebugCommand::Spawn {
        kind,
        owner: Some(owner),
        at,
        orientation: Default::default(),
    };
    submit(app, P1, Command::Debug(command));
}

/// Turns auto-targeting off from the next tick on, so that the units stay where they are put.
fn without_auto_targeting(app: &mut App) {
    submit(app, P1, Command::Debug(DebugCommand::SetAutoTargeting { on: false }));
}

/// How player 1 sees `tile`.
fn tile_state(app: &App, x: i32, y: i32) -> VisibilityState {
    Sight::new(app.world().resource::<SimRes>(), P1, true).tile(TilePos::new(x, y))
}

/// How far object `target`'s edge lies from object `eye`'s centre, grid units (`Shape::range_to`).
fn edge(app: &App, eye: u32, target: u32) -> f32 {
    let sim = app.world().resource::<SimRes>();
    let (eye, target) = (
        sim.object(ObjectId(eye)).unwrap(),
        sim.object(ObjectId(target)).unwrap(),
    );
    Shape::of(target).distance_to(eye.pos) / gu(1.0)
}

/// Half the length of a Peacekeeper's Silhouette, space units (`factions/gdo/units/peacekeeper.md`).
fn peacekeeper_half() -> f32 {
    ObjectKind::Peacekeeper.def().silhouette().unwrap().x / 2.0
}

/// The Rocketman of verifications (c) and (d) (`seen_by_edge` in the sim's tests): on a tile's west edge, x 10 gu,
/// row 5. Its SightRange and Range are both 7 (`factions/gdo/units/rocketman.md`).
const ROCKETMAN_AT: Vec2 = Vec2::new(10.0 * SU_PER_GU, 5.5 * SU_PER_GU);
const ROCKETMAN_SIGHT: f32 = 7.0;

/// Moves player 2's Peacekeeper (2) in the next tick to where its west edge lies `edge` gu east of player 1's
/// Rocketman (1).
fn put_peacekeeper(app: &mut App, edge: f32) {
    let rocketman = app.world().resource::<SimRes>().object(ObjectId(1)).unwrap().pos;
    let pos = rocketman + Vec2::new(gu(edge) + peacekeeper_half(), 0.0);
    submit(
        app,
        P1,
        Command::Debug(DebugCommand::SetPosition { id: ObjectId(2), pos }),
    );
}

/// Verification (a)'s position on the 24 × 16 map: player 2's Bunker on tiles (16, 6) to (17, 7)
/// (`factions/gdo/structures/bunker.md`: 2 × 2), its west edge at x 16 gu; player 1's Demolisher 8 gu west of that
/// edge, its SightRange and Range (`factions/colonists/units/demolisher.md`), on the Bunker's middle row (y 7 gu). The
/// Bunker's nearest tile centres lie ≈ 8.51 gu away (√(8.5² + 0.5²)): none is Visible, so the Bunker isn't drawn
/// (by its tiles, and the player has no record of it) and its far part stays fogged, yet it is selectable, and its
/// InfoPanel shows its live HP as the Demolisher's fire brings them down.
#[test]
fn a_bunker_seen_by_its_edge_is_selectable_with_its_live_info_panel() {
    let mut app = game();
    spawn_at(&mut app, ObjectKind::Bunker, P2, SpawnAt::Tile(TilePos::new(16, 6))); // 1
    let demolisher = Vec2::new(gu(8.0), gu(7.0));
    spawn_at(&mut app, ObjectKind::Demolisher, P1, SpawnAt::Point(demolisher)); // 2
    app.update();
    assert_eq!(edge(&app, 2, 1), ObjectKind::Demolisher.def().sight_range);
    let bunker_tiles = [(16, 6), (17, 6), (16, 7), (17, 7)];
    assert!(
        bunker_tiles
            .iter()
            .all(|&(x, y)| tile_state(&app, x, y) != VisibilityState::Visible)
    );
    assert!(!drawn(&mut app, 1), "drawn by its tiles");
    assert!(selectable(&app).contains(&1), "selectable");
    app.world_mut().resource_mut::<ControlStates>().of_mut(P1).selection =
        Selection::new([(ObjectId(1), ObjectKind::Bunker)]);
    let max = ObjectKind::Bunker.def().max_hp.unwrap();
    let hp_line = |app: &App| {
        let world = app.world();
        let sim = world.resource::<SimRes>();
        let panel = info_text(
            sim,
            &Sight::new(sim, P1, true),
            world.resource::<ControlStates>().selection(P1),
        );
        let panel = panel.expect("a panel");
        assert_eq!(panel.title, ObjectKind::Bunker.def().name);
        let hp = sim.object(ObjectId(1)).unwrap().hp.unwrap();
        (
            panel
                .body
                .iter()
                .any(|line| *line == format!("HP {} / {}", hp.ceil(), max.ceil())),
            hp,
        )
    };
    assert_eq!(hp_line(&app), (true, max));
    let start = tick(&app);
    loop {
        let (live, hp) = hp_line(&app);
        assert!(live, "the live HP in tick {}", tick(&app));
        if hp < max {
            break;
        }
        assert!(tick(&app) < start + 400, "the Demolisher never hit the Bunker");
        app.update();
    }
    assert!(selectable(&app).contains(&1));
    assert_eq!(
        app.world().resource::<ControlStates>().selection(P1).len(),
        1,
        "still selected"
    );
    assert_ne!(tile_state(&app, 17, 7), VisibilityState::Visible, "its far part");
    assert!(!drawn(&mut app, 1));
}

/// Verification (c)'s position: player 2's Peacekeeper stands with its west edge 7 gu east of the Rocketman, on tile
/// (17, 5), whose centre lies 7.5 gu away: not Visible, under the fog layer. The Peacekeeper is drawn live and whole:
/// its visual shows, standing on the fog layer as every object does. Auto-targeting is off, so that it stays.
#[test]
fn a_peacekeeper_seen_by_its_edge_is_drawn_whole_over_the_fog() {
    let mut app = game();
    without_auto_targeting(&mut app);
    spawn_at(&mut app, ObjectKind::Rocketman, P1, SpawnAt::Point(ROCKETMAN_AT)); // 1
    let pk = ROCKETMAN_AT + Vec2::new(gu(ROCKETMAN_SIGHT) + peacekeeper_half(), 0.0);
    spawn_at(&mut app, ObjectKind::Peacekeeper, P2, SpawnAt::Point(pk)); // 2
    app.update();
    assert_eq!(TilePos::containing(pk), TilePos::new(17, 5));
    assert_ne!(tile_state(&app, 17, 5), VisibilityState::Visible);
    assert_eq!(fog_alpha(&app, 17, 5), byte(UNEXPLORED_ALPHA), "under the fog layer");
    assert!(drawn(&mut app, 2), "drawn");
    assert!(selectable(&app).contains(&2), "selectable");
}

/// Verification (d)'s position: the Rocketman attacks the Peacekeeper, which is moved back and forth across the edge
/// of its sight, its west edge 16 su inside the Rocketman's 7 gu for 3 ticks, then 16 su beyond for 3 (fewer than
/// `FOG_DELAY_TICKS`), four times: it is drawn at every tick. Moved 2 gu beyond, it is drawn to the end of the
/// `FOG_DELAY_TICKS`-th tick after the last whose end found its edge within 7 gu, and not from the next.
#[test]
fn a_peacekeeper_moved_across_the_edge_is_drawn_with_no_gap() {
    let mut app = game();
    without_auto_targeting(&mut app);
    spawn_at(&mut app, ObjectKind::Rocketman, P1, SpawnAt::Point(ROCKETMAN_AT)); // 1
    let inside = ROCKETMAN_SIGHT - 16.0 / gu(1.0);
    let pk = ROCKETMAN_AT + Vec2::new(gu(inside) + peacekeeper_half(), 0.0);
    spawn_at(&mut app, ObjectKind::Peacekeeper, P2, SpawnAt::Point(pk)); // 2
    app.update();
    order(&mut app, P1, 1, OrderKind::Attack(ObjectId(2)));
    app.update();
    assert!(drawn(&mut app, 2));
    let mut last_reached = tick(&app);
    for _ in 0..4 {
        for edge_at in [ROCKETMAN_SIGHT + 16.0 / gu(1.0), inside] {
            put_peacekeeper(&mut app, edge_at);
            for _ in 0..3 {
                app.update();
                if edge(&app, 1, 2) <= ROCKETMAN_SIGHT {
                    last_reached = tick(&app);
                }
                assert!(drawn(&mut app, 2), "drawn in tick {}", tick(&app));
            }
        }
    }
    put_peacekeeper(&mut app, ROCKETMAN_SIGHT + 2.0);
    loop {
        app.update();
        let now = tick(&app);
        assert!(now < last_reached + 4 * FOG_DELAY_TICKS, "never dropped out");
        if edge(&app, 1, 2) <= ROCKETMAN_SIGHT {
            last_reached = now;
        }
        let seen = now - last_reached <= FOG_DELAY_TICKS;
        assert_eq!(
            drawn(&mut app, 2),
            seen,
            "in tick {now}, {} after its edge left",
            now - last_reached
        );
        if !seen {
            break;
        }
    }
}
