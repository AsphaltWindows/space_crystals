//! The Syndicate's research with the real data (`factions/syndicate/overview.md > Research`), through the gate, one
//! test binary's module:
//! - `queue`: each research expansion queues each of its technologies, paid, and a cancel refunds it in full;
//! - `tiers`: a line's level 2 wants a finished Tier 2 Tunnel and its level 3 a finished Tier 3 one, a Tunnel still
//!   upgrading counting at the tier it has, a weapon line's and an armour line's alike; Premonition wants a Tier 3
//!   Tunnel; losing the Tunnel after the level is queued cancels nothing;
//! - `amounts`: each unit's and the Laser Turret's own amounts on the five lines, as defs and as a shot or an armour read;
//! - `one_offs`: each one-off is refused without each building it needs and queueable with them, and Urgency, Reserve
//!   Boosters and Wide-Field Optics need nothing beyond their building.
//!
//! What each technology changes is in the game only for the units' own amounts (`amounts`). Every test runs under the invariants of `TestSim`.

mod amounts;
mod one_offs;
mod queue;
mod tiers;

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand, PlayerId, ProductionCommand, Reject, SimEvent,
    SpawnAt, Tech, Tick, TilePos, TunnelCommand,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const TUNNEL: ObjectKind = ObjectKind::Tunnel;

/// Player 1's Tunnel that holds its expansions, at Tier 1 throughout, on tiles (12, 10) to (15, 13): its Tier 1 area
/// is (10, 8) to (17, 15).
#[allow(dead_code)]
const T1: ObjectId = ObjectId(1);
/// Player 1's Tunnel whose tier the tests set, upgrade and take away, on tiles (32, 10) to (35, 13).
const T2: ObjectId = ObjectId(2);

/// The research expansions (`factions/syndicate/structures/*.md > Research`).
const LABS: [ObjectKind; 5] = [
    ObjectKind::OpticsLab,
    ObjectKind::ChemicalPlant,
    ObjectKind::Forge,
    ObjectKind::NullChamber,
    ObjectKind::OrbitalCommand,
];
/// The other buildings the one-offs need (`factions/syndicate/structures/optics_lab.md > Research > Level
/// requirements`, `factions/syndicate/structures/chemical_plant.md > Research`).
const OTHERS: [ObjectKind; 3] = [
    ObjectKind::Vault,
    ObjectKind::VehicleAssembly,
    ObjectKind::AerospaceAssembly,
];

/// Where [`T1`]'s expansions stand, in its Tier 1 area, clear of its Side A's paths to the north: the origin of each.
const SPOTS: [(i32, i32); 8] = [
    (10, 8),
    (16, 8),
    (10, 10),
    (16, 10),
    (10, 12),
    (16, 12),
    (10, 14),
    (16, 14),
];

/// An upgrade's frames (`factions/syndicate/tunnels.md > Cost Scaling > Upgrade Costs`).
const UPGRADE_FRAMES: Tick = 960;
/// A level 2's research time, the longest a test waits on (`factions/syndicate/structures/optics_lab.md > Research >
/// Costs`).
const LEVEL_2_FRAMES: Tick = 2400;
const BANK: u32 = 10_000;
const SUPPLIES: u32 = 100;

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

/// Player 1, the Syndicate, on a flat 48 × 24 map: [`T1`] and [`T2`], then `kinds`, finished, each at the next of
/// [`SPOTS`]; player 2 the GDO. Started with auto-targeting off, [`BANK`] Space Crystals and [`SUPPLIES`] Supplies for
/// player 1 and [`T2`] set to `tier`, all in tick 1, which has run.
fn game(kinds: &[ObjectKind], tier: u8) -> TestSim {
    let mut scenario = ScenarioBuilder::new(&flat(48, 24))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(TUNNEL, Some(P1), tile(12, 10))
        .spawn(TUNNEL, Some(P1), tile(32, 10));
    assert!(kinds.len() <= SPOTS.len());
    for (&kind, &(x, y)) in kinds.iter().zip(&SPOTS) {
        scenario = scenario.spawn(kind, Some(P1), tile(x, y));
    }
    let mut t = scenario.start();
    t.without_auto_targeting();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: BANK,
            supplies: SUPPLIES,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    if tier > 1 {
        t.debug_at(1, DebugCommand::SetTier { id: T2, tier });
    }
    t.run_until(1);
    t
}

/// Every building the research needs: the five labs and the three others.
fn everything() -> Vec<ObjectKind> {
    LABS.into_iter().chain(OTHERS).collect()
}

/// Player 1's `kind`, the only one.
fn of_kind(t: &TestSim, kind: ObjectKind) -> ObjectId {
    (t.sim().objects())
        .find(|o| o.kind == kind && o.owner == Some(P1))
        .map(|o| o.id)
        .unwrap_or_else(|| panic!("a {kind:?}"))
}

/// The lab's research of `tech` (its key).
fn research(lab: ObjectId, tech: Tech) -> Command {
    Command::Production {
        objects: vec![lab],
        command: ProductionCommand::Research(tech),
    }
}

/// What the gate says to player 1's research of `tech` at its `lab` now.
fn validate(t: &TestSim, lab: ObjectKind, tech: Tech) -> Result<(), Reject> {
    let command = research(of_kind(t, lab), tech);
    t.sim().validate(&PlayerCommand { player: P1, command })
}

/// Player 1's `command` in the next tick, which runs.
fn next(t: &mut TestSim, command: Command) {
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, command);
    t.run_until(tick);
}

/// Grants player 1 `tech` in the next tick, which runs.
fn grant(t: &mut TestSim, tech: Tech) {
    let tick = t.sim().tick() + 1;
    t.grant_at(tick, P1, tech);
    t.run_until(tick);
}

/// Sets [`T2`]'s tier in the next tick, without an upgrade's price or time.
fn set_tier(t: &mut TestSim, tier: u8) {
    next(t, Command::Debug(DebugCommand::SetTier { id: T2, tier }));
}

/// [`T2`]'s tier now.
fn tier(t: &TestSim) -> u8 {
    let tunnel = t.sim().object(T2).expect("T2 on the map");
    tunnel.tunnel.as_ref().expect("a Tunnel").tier
}

/// Upgrades [`T2`] (its Q) in the next tick: a few ticks on, still upgrading, it counts at its tier; runs until the
/// upgrade completes.
fn upgrade_t2(t: &mut TestSim, check_during: impl Fn(&TestSim)) {
    let to = tier(t) + 1;
    let upgrade = Command::Tunnel {
        tunnel: T2,
        command: TunnelCommand::Upgrade,
    };
    next(t, upgrade);
    let started = t.sim().tick();
    t.run_until(started + 20);
    assert_eq!(tier(t), to - 1, "upgrading");
    check_during(t);
    while tier(t) < to {
        assert!(t.sim().tick() < started + UPGRADE_FRAMES + 64, "T2 not at Tier {to}");
        t.step();
    }
}

/// Player 1's Space Crystals and Supplies.
fn bank(t: &TestSim) -> (u32, u32) {
    let p = t.sim().player(P1).expect("in the game");
    (p.crystals, p.supplies)
}

/// The research completed so far, as `(producer, tech)`.
fn completed(t: &TestSim) -> Vec<(ObjectId, Tech)> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::ResearchCompleted { producer, tech } => Some((producer, tech)),
            _ => None,
        })
        .collect()
}
