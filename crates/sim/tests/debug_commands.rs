//! `Command::Debug`: valid commands take effect, invalid ones are ignored without a panic
//! (`docs/architecture/commands-events-replays.md > Commands, events and replays`).

use sc_sim::scenario::DEFAULT_STARTING_AMOUNT;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject, ResourceState, SimEvent,
    SpawnAt, TilePos, Vec2, underground,
};

/// 6 × 4 tiles, 384 × 256 su, with a low hill on the south edge whose top is corner (3, 4).
const MAP: &str = "
    ......
    ...~~.
    ......
    ......

    0000000
    0000000
    0000000
    0000000
    0001000
";

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

fn spawn(kind: ObjectKind, owner: Option<PlayerId>, at: SpawnAt) -> DebugCommand {
    DebugCommand::Spawn {
        kind,
        owner,
        at,
        orientation: Default::default(),
    }
}

fn ids(t: &TestSim) -> Vec<u32> {
    t.sim().objects().map(|o| o.id.0).collect()
}

#[test]
fn spawn_creates_objects_with_ascending_ids_and_events() {
    let mut t = ScenarioBuilder::new(MAP).start();
    t.debug_at(1, spawn(ObjectKind::CrystalPatch, None, tile(0, 3)));
    t.debug_at(1, spawn(ObjectKind::SupplyDeliveryStation, None, tile(4, 2)));
    t.step();
    let sim = t.sim();
    assert_eq!(
        sim.events(),
        [SimEvent::Spawned(ObjectId(1)), SimEvent::Spawned(ObjectId(2))]
    );

    let patch = sim.object(ObjectId(1)).unwrap();
    assert_eq!(
        (patch.kind, patch.owner, patch.hp),
        (ObjectKind::CrystalPatch, None, None)
    );
    assert_eq!(
        (patch.pos, patch.prev_pos),
        (Vec2::new(32.0, 224.0), Vec2::new(32.0, 224.0))
    );
    let placement = patch.placement.unwrap();
    assert_eq!((placement.origin, placement.w, placement.h), (TilePos::new(0, 3), 1, 1));
    let remaining = DEFAULT_STARTING_AMOUNT;
    assert_eq!(patch.resource, Some(ResourceState::CrystalPatch { remaining }));

    let station = sim.object(ObjectId(2)).unwrap();
    assert_eq!(station.pos, Vec2::new(320.0, 192.0));
    let placement = station.placement.unwrap();
    assert_eq!((placement.origin, placement.w, placement.h), (TilePos::new(4, 2), 2, 2));
}

#[test]
fn invalid_spawns_are_ignored() {
    let mut t = ScenarioBuilder::new(MAP).start();
    let patch = ObjectKind::CrystalPatch;
    let station = ObjectKind::SupplyDeliveryStation;
    let invalid = [
        // `core/map.md > Resource`: resources are never owned, by a player or anyone else.
        spawn(patch, Some(PlayerId(1)), tile(0, 0)),
        spawn(patch, Some(PlayerId(9)), tile(0, 0)),
        // Tile-based types need a tile location.
        spawn(patch, None, SpawnAt::Point(Vec2::new(32.0, 32.0))),
        // Footprints must lie entirely on the map.
        spawn(patch, None, tile(-1, 0)),
        spawn(patch, None, tile(0, -1)),
        spawn(patch, None, tile(6, 0)),
        spawn(patch, None, tile(0, 4)),
        spawn(station, None, tile(5, 0)),
        spawn(station, None, tile(0, 3)),
        spawn(station, None, tile(i32::MAX, i32::MAX)),
        spawn(station, None, tile(i32::MIN, i32::MIN)),
        spawn(station, None, tile(i32::MAX, 0)),
        // `core/map.md > Elevation > Map resources only on flat terrain`: the hill's slopes.
        spawn(patch, None, tile(2, 3)),
        spawn(station, None, tile(2, 2)),
    ];
    for (i, command) in invalid.into_iter().enumerate() {
        t.debug_at(i as u32 + 1, command);
    }
    let end = t.sim().tick() + 14;
    t.run_until(end);
    assert!(t.events().is_empty(), "{:?}", t.events());
    assert!(ids(&t).is_empty());
    // Rejected spawns use up no ids.
    t.debug_at(15, spawn(patch, None, tile(5, 3)));
    t.step();
    assert_eq!(ids(&t), [1]);
}

#[test]
fn remove_deletes_once_and_ignores_unknown_ids() {
    let mut t = ScenarioBuilder::new(MAP)
        .spawn(ObjectKind::CrystalPatch, None, tile(0, 0))
        .spawn(ObjectKind::CrystalPatch, None, tile(1, 0))
        .start();
    t.debug_at(1, DebugCommand::Remove { id: ObjectId(1) });
    t.step();
    assert_eq!(t.sim().events(), [SimEvent::Removed(ObjectId(1))]);
    assert_eq!(ids(&t), [2]);

    for id in [1, 0, 3, 99, u32::MAX] {
        t.debug_at(2, DebugCommand::Remove { id: ObjectId(id) });
    }
    t.step();
    assert!(t.sim().events().is_empty());
    assert_eq!(ids(&t), [2]);

    // Ids are never reused.
    t.debug_at(3, spawn(ObjectKind::CrystalPatch, None, tile(0, 0)));
    t.step();
    assert_eq!(ids(&t), [2, 3]);
}

#[test]
fn set_position_ignores_tile_objects_unknown_ids_and_bad_points() {
    let mut t = ScenarioBuilder::new(MAP)
        .spawn(ObjectKind::CrystalPatch, None, tile(2, 2))
        .start();
    let before: Vec<_> = t.sim().objects().cloned().collect();
    let commands = [
        // Tile-based objects keep their placement (units arrive in M1).
        (1, Vec2::new(100.0, 100.0)),
        (1, Vec2::new(f32::NAN, 100.0)),
        // Unknown ids.
        (0, Vec2::new(100.0, 100.0)),
        (2, Vec2::new(100.0, 100.0)),
        (u32::MAX, Vec2::new(f32::INFINITY, f32::NAN)),
    ];
    for (id, pos) in commands {
        t.debug_at(1, DebugCommand::SetPosition { id: ObjectId(id), pos });
    }
    t.step();
    let after: Vec<_> = t.sim().objects().cloned().collect();
    assert_eq!(after, before);
    assert!(t.sim().events().is_empty());
}

#[test]
fn commands_apply_in_order_within_a_tick() {
    let mut t = ScenarioBuilder::new(MAP).start();
    t.debug_at(1, spawn(ObjectKind::CrystalPatch, None, tile(0, 0)));
    t.debug_at(1, DebugCommand::Remove { id: ObjectId(1) });
    t.debug_at(1, spawn(ObjectKind::CrystalPatch, None, tile(0, 0)));
    t.step();
    let events = [
        SimEvent::Spawned(ObjectId(1)),
        SimEvent::Removed(ObjectId(1)),
        SimEvent::Spawned(ObjectId(2)),
    ];
    assert_eq!(t.sim().events(), events);
    assert_eq!(ids(&t), [2]);
}

/// A Surface under way reserves the unit's spot as the type it surfaces into, which it becomes there with no other
/// check (`sc_sim::underground::reserved_as`), so a teleport is checked as that type (`docs/movement.md > 3`): onto a
/// cliff, which the burrowed type may drive under but the surfaced one can't stand on, refused; onto plain ground,
/// taken. The spot it surfaces onto, one length ahead of it (`sc_sim::underground::surface_pos`), moves there, and the
/// unit comes up there.
#[test]
fn set_position_checks_a_surfacing_unit_as_the_type_it_surfaces_into() {
    // 8 × 4 tiles, flat, a cliff at tile (5, 1).
    const CLIFF_MAP: &str = "
        ........
        .....c..
        ........
        ........

        000000000
        000000000
        000000000
        000000000
        000000000
    ";
    let (p1, id) = (PlayerId(1), ObjectId(1));
    let (burrowed, into) = (
        ObjectKind::SubterraneanTransportBurrowed,
        ObjectKind::SubterraneanTransport,
    );
    let mut t = ScenarioBuilder::new(CLIFF_MAP)
        .spawn(burrowed, Some(p1), SpawnAt::Point(Vec2::new(96.0, 160.0)))
        .start();
    t.check_invariants(true);
    t.order_at(1, p1, &[id], OrderKind::VehicleDeploy { into }, false);
    t.run(3);
    assert!(underground::reserves(t.sim().object(id).expect("the Transport")));
    let debug = |command| PlayerCommand {
        player: p1,
        command: Command::Debug(command),
    };
    let teleport = |pos| debug(DebugCommand::SetPosition { id, pos });
    let (cliff, plain) = (Vec2::new(352.0, 96.0), Vec2::new(160.0, 160.0));
    assert_eq!(
        t.sim()
            .validate(&debug(spawn(burrowed, Some(p1), SpawnAt::Point(cliff)))),
        Ok(())
    );
    assert_eq!(
        t.sim().validate(&debug(spawn(into, Some(p1), SpawnAt::Point(cliff)))),
        Err(Reject::Blocked)
    );
    assert_eq!(t.sim().validate(&teleport(cliff)), Err(Reject::Blocked));
    assert_eq!(t.sim().validate(&teleport(plain)), Ok(()));
    let next = t.sim().tick() + 1;
    t.at(next, p1, teleport(plain).command);
    while t.sim().object(id).expect("the Transport").kind == burrowed {
        assert!(t.sim().tick() < next + 96, "up after its surfacing time");
        t.step();
    }
    let up = t.sim().object(id).expect("the Transport");
    assert_eq!((up.kind, up.pos), (into, plain));
}
