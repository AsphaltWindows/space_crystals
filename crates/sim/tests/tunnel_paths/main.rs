//! A Tunnel's two paths are as wide as its tier (`factions/syndicate/tunnels.md > Tunnel > Look by tier`), in a test
//! program of its own, as `rules.rs`'s: a vehicle about 68 su wide is a unit's size the built-in defs don't have yet,
//! so it is given by a SetRules in the game's first tick, and the rules a game reads are the process's
//! (`sc_sim::ruleset`).
//!
//! At Tier 2 the vehicle, too wide for the 64 su of a Tier 1 path, goes in by the entry path and comes out by the exit
//! path without its box ever crossing into the other path's half of Side A. (Infantry going in one at a time through
//! the wider paths: `tunnel_network/crowds.rs`, whose Guards file in through the entry path at any tier.)

use sc_sim::defs::TRANSIT_DELAY_TICKS;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, Footprint, ObjectId, ObjectKind, OrderKind, PlayerId, Ruleset, SimEvent, SpawnAt,
    TilePos, TunnelCommand, Vec2,
};

const P1: PlayerId = PlayerId(1);
const TUNNEL: ObjectId = ObjectId(1);
const VEHICLE: ObjectId = ObjectId(2);
const KIND: ObjectKind = ObjectKind::LaserBattery;
/// The vehicle's width and length, su: 4 su more than a Tier 1 path is wide, 28 su less than a Tier 2 one.
const SIZE_SU: f32 = 68.0;
/// The Tunnel's Side A line and middle: it covers tiles (12, 10) to (15, 13), facing north.
const SIDE_Y: f32 = 640.0;
const MIDDLE_X: f32 = 896.0;

/// Whether the vehicle's box at `pos` lies wholly on the side of the middle `half` is on (`-1.0` west, the entry path's
/// half, `1.0` east, the exit path's).
fn on_side(pos: Vec2, side: f32) -> bool {
    (pos.x - MIDDLE_X) * side - SIZE_SU / 2.0 >= 0.0
}

#[test]
fn a_vehicle_too_wide_for_a_square_goes_in_and_out_by_its_own_path_at_tier_2() {
    let mut rules = Ruleset::builtin();
    rules.defs.get_mut(KIND).footprint = Footprint::Silhouette { w: SIZE_SU, h: SIZE_SU };
    let mut t = ScenarioBuilder::new(&vec![".".repeat(30); 22].join("\n"))
        .faction(P1, Faction::Syndicate)
        .faction(PlayerId(2), Faction::Syndicate)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .start();
    t.without_auto_targeting()
        .debug_at(1, DebugCommand::SetRules(Box::new(rules)))
        .debug_at(1, DebugCommand::SetTier { id: TUNNEL, tier: 2 })
        .debug_at(
            1,
            DebugCommand::Spawn {
                kind: KIND,
                owner: Some(P1),
                at: SpawnAt::Point(Vec2::new(MIDDLE_X - 48.0, SIDE_Y - 300.0)),
                orientation: Default::default(),
            },
        )
        .at(
            3,
            P1,
            Command::Order {
                units: vec![VEHICLE],
                kind: OrderKind::Enter(TUNNEL),
                queue: false,
            },
        );
    let pos = |t: &TestSim| t.sim().object(VEHICLE).map(|o| o.pos);
    // In: its box stays in the entry path's half, west of the middle, the whole way.
    let mut tick = 0;
    while tick < 3 || t.sim().object(VEHICLE).is_some() {
        t.step();
        tick += 1;
        assert!(tick < 600, "it goes in");
        if let Some(at) = pos(&t) {
            assert!(on_side(at, -1.0), "on the entry half at tick {tick}: {at}");
        }
    }
    let entered = t.sim().tick();
    assert!(t.sim().object(VEHICLE).is_none(), "inside, at tick {entered}");
    // Out: after the transit delay it appears on the exit path, its box in the exit path's half, and walks out.
    t.at(
        entered + TRANSIT_DELAY_TICKS,
        P1,
        Command::Tunnel {
            tunnel: TUNNEL,
            command: TunnelCommand::Eject { kind: KIND },
        },
    );
    while t.sim().tick() < entered + TRANSIT_DELAY_TICKS {
        t.step();
    }
    let mut came_out = false;
    while t.sim().tick() < entered + TRANSIT_DELAY_TICKS + 400 {
        t.step();
        if let Some(at) = pos(&t) {
            came_out = true;
            assert!(on_side(at, 1.0), "on the exit half at tick {}: {at}", t.sim().tick());
        }
    }
    assert!(came_out, "it came out");
    let out = t
        .events()
        .iter()
        .any(|(_, e)| matches!(e, SimEvent::LeftNetwork { unit, .. } if *unit == VEHICLE));
    assert!(out, "a LeftNetwork event");
}
