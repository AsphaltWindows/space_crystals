//! The Hand of Heaven (`factions/cults/units/hand_of_heaven.md`): the
//! Cults' tracked missile platform, built at the Junkyard of three Recruits (`factions/cults/structures/junkyard.md >
//! Production`), which aims by turning its hull, its launcher barely turning (20° in all), and fires a DoublyDisjointed
//! area missile out to 11 grid units, which flies a fixed 3 s. One test binary:
//! - `verification`: fired at a building 12 tiles away, it aims for 2 s (64 ticks),
//!   launches, and drives off at once on a Move, its Reload counting on; the missile lands 96 ticks later, 3 s, as one
//!   fired at MinRange and one at full Range do; a unit inside its MinRange of 3 tiles is never fired at: it backs off
//!   first; out of its front 20° it turns its hull until the target is within 10° of its heading, then aims and
//!   launches; one missile every 160 ticks at a target that stays in Range; its launcher crosses its 20° in about
//!   0.11 s; three centred Rocketman missiles kill a fresh one, or two from behind (a direct Artillery Rig shell's
//!   kill is ignored, short of its HP at its size);
//! - `hull`: stopped and facing 90° away from a building in range, it spins its hull until the building is within its
//!   launcher's arc, then aims, then fires; so it does for an Attack Ground at a point behind it;
//! - `blast`: the missile's 250 over its circle of 48 su: a 3x3 building covering it takes it all, less its armour, a
//!   lone light infantry about 19.8, the shooter's own units in the circle too (friendly fire), and a target that
//!   drives off in the missile's flight dodges it;
//! - `reveal`: fired from beyond the target's owner's sight, with a spotter, it is revealed to that owner when the
//!   missile lands, not at the launch;
//! - `production`: W at the Junkyard takes three free Recruits of the kind and 150 Space Crystals, and 320 ticks later
//!   one comes out a Hand of Heaven at full HP, the other two gone into it; with two inside W is refused; X refunds.
//!
//! Every `TestSim` game runs under the invariants, the tracked invariant S1 among them. Units are spawned directly,
//! with auto-targeting off, so that nobody fights but on orders.

mod blast;
mod hull;
mod production;
mod reveal;
mod verification;

use sc_sim::combat::AttackPhase;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{Faction, ObjectId, ObjectKind, OrderKind, PlayerId, SU_PER_GU, SimEvent, SpawnAt, Tick, TilePos, Vec2};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const HAND: ObjectKind = ObjectKind::HandOfHeaven;

/// `factions/cults/units/hand_of_heaven.md > Placeholder stats`: the launcher's timings, the missile's fixed flight,
/// blast radius, damage and ranges.
const AIM: Tick = sc_sim::units::secs(2.0);
const FIRING: Tick = sc_sim::units::secs(0.125);
const COOLDOWN: Tick = sc_sim::units::secs(0.25);
const RELOAD: Tick = sc_sim::units::secs(2.625);
const FLIGHT: Tick = sc_sim::units::secs(3.0);
const RADIUS: f32 = 48.0;
const DAMAGE: f32 = 250.0;
const RANGE: f32 = 11.0;
const MIN_RANGE: f32 = 3.0;

/// Twelve tiles, in space units.
const TWELVE_TILES: f32 = 12.0 * SU_PER_GU;

/// A flat `w` × `h` map of open tiles.
fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

/// The centre of tile `(x, y)`.
fn centre(x: i32, y: i32) -> Vec2 {
    TilePos::new(x, y).center()
}

fn point(at: Vec2) -> SpawnAt {
    SpawnAt::Point(at)
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

/// Both players play the Cults, on a flat `w` × `h` map.
fn cults(w: usize, h: usize) -> ScenarioBuilder {
    ScenarioBuilder::new(&flat(w, h))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
}

/// `player`'s `units` ordered `kind` in tick `tick`, not queued.
fn order(t: &mut TestSim, tick: Tick, player: PlayerId, units: &[u32], kind: OrderKind) {
    let units: Vec<ObjectId> = units.iter().copied().map(ObjectId).collect();
    t.order_at(tick, player, &units, kind, false);
}

/// A projectile launched so far (`SimEvent::ProjectileLaunched`).
#[derive(Copy, Clone, Debug, PartialEq)]
struct Launch {
    tick: Tick,
    shooter: ObjectId,
    target: Option<ObjectId>,
    from: Vec2,
    to: Vec2,
    lands_at: Tick,
}

fn launches(t: &TestSim) -> Vec<Launch> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::ProjectileLaunched {
                shooter,
                target,
                from,
                to,
                lands_at,
                homing,
            } => {
                assert!(!homing, "no homing");
                Some(Launch {
                    tick: *tick,
                    shooter,
                    target,
                    from,
                    to,
                    lands_at,
                })
            }
            _ => None,
        })
        .collect()
}

/// The blasts so far (`SimEvent::Blast`): their tick, attacker and centre; each of the AoERadius, 48 su.
fn blasts(t: &TestSim) -> Vec<(Tick, Option<ObjectId>, Vec2)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Blast { at, radius, attacker } => {
                assert_eq!(radius, RADIUS, "an AoERadius of 48 su");
                Some((*tick, attacker, at))
            }
            _ => None,
        })
        .collect()
}

/// The hits on `target` so far: (tick, attacker, HP taken).
fn hits_on(t: &TestSim, target: u32) -> Vec<(Tick, ObjectId, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit {
                attacker,
                target: hit,
                damage,
                ..
            } if hit == id(target) => Some((*tick, attacker, damage)),
            _ => None,
        })
        .collect()
}

/// Unit `n`'s attack phase now.
fn phase(t: &TestSim, n: u32) -> Option<AttackPhase> {
    let o = t.sim().object(id(n)).expect("on the map");
    o.attack.as_ref().and_then(|attack| attack.phase)
}

/// Unit `n`'s facing, radians.
fn facing(t: &TestSim, n: u32) -> f32 {
    t.sim().object(id(n)).expect("on the map").facing
}

/// Runs until `done` holds, within `limit` ticks from now.
fn until(t: &mut TestSim, limit: Tick, what: &str, done: impl Fn(&TestSim) -> bool) {
    let end = t.sim().tick() + limit;
    while !done(t) {
        assert!(t.sim().tick() < end, "tick {}: {what}", t.sim().tick());
        t.step();
    }
}
