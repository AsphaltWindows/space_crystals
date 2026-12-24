//! The Bunker and the First Aid Tent (`factions/gdo/structures/bunker.md`, `factions/gdo/structures/first_aid_tent.md`)
//! and how a Field Engineer builds them (`factions/gdo/units/field_engineer.md > Building`), through the gate, one
//! test binary:
//! - `building`: one Engineer per site; the price paid on the order and refunded in full before the start; the
//!   Engineer inside, out of reach, the site from 10% HP; out through the Bunker's door or at the Tent's edge, idle;
//!   out at the centre, the cost lost, when the site is destroyed, and with 75% back when it is cancelled;
//! - `garrison`: four GDO infantry in through the door, no more and no other faction's; a shielded Peacekeeper lowers
//!   its shield; the occupants' own weapons with the range bonus, no abilities; untargetable, counted, out alive
//!   when it falls; Eject All.
//!
//! The Tent's healing is `sc_sim`'s unit tests' (`sim/tests/healing.rs`). Every test runs under the invariants of
//! `TestSim`, and the garrison's check that no reference to a unit inside is left behind.

mod building;
mod garrison;

use sc_sim::testing::{ScenarioBuilder, TestSim, dangling_references};
use sc_sim::{
    BuildingOrientation, Command, ConstructionCommand, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind,
    PlayerCommand, PlayerId, Reject, SimEvent, SpawnAt, Tick, TilePos, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const BUNKER: ObjectKind = ObjectKind::Bunker;
const TENT: ObjectKind = ObjectKind::FirstAidTent;
const ENGINEER: ObjectKind = ObjectKind::FieldEngineer;

/// The Bunker's or the Tent's footprint in these tests: tiles (12, 10) to (13, 11), x 768..896 and y 640..768.
const ORIGIN: TilePos = TilePos::new(12, 10);
const LO: Vec2 = Vec2::new(768.0, 640.0);
const HI: Vec2 = Vec2::new(896.0, 768.0);
/// Its centre.
const CENTRE: Vec2 = Vec2::new(832.0, 704.0);
/// The Bunker's door there, unturned (SymmetryType AAAB, B on the left): the middle of its west side.
const DOOR: Vec2 = Vec2::new(768.0, 704.0);
/// An infantry unit's half extents, its radius both ways (`systems/units.md > Unit > Silhouette`: the Peacekeeper's,
/// the Field Engineer's).
const HALF: Vec2 = Vec2::splat(sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0);
/// Space units in a grid unit.
const GU: f32 = 64.0;
/// Player 1's Space Crystals at the start of [`gdo`].
const BANK: u32 = 1000;

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

/// Both players play the GDO on a flat 30 × 22 map, each with a Deployment Center far from [`ORIGIN`] (objects 1 and
/// 2), and `more`; player 1 has [`BANK`] Space Crystals from tick 1.
fn gdo(more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    gdo_with(true, more)
}

/// [`gdo`], with auto-targeting on from the start if `auto_targeting`, off if not.
fn gdo_with(auto_targeting: bool, more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    let scenario = ScenarioBuilder::new(&flat(30, 22))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(1, 1))
        .spawn(ObjectKind::DeploymentCenter, Some(P2), tile(25, 17));
    let mut t = more(scenario).start();
    if !auto_targeting {
        t.without_auto_targeting();
    }
    let bank = DebugCommand::SetResources {
        player: P1,
        crystals: BANK,
        supplies: 10,
        alloys: 0,
        essence: 0,
        flux: 0,
    };
    t.debug_at(1, bank);
    t.run_until(1);
    t
}

fn order(units: &[ObjectId], kind: OrderKind) -> Command {
    Command::Order {
        units: units.to_vec(),
        kind,
        queue: false,
    }
}

fn validate(t: &TestSim, player: PlayerId, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player, command })
}

fn crystals(t: &TestSim) -> u32 {
    t.sim().player(P1).expect("in the game").crystals
}

/// The units inside `building`, longest inside first.
fn inside(t: &TestSim, building: ObjectId) -> Vec<ObjectId> {
    t.sim().held_in(building).iter().map(|held| held.object.id).collect()
}

/// Whether unit `unit` is on the map with no order.
fn idle(t: &TestSim, unit: ObjectId) -> bool {
    (t.sim().object(unit)).is_some_and(|o| o.orders.as_ref().is_some_and(|orders| orders.is_idle()))
}

/// One tick, then: nothing names a unit that left the map.
fn step_checked(t: &mut TestSim) {
    t.step();
    assert_eq!(
        dangling_references(t.sim()),
        [],
        "tick {}\n{}",
        t.sim().tick(),
        t.ascii(None)
    );
}

/// [`step_checked`] for `ticks` more ticks.
fn run_for(t: &mut TestSim, ticks: Tick) {
    let until = t.sim().tick() + ticks;
    while t.sim().tick() < until {
        step_checked(t);
    }
}

/// Steps until `done`, at most `ticks` more ticks.
fn step_until(t: &mut TestSim, ticks: Tick, what: &str, done: impl Fn(&TestSim) -> bool) {
    let end = t.sim().tick() + ticks;
    while !done(t) {
        assert!(
            t.sim().tick() < end,
            "{what}: not by tick {end}\n{}",
            t.ascii(Some(CENTRE))
        );
        step_checked(t);
    }
}
