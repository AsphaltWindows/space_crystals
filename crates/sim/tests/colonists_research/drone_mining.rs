//! The Drone's mining time per resource, and the Colonists' one-offs Plasma Drills and Compact Storage
//! (`factions/colonists/units/drone.md > Gathering`, `factions/colonists/structures/fusion_core.md > Research > Plasma
//! Drills`, `factions/colonists/structures/structural_analyzer.md > Research > Compact Storage`): a full load's mining
//! time follows its size, a patch's smaller last load takes a full load's (`systems/mechanics/gathering.md > Last load
//! of a patch`), both fixed as its mining starts. The techs are granted (`TestSim::grant_at`).

use sc_sim::orders::state::{Behaviour, GatherPhase};
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Faction, ObjectId, ObjectKind, OrderKind, SimEvent, SpawnAt, SpawnSettings, Tech, Tick, TilePos};

use ObjectKind::{Agent, Drone, EgressNode, Recruit, Storage, Tunnel};
use Tech::{CompactStorage, PlasmaDrills};

use super::{P1, P2};

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

fn centre(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Point(TilePos::new(x, y).center())
}

fn patch_of(amount: u32) -> SpawnSettings {
    SpawnSettings::CrystalPatch {
        starting_amount: amount,
    }
}

/// Player 1's patch of `amount` (1), Egress Node (2) and Drone (3), the patch 2 grid units from the node
/// (`tests/gathering`' reference trip), on a map where player 2 plays `faction2`.
fn field(amount: u32, faction2: Faction) -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(40); 24].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, faction2)
        .spawn_with(patch_of(amount), tile(5, 2))
        .spawn(EgressNode, Some(P1), tile(5, 5))
        .spawn(Drone, Some(P1), centre(5, 4))
}

/// [`field`] with a patch of 1500, player 1's `techs` granted and its Drone sent to the patch, at tick 1.
fn drone_with(amount: u32, techs: &[Tech]) -> TestSim {
    let mut t = field(amount, Faction::Colonists).start();
    for &tech in techs {
        t.grant_at(1, P1, tech);
    }
    t.order_at(1, P1, &[id(3)], OrderKind::Gather(id(1)), false);
    t
}

fn is_mining(t: &TestSim, n: u32) -> bool {
    let orders = t.sim().object(id(n)).and_then(|o| o.orders.as_ref());
    matches!(
        orders.and_then(|orders| orders.current.as_ref()).map(|active| &active.state),
        Some(Behaviour::Gather(gather)) if matches!(gather.phase, GatherPhase::Mining { .. })
    )
}

/// Steps until `done` holds, at most `limit` ticks, and returns the tick it first held in.
fn run_to(t: &mut TestSim, limit: Tick, what: &str, done: impl Fn(&TestSim) -> bool) -> Tick {
    for _ in 0..limit {
        t.step();
        if done(t) {
            return t.sim().tick();
        }
    }
    panic!("{what}: not within {limit} ticks");
}

/// The tick worker `n`, not mining now, next begins to mine in.
fn begins(t: &mut TestSim, n: u32) -> Tick {
    run_to(t, 1200, "it mines", |t| is_mining(t, n))
}

/// The load worker `n` is mining since `began`, as it ends: its frames, the one it began in included (the recipe
/// timing: `economy::gathering`), and its size.
fn ends(t: &mut TestSim, n: u32, began: Tick) -> (Tick, u32) {
    let end = run_to(t, 400, "its load", |t| !is_mining(t, n));
    let load = t.sim().object(id(n)).and_then(|o| o.worker).expect("a worker").load;
    (end - began + 1, load)
}

/// Worker `n`'s next load: its frames and its size.
fn next_load(t: &mut TestSim, n: u32) -> (Tick, u32) {
    let began = begins(t, n);
    ends(t, n, began)
}

/// What worker `n` has delivered so far, load by load.
fn delivered(t: &TestSim, n: u32) -> Vec<u32> {
    (t.events().iter())
        .filter_map(|(_, e)| match e {
            SimEvent::ResourcesDelivered { worker, amount, .. } if *worker == id(n) => Some(*amount),
            _ => None,
        })
        .collect()
}

/// Runs until worker `n` has delivered `loads` loads, and returns them.
fn deliveries(t: &mut TestSim, n: u32, loads: usize) -> Vec<u32> {
    run_to(t, 800, "its deliveries", |t| delivered(t, n).len() >= loads);
    delivered(t, n)
}

/// `factions/colonists/units/drone.md > Gathering`, the change's Verification, at 32 frames a second: 8 in 64 frames;
/// 8 in 50 after Plasma Drills; 10 in 80 after Compact Storage alone; 10 in 63 with both (6.25 frames a resource, 62.5
/// rounded up to whole frames). Each trip delivers its load.
#[test]
fn a_drone_mines_8_in_32_frames_25_with_plasma_drills_and_10_in_40_with_compact_storage_32_with_both() {
    let cases: [(&[Tech], (Tick, u32)); 4] = [
        (&[], (64, 8)),
        (&[PlasmaDrills], (50, 8)),
        (&[CompactStorage], (80, 10)),
        (&[PlasmaDrills, CompactStorage], (63, 10)),
    ];
    for (techs, load) in cases {
        let mut t = drone_with(1500, techs);
        assert_eq!(next_load(&mut t, 3), load, "{techs:?}: the first load");
        assert_eq!(next_load(&mut t, 3), load, "{techs:?}: the second");
        assert_eq!(deliveries(&mut t, 3, 2), [load.1; 2], "{techs:?}");
    }
}

/// `factions/colonists/units/drone.md > Gathering`: a load being mined as either completes keeps its size and time; the
/// next load has the new ones.
#[test]
fn a_load_being_mined_as_the_research_completes_keeps_its_size_and_time() {
    let mut t = drone_with(1500, &[]);
    let began = begins(&mut t, 3);
    t.grant_at(began + 20, P1, PlasmaDrills);
    t.grant_at(began + 20, P1, CompactStorage);
    assert_eq!(ends(&mut t, 3, began), (64, 8), "the load under way");
    assert_eq!(next_load(&mut t, 3), (63, 10), "the next");
    assert_eq!(deliveries(&mut t, 3, 2), [8, 10]);
}

/// A patch's last 3 take as long as a whole load at the Drone's researches, unresearched 32 frames, 25 after Plasma
/// Drills, 40 after Compact Storage alone and 32 after both, and not 3 times the time per resource (12 frames, 10
/// after Plasma Drills), which sets only a whole load's length (`systems/mechanics/gathering.md > Last load of a
/// patch`, `factions/colonists/units/drone.md > Gathering`).
#[test]
fn a_patch_with_3_left_gives_a_load_of_3_in_a_full_loads_32_25_40_and_32_frames() {
    let cases: [(&[Tech], Tick); 4] = [
        (&[], 64),
        (&[PlasmaDrills], 50),
        (&[CompactStorage], 80),
        (&[PlasmaDrills, CompactStorage], 63),
    ];
    for (techs, ticks) in cases {
        let mut t = drone_with(3, techs);
        assert_eq!(next_load(&mut t, 3), (ticks, 3), "{techs:?}");
        assert_eq!(deliveries(&mut t, 3, 1), [3], "{techs:?}");
    }
}

/// The techs are their owner's: player 2's Drone, beside player 1's that has both, mines 8 in 32.
#[test]
fn the_other_players_drones_mine_as_before() {
    let mut t = field(1500, Faction::Colonists)
        .spawn_with(patch_of(1500), tile(25, 2))
        .spawn(EgressNode, Some(P2), tile(25, 5))
        .spawn(Drone, Some(P2), centre(25, 4))
        .start();
    t.grant_at(1, P1, PlasmaDrills);
    t.grant_at(1, P1, CompactStorage);
    t.order_at(1, P1, &[id(3)], OrderKind::Gather(id(1)), false);
    t.order_at(1, P2, &[id(6)], OrderKind::Gather(id(4)), false);
    assert_eq!(next_load(&mut t, 6), (64, 8));
    assert_eq!(deliveries(&mut t, 6, 1), [8]);
    assert_eq!(delivered(&t, 3)[0], 10, "player 1's");
}

/// Only the Drone's mining: a Recruit's and an Agent's loads, their owner holding both techs, keep their sizes and
/// times (`factions/cults/units/recruit.md > Gathering`, `factions/syndicate/units/agent.md > Gathering`): 2 in 32
/// frames, and 50 in 64.
#[test]
fn a_recruits_and_an_agents_loads_stay_as_they_were() {
    let cases = [
        (Faction::Cults, Recruit, Storage, (32, 2)),
        (Faction::Syndicate, Agent, Tunnel, (128, 50)),
    ];
    for (faction, worker, drop_off, load) in cases {
        // Player 2's patch (4), drop-off (5) and worker (6), in `tests/recruit_gathering`' and `tests/agent_gathering`'
        // geometry.
        let builder = field(1500, faction).spawn_with(patch_of(1500), tile(26, 3));
        let builder = match worker {
            Recruit => builder.spawn(drop_off, Some(P2), tile(26, 5)),
            _ => builder.spawn(drop_off, Some(P2), tile(20, 1)),
        };
        let mut t = builder.spawn(worker, Some(P2), centre(26, 10)).start();
        t.grant_at(1, P2, PlasmaDrills);
        t.grant_at(1, P2, CompactStorage);
        t.order_at(1, P2, &[id(6)], OrderKind::Gather(id(4)), false);
        assert_eq!(next_load(&mut t, 6), load, "{worker:?}");
        assert_eq!(next_load(&mut t, 6), load, "{worker:?}: the second");
        assert_eq!(deliveries(&mut t, 6, 2), [load.1; 2], "{worker:?}");
    }
}
