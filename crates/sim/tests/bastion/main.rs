//! The Bastion (`factions/cults/units/bastion.md`), through the gate, in the verification of its design's
//! (`artifacts/designer/changes/0485-bastion-garrison-on-treads.md`, `0486-bastion-requires-machine-shop.md`):
//! - `ride`: infantry board it from any side and while it drives, its occupants fire from its edge, with the weapon
//!   their kind has there, while it moves, can't be targeted, see with its sight, come out around it on Eject All and
//!   alive where it stood when it is destroyed;
//! - `hull`: it crushes enemy infantry, and hits on its front do less than hits on its rear;
//! - `production`: the Chop Shop makes it of 4 Recruits once its player owns a Machine Shop.

mod hull;
mod production;
mod ride;

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Command, Faction, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject, SU_PER_GU, SimEvent, SpawnAt,
    Tick, Vec2,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const BASTION: ObjectKind = ObjectKind::Bastion;
const RECRUIT: ObjectKind = ObjectKind::Recruit;
const MILITANT: ObjectKind = ObjectKind::Militant;
const GUNNER: ObjectKind = ObjectKind::Gunner;
const DISCIPLE: ObjectKind = ObjectKind::Disciple;

/// The Bastion of [`base`], and its half extents facing east (Silhouette 72 x 56).
const B1: ObjectId = ObjectId(1);
const HALF_LEN: f32 = 36.0;
const HALF_WID: f32 = 28.0;
/// Where [`base`]'s Bastion starts.
const START: Vec2 = Vec2::new(800.0, 704.0);
/// Space units in a grid unit.
const GU: f32 = SU_PER_GU;

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

fn cults(w: usize, h: usize) -> ScenarioBuilder {
    ScenarioBuilder::new(&flat(w, h))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
}

/// Player 1's Bastion (1) at [`START`] on a 60 x 22 map, facing east.
fn base() -> ScenarioBuilder {
    cults(60, 22).spawn(BASTION, Some(P1), SpawnAt::Point(START))
}

/// The id the next object will have.
fn next_id(t: &TestSim) -> u32 {
    let on_map = t.sim().objects().map(|o| o.id.0);
    let held = t.sim().held().map(|held| held.object.id.0);
    on_map.chain(held).max().unwrap_or(0) + 1
}

fn enter(units: &[ObjectId], target: ObjectId) -> Command {
    Command::Order {
        units: units.to_vec(),
        kind: OrderKind::Enter(target),
        queue: false,
    }
}

fn validate(t: &TestSim, player: PlayerId, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player, command })
}

/// The units aboard `carrier`, longest aboard first.
fn aboard(t: &TestSim, carrier: ObjectId) -> Vec<ObjectId> {
    t.sim().passengers(carrier).iter().map(|held| held.object.id).collect()
}

fn step_to(t: &mut TestSim, limit: Tick, what: &str, done: impl Fn(&TestSim) -> bool) {
    while !done(t) {
        assert!(t.sim().tick() < limit, "{what}");
        t.step();
    }
}

/// The hits so far on `target`, as `(tick, attacker, damage)`.
fn hits_on(t: &TestSim, target: ObjectId) -> Vec<(Tick, ObjectId, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Hit {
                attacker,
                target: hit,
                damage,
                ..
            } if hit == target => Some((*tick, attacker, damage)),
            _ => None,
        })
        .collect()
}
