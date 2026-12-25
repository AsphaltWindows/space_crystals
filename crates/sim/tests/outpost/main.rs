//! The Prospector and the Outpost (`factions/gdo/units/prospector.md`, `factions/gdo/structures/outpost.md`), through
//! the gate. One test binary:
//! - `train`: the Factory's E trains the Prospector for 200 Space Crystals and 8 Supplies in 800 frames behind Advanced
//!   Mechanics, refunding both on a cancel, and is refused without it or with 7 Supplies;
//! - `site`: the Prospector drives to its site and becomes the Outpost; the build area grows by 6 grid units round the
//!   Outpost once it stands, not while it deploys, and its Power -10 counts from completion;
//! - `stats`: their HP, armour and sight, and the Prospector's Unit Control, freed at its deploy's first frame, after
//!   its turn to the site's Side B.
//!
//! Auto-targeting is off (`TestSim::without_auto_targeting`), so that only orders act.

mod site;
mod stats;
mod train;

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand, PlayerId, Reject, SpawnAt, TilePos};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

/// What the gate says to player 1's `command` now (`Sim::validate`).
fn gate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

/// `scenario` started with auto-targeting off and 5000 Space Crystals and `supplies` Supplies for player 1 in tick 1,
/// which has run.
fn started(scenario: ScenarioBuilder, supplies: u32) -> TestSim {
    let mut t = scenario.start();
    t.without_auto_targeting();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 5000,
            supplies,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t.run_until(1);
    t
}

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

/// Both players play the GDO on a flat 50 × 40 map, each with a Deployment Center: player 1's at tile (2, 2).
fn base() -> ScenarioBuilder {
    ScenarioBuilder::new(&flat(50, 40))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(2, 2))
        .spawn(ObjectKind::DeploymentCenter, Some(P2), tile(44, 34))
}
