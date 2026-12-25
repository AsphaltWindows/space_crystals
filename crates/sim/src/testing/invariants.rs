//! The movement invariants I1–I7 of `docs/movement.md > 8`, checked from outside through the sim's public state, the
//! vision invariant V1 (the vision kept up tick by tick is the one a fresh build gives, and every Visible tile is
//! Explored: `vision`), the path knowledge invariant K1 (each player's planning grids are those a fresh build from the
//! state gives: `paths`), the projectile invariant P1 (every projectile lands by its arrival tick: `projectiles`), the
//! operation invariant O1 (a Tunnel's operation and its site name each other: `operations`), the reservation invariant
//! R1 (a building that trains the units inside it reserves them as its queue has them: `reservations`), the hit-point
//! invariant H1 (every object's HP is above 0 and at most its MaxHP with its Augmentations, its Shields within 0 and
//! its MaxShields: `hit_points`), the bank invariant B1 (no bank goes below 0 or past its top: `banks`) and the
//! augmentation invariant A1 (only a kind that can be augmented has an Augmentation: `augmentations`), H1 and A1 over
//! the held units too, the energy invariant E1 (an object has energy exactly when its type has a pool, and at most its
//! maximum, held units too: `energy`), the research invariant T1 (techs come only from completed research, each queued
//! at one structure that offers it: `research`), the Tech gate invariant T2 (a unit enters a form a
//! Tech gate guards only with its owner having the gate's technology: `gates`), the cloud invariant C1 (Shroud's clouds are the channels under way,
//! each connected: `clouds`), the buff invariant F1 (no unit holds two buffs of an ability, each ends within its
//! ability's duration and only a kind the ability affects holds it, held units too: `buffs`), the Glider invariant G1
//! (a Glider in flight never stops, keeps within its IdleSpeed and MaxSpeed, and counts as being on the map:
//! `gliders`), the wheeled invariant W1 (a FixedTurnRadiusMovement unit turns by its speed, never in place:
//! `momentum`), the drone invariant D1 (stocks within their max, a drone and its operator naming each other, the drone
//! within its leash and battery, its operator standing still: `tethers`), the illusion invariant M1 (an illusion's
//! parent is in the game, a Disciple that casts Mirage, with one set at most: `illusions`), the landing invariant L1
//! (an aircraft on a slot is on an Airfield of its owner's in the game, at most 4 there, rising no more, and rearms
//! exactly while down and short of ammo; every aircraft within its ammo, held ones too: `landings`), the tank invariant
//! N1 (tanks on the types that have them, a toggle on only with a charge and its newest patch on the ground, off in the
//! network, the patches on the ground in their time: `tanks`), the carrier invariant U1 (a passenger is aboard a
//! carrier of its owner's in the game that takes it: `carriers`), the Chopper's cargo invariant U2 (a Supply Chopper
//! carries units or Supplies, never both, held ones too: `carriers`), the relay invariant J1 (each lock a chain of its
//! owner's Prisms on the map that the chain's rules link, onto an armed Prism that names its unit, and each armed
//! Prism's units locked onto it, or its lock just dropped, and no Prism in stasis a link or armed: `relays`), the
//! thrust invariant Q1 (no unit has spent more thrust charges than its type's, held units too: `thrusts`), the
//! standing invariants Y1 (a unit that deploys or is deployed doesn't move, but to brake) and Z1 (a mine stays where it
//! was laid: `still`), the stasis invariant X1 (only units in stasis, within the longest Stasis Shield's time, none
//! held nor in a Transport's delay, each frozen from a check to the next), the stasis orders invariant X2 (a unit in
//! stasis has no order but a deploy under way, no attack target nor sequence under way) and the delay invariant Y2 (a Transport's
//! delay within the longest one's, the unit in it unmoved: `frozen`), the field invariant N2 (from a check to the next, Shields
//! rise by at most a tick's regeneration plus one Shield Regeneration Aura's bonus, and by more than the regeneration only
//! inside an aura of their owner's that affects them and gives: `fields`), the reload invariant R2 (each weapon's own
//! clock within 0 and its Reload, held units too) and the ramp invariant R3 (a damage ramp on a weapon that has one,
//! back at its start on a new target: `reloads`), the detection invariant V2 (an object its own rule hides from a
//! player isn't in their sight with no detector of theirs covering it: `detection`), the cooldown invariant C2 (each
//! ability's timer within its Cooldown, falling a tick a tick but in stasis, started only by a cast: `cooldowns`), the
//! Disable invariant V3 (a disabled unit of a listed base, on the surface, out of stasis and within its caster's leash,
//! its Disable ended only for a reason: `disables`), the anchor invariant A2 (an anchor in flight within its reach and
//! flight, launched and gone only by its events, a shift landing beside it: `anchors`), the energy invariant E2 (a unit's
//! energy falls only with a cause that tick: `energy`), the cast invariant O2 (a cast round its caster is never
//! approached: `casts`), the underground invariant U3 (a unit below ground hidden from all but its owner, one
//! surfacing a Ground target seen by all, a Disable pausing its surfacing: `detection`), and an ASCII picture of the map with its units for
//! readable failures.
//!
//! [`super::TestSim`] checks them after every tick (on by default). A test that steps a bare [`Sim`] keeps its own
//! [`Invariants`] and calls [`Invariants::check`] after each step, as the golden games do; the fuzz's
//! games call [`Invariants::check_rules`], the invariants of the game's rules alone.

mod anchors;
pub(crate) mod augmentations;
mod banks;
pub(crate) mod buffs;
mod carriers;
mod casts;
mod clouds;
mod cooldowns;
mod detection;
mod disables;
#[cfg(test)]
mod edits;
pub(crate) mod energy;
pub(crate) mod fields;
mod frozen;
mod gates;
mod gliders;
mod hit_points;
pub(crate) mod illusions;
pub(crate) mod landings;
mod momentum;
pub(crate) mod operations;
mod overlaps;
mod picture;
mod projectiles;
pub(crate) mod relays;
pub(crate) mod reloads;
mod research;
pub(crate) mod reservations;
mod still;
pub(crate) mod tanks;
pub(crate) mod tethers;
pub(crate) mod thrusts;

use std::collections::BTreeMap;

use glam::Vec2;

use crate::augmentation::Research;
use crate::command::{Command, DebugCommand, TickInputs};
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::mover::{Locomotion, MoveGoal, MoveStatus, Mover, Orientation, PathState};
use crate::nav;
use crate::object::Object;
use crate::orders::gather;
use crate::production::ExitDoor;
use crate::ruleset::rules;
use crate::shape::Shape;
use crate::sim::Sim;
use crate::sim::capabilities::CAPABILITIES;
use crate::thrust::Thrust;
use crate::units::Tick;

/// I6: a path request is served within this many ticks. Requests are served oldest first and at least one per
/// tick (`docs/movement.md > 5.5`), so this bounds how far a test's scenario may fall behind, not the sim.
pub const MAX_REQUEST_AGE: Tick = 32;

/// I2: how far off the open arc of a portal's energy doorway a unit in it may be, by
/// `EnergyDoorway::margin` (in the footprint's half extents): the rounding of a walk along an end of the arc.
const ARC_TOLERANCE: f32 = 1e-3;

pub use picture::ascii;

/// A broken invariant.
#[derive(Clone, Debug, PartialEq)]
pub struct Violation {
    /// "I1" … "I7", "V1", "K1", "P1", "O1", "R1", "H1", "B1", "A1", "E1", "T1", "C1", "F1", "G1", "W1", "S1", "D1",
    /// "M1", "L1", "N1", "U1", "U2", "J1", "Q1", "Y1", "Z1", "X1", "Y2", "N2", "R2", "R3", "V2", "C2",
    /// "V3", "A2", "X2", "E2", "O2", "U3", "T2".
    pub invariant: &'static str,
    pub message: String,
    /// Where on the map to look.
    pub at: Vec2,
}

/// What a capability's invariant may read beside the game (`Capability::invariant`): what the checker remembers of
/// each unit from the tick before, and the units the tick's inputs teleported.
pub(crate) struct Checks<'a> {
    pub(crate) seen: &'a BTreeMap<ObjectId, Seen>,
    pub(crate) teleported: &'a [ObjectId],
    /// The armed Prisms' dropped locks the check of the tick before found, for J1.
    pub(crate) dropped: &'a relays::Dropped,
    /// The weapons' clocks the check of the tick before found, for R2.
    pub(crate) clocks: &'a reloads::Clocks,
}

/// What the checker remembers of a unit from the tick before.
#[derive(Clone, Debug)]
pub(crate) struct Seen {
    pos: Vec2,
    /// Its facing, which a Silhouette that turns lies along (`shape::Shape::silhouette`).
    facing: f32,
    had_goal: bool,
    /// It was taking a sidestep for a blocked unit of its owner.
    sidestepping: bool,
    repaths_left: u8,
    /// The building whose exit doorway it was still in.
    exit: Option<ObjectId>,
    /// It was a Drone on a Gather job.
    gathering: bool,
    /// The velocity it carried into the next tick (`Mover::momentum`).
    momentum: Vec2,
    /// Its MaxSpeed at its owner's research levels (`Object::max_speed`), for I3 in a tick that changes them.
    max_speed: f32,
    /// Its buffs' factor on its MaxSpeed (`crate::buffs::movement_speed`), for I3 in a tick whose end takes an
    /// Inspire.
    speed_bonus: crate::combat::attack_speed::SpeedFactor,
    /// Whether it had an owner, for I5/I7 in the tick a defeat makes it neutral.
    owned: bool,
    /// Its thrusts (`crate::thrust`), for I3 and I5/I7 in a tick a burst moves it.
    thrust: Option<Thrust>,
    /// The share of a cycle its stride carried into the next tick (`Mover::stride_carry`), for I3.
    stride_carry: f32,
}

/// Checks the invariants between ticks (module docs). It remembers each unit's state, and each player's banks, of the
/// tick before, so check after **every** step.
#[derive(Clone, Debug)]
pub struct Invariants {
    seen: BTreeMap<ObjectId, Seen>,
    /// Each player's banks of the tick before, for B1.
    books: banks::Books,
    /// The lingering circles of the tick before, for C1.
    lingering: clouds::Lingering,
    /// The armed Prisms' dropped locks of the tick before, for J1.
    dropped: relays::Dropped,
    /// Where the deploying and deployed units and the mines stood the tick before, for Y1 and Z1.
    still: still::Still,
    /// The units in stasis or in a Transport's delay the tick before, as they were, for X1 and Y2.
    frozen: frozen::Frozen,
    /// The weapons' clocks of the tick before, for R2 and R3.
    clocks: reloads::Clocks,
    /// The Shields and the Regeneration Fields of the tick before, for N2.
    regenerated: fields::Regenerated,
    /// The units' cooldown timers of the tick before, for C2.
    cooldowns: cooldowns::Cooldowns,
    /// The Disables of the tick before, for V3.
    disables: disables::Disables,
    /// The objects' types of the tick before, for T2.
    kinds: gates::Kinds,
    /// The anchor casters' anchors and positions of the tick before, for A2.
    anchors: anchors::Anchors,
    /// The units' energy of the tick before, for E2.
    energies: energy::Energies,
    /// The Disabled units surfacing with their spot reserved of the tick before, for U3.
    surfacing: detection::Surfacing,
}

/// The units a debug command teleported in the tick of `inputs` (`DebugCommand::SetPosition`), and those a Transport
/// brought to its caster in it (`SimEvent::Transported`, `crate::transport`), and those that teleported to their anchor
/// (`SimEvent::PhaseShifted`, `crate::anchor`), and those a deploy's drive jumped ahead (`crate::vehicle_deploy`, the
/// drive: a Burrow's last frame, which changed its kind, and a Surface's first): they may "move" without a goal.
fn teleported(sim: &Sim, inputs: &TickInputs) -> Vec<ObjectId> {
    let debug = (inputs.commands.iter()).filter_map(|c| match c.command {
        Command::Debug(DebugCommand::SetPosition { id, .. }) => Some(id),
        _ => None,
    });
    let transported = (sim.events().iter()).filter_map(|e| match *e {
        SimEvent::Transported { unit, .. } | SimEvent::PhaseShifted { unit, .. } => Some(unit),
        SimEvent::KindChanged { id, from, .. } if crate::vehicle_deploy::drive(from) > 0.0 => Some(id),
        _ => None,
    });
    let surfacing = (sim.objects())
        .filter(|o| {
            crate::underground::reserves(o)
                && crate::vehicle_deploy::under_way(o).is_some_and(|(_, progress)| progress.ticks_done() == 1)
        })
        .map(|o| o.id);
    debug.chain(transported).chain(surfacing).collect()
}

fn leg_of(o: &Object) -> Option<Tick> {
    o.orders.as_ref()?.current.as_ref().map(|active| active.since)
}

fn seen(o: &Object, mover: &Mover, research: Research) -> Seen {
    Seen {
        pos: o.pos,
        facing: o.facing,
        had_goal: mover.goal != MoveGoal::None,
        sidestepping: mover.sidestep.is_some(),
        repaths_left: mover.repaths_left,
        exit: mover.exit,
        gathering: gather::on_gather_job(o),
        momentum: mover.momentum,
        max_speed: o.max_speed(research),
        speed_bonus: crate::buffs::movement_speed(o, research),
        owned: o.owner.is_some(),
        thrust: o.thrust,
        stride_carry: mover.stride_carry,
    }
}

impl Invariants {
    /// Starts from the sim's current state.
    pub fn new(sim: &Sim) -> Self {
        let research = sim.research();
        let seen = sim
            .objects()
            .filter_map(|o| Some((o.id, seen(o, o.mover.as_ref()?, research))))
            .collect();
        Self {
            seen,
            books: banks::Books::of(sim),
            lingering: clouds::Lingering::of(sim),
            dropped: relays::Dropped::of(sim),
            still: still::Still::of(sim),
            frozen: frozen::Frozen::of(sim),
            clocks: reloads::Clocks::of(sim),
            regenerated: fields::Regenerated::of(sim),
            cooldowns: cooldowns::Cooldowns::of(sim),
            disables: disables::Disables::of(sim),
            kinds: gates::Kinds::of(sim),
            anchors: anchors::Anchors::of(sim),
            energies: energy::Energies::of(sim),
            surfacing: detection::Surfacing::of(sim),
        }
    }

    /// Checks the state after a step that applied `inputs` (teleports are read from them: a teleported unit may
    /// "move" without a goal). Returns the first violation.
    pub fn check(&mut self, sim: &Sim, inputs: &TickInputs) -> Result<(), Violation> {
        let teleported = teleported(sim, inputs);
        // The units evacuated in this tick, which came onto the map overlapping.
        let evacuated: Vec<ObjectId> = (sim.events().iter())
            .filter_map(|e| match *e {
                SimEvent::Evacuated { unit, .. } => Some(unit),
                _ => None,
            })
            .collect();
        // One that went into its building in this tick, before the building went (`sim/network/entries.rs`, right
        // after 5a), was on the map a tick earlier: it comes back as every unit out of a building does, its Mover
        // reset (`Sim::take_off_map`), and is checked as new to the map, not against where it stood then.
        for unit in &evacuated {
            self.seen.remove(unit);
        }
        let arrivals = overlaps::Arrivals::of(sim, &evacuated);
        let result = self
            .check_units(sim, &teleported, &evacuated)
            .and_then(|()| overlaps::no_overlaps(sim, &self.seen, &arrivals))
            .and_then(|()| vision(sim))
            .and_then(|()| path_knowledge(sim))
            .and_then(|()| self.rules(sim, inputs));
        *self = Self::new(sim);
        result
    }

    /// Of [`Invariants::check`]'s invariants, those of the game's rules alone: P1, O1, R1, H1, B1, A1, E1, T1, C1, F1,
    /// G1, D1, M1, L1, N1, U1, U2, J1, Q1, Y1, Z1, X1, Y2, N2, R2, R3, V2, C2, V3, A2, X2, E2, O2, U3 and T2, which hold whatever the input and cost
    /// little. Not the movement invariants, whose I6 bounds how far a scenario may fall behind, nor V1 and K1, which rebuild every player's vision and
    /// planning grids and make most of a check's cost. For a harness of many games of random input:
    /// `tests/robustness.rs`, whose seed sweep V1 and K1 would take from 5 s to 26 s.
    pub fn check_rules(&mut self, sim: &Sim, inputs: &TickInputs) -> Result<(), Violation> {
        let result = self.rules(sim, inputs);
        *self = Self::new(sim);
        result
    }

    fn rules(&self, sim: &Sim, inputs: &TickInputs) -> Result<(), Violation> {
        let teleported = teleported(sim, inputs);
        let checks = Checks {
            seen: &self.seen,
            teleported: &teleported,
            dropped: &self.dropped,
            clocks: &self.clocks,
        };
        projectiles::projectiles(sim)
            .and_then(|()| hit_points::hit_points(sim))
            .and_then(|()| self.books.check(sim, inputs))
            .and_then(|()| research::research(sim))
            .and_then(|()| self.kinds.check(sim))
            .and_then(|()| clouds::clouds(sim, &self.lingering))
            .and_then(|()| gliders::gliders(sim, &self.seen))
            .and_then(|()| carriers::carriers(sim))
            .and_then(|()| still::still(sim, &self.still, &teleported))
            .and_then(|()| frozen::frozen(sim, &self.frozen))
            .and_then(|()| frozen::orders(sim))
            .and_then(|()| casts::casts(sim))
            .and_then(|()| self.regenerated.check(sim))
            .and_then(|()| reloads::ramps(sim, &self.clocks))
            .and_then(|()| detection::detection(sim))
            .and_then(|()| self.cooldowns.check(sim))
            .and_then(|()| self.disables.check(sim))
            .and_then(|()| self.anchors.check(sim))
            .and_then(|()| self.energies.check(sim))
            .and_then(|()| self.surfacing.check(sim))
            // Those of the capabilities, each with its own (`sim/capabilities.rs`).
            .and_then(|()| (CAPABILITIES.iter()).try_for_each(|capability| capability.invariant(sim, &checks)))
    }

    fn check_units(&self, sim: &Sim, teleported: &[ObjectId], evacuated: &[ObjectId]) -> Result<(), Violation> {
        let tick = sim.tick();
        let overlapped = overlaps::overlapped_before(sim, &self.seen);
        let landed_on = overlaps::landed_on(sim, &self.seen, evacuated);
        // The research levels changed after the movement step of this tick: a level completed in the economy phase
        // (`SimEvent::ResearchCompleted`). The units moved at the MaxSpeeds of the levels before (I3). A defeat changes
        // none: the units turned neutral keep their research.
        let levels_changed = (sim.events().iter()).any(|e| matches!(e, SimEvent::ResearchCompleted { .. }));
        for o in sim.objects() {
            let fail = |invariant, message: String| {
                Err(Violation {
                    invariant,
                    message: format!("#{} ({:?}) {message}", o.id.0, o.kind),
                    at: o.pos,
                })
            };
            // I4: every float of the state is finite.
            if !floats_finite(o) {
                return fail("I4", format!("has a float that isn't finite: {o:?}"));
            }
            let def = o.def();
            let (Some(unit), Some(silhouette), Some(mover)) = (&def.unit, def.silhouette(), &o.mover) else {
                continue;
            };
            // Its shape: a Silhouette that turns with its facing is tested against the tiles as it lies
            // (`Shape::clear_on`), in a doorway by its bounding box (`Shape::bound_half`), as the movement step tests
            // it. A unit burrowing stands where it burrows from (`underground::surface_pos`).
            let shape = Shape::silhouette(o.kind, crate::underground::surface_pos(o), o.facing);
            let half = shape.bound_half();
            let before = self.seen.get(&o.id);
            // I2: a ground box overlaps no blocked tile and stays on the map. The one exception
            // (`core/entities.md > Structure Type > Exit Doorway`): a unit that a producer
            // released, while its box still overlaps that building's footprint (`Mover::exit`), overlaps that
            // footprint's tiles and no other blocked tile, nor ground under the footprint that it can't stand on
            // (`ExitDoor::box_clear`, so that it stands on open ground once the building is gone); and from tick to
            // tick it only comes out (`ExitDoor::allows`). Out of a portal's energy doorway it never stands off the
            // open arc: its centre lies in an open direction from the portal's, within a rounding tolerance
            // (`EnergyDoorway::margin`). Every unit in the game has the grid it walks on (`paths`): a missing one would
            // let it pass.
            let class = unit.nav_class();
            let grid = class.and_then(|class| sim.nav().grid(class, nav::size_class(silhouette)));
            if let (Some(class), None) = (class, grid) {
                return fail("I2", format!("walks on {class:?} grids, but its grid isn't built"));
            }
            match mover.exit {
                None => {
                    // A unit deploying at its site stands on the footprint that site blocks
                    // (`crate::vehicle_deploy::site_under_way`).
                    let on_own_site = crate::vehicle_deploy::site_under_way(o).is_some();
                    if !on_own_site && grid.is_some_and(|grid| !shape.clear_on(grid)) {
                        return fail("I2", format!("at {} overlaps a blocked tile or the map's edge", o.pos));
                    }
                }
                Some(building) => {
                    let Some(door) = sim.object(building).and_then(ExitDoor::of) else {
                        return fail("I2", format!("is in the doorway of #{}, which has none", building.0));
                    };
                    if let ExitDoor::Centre(portal) = door
                        && portal.margin(o.pos - portal.centre()) < -ARC_TOLERANCE
                    {
                        return fail(
                            "I2",
                            format!(
                                "at {} left the energy doorway of #{} by a closed side",
                                o.pos, building.0
                            ),
                        );
                    }
                    if !door.holds(o.pos, half) {
                        return fail(
                            "I2",
                            format!("at {} is out of the doorway of #{} but still exempt", o.pos, building.0),
                        );
                    }
                    if grid.is_some_and(|grid| !door.box_clear(grid, half, o.pos)) {
                        return fail(
                            "I2",
                            format!("at {} in a doorway overlaps a blocked tile of another object", o.pos),
                        );
                    }
                    let came_from = before.filter(|b| b.exit == Some(building) && !teleported.contains(&o.id));
                    if let Some(b) = came_from
                        && !door.allows(b.pos, o.pos, half)
                    {
                        return fail("I2", format!("went from {} back into its doorway, to {}", b.pos, o.pos));
                    }
                    // Only the units a producer just released come into being inside a footprint.
                    if before.is_none_or(|b| b.exit != Some(building)) && o.prev_pos != o.pos {
                        return fail("I2", format!("entered the doorway of #{} from outside", building.0));
                    }
                }
            }
            // I3: a unit moves at most its speed per tick, its Augmentations' included. For a unit with momentum that
            // is its model's maximum, where thrust and drag balance on open ground, or its ForwardMaxSpeed: a mode that
            // slows the unit only weakens its thrust or lowers its top speed, and the speed it has decays. In a tick
            // that changed the research levels after the movement step, the larger of its MaxSpeeds before and after:
            // it moved at the one before, and moves at the one after from the next tick (`Sim::complete_research`). So
            // too in a tick that changed what its buffs add to it: an Inspire cast in the commands phase, which it
            // moved with, or one whose last tick this was, which it moved with too and which the tick's end took
            // (`crate::buffs`). An air unit that keeps apart from others may be pushed by at most `SEPARATION_PUSH_SU`
            // on top (`gliders`), its base's share of it. A unit with momentum that the sludge slows (`crate::patches`)
            // brakes from the speed it carried down to its lowered top speed, as for a mode: at most the larger of the
            // two.
            let drag = momentum::carries(&unit.movement);
            let glides = gliders::glides(o);
            let max_speed = o.max_speed(sim.research());
            let max_speed = match before {
                Some(b) if levels_changed || b.speed_bonus != crate::buffs::movement_speed(o, sim.research()) => {
                    b.max_speed.max(max_speed)
                }
                _ => max_speed,
            };
            let max_speed = match before {
                Some(b) if drag && crate::patches::slowed(o) => max_speed.max(b.momentum.length()),
                _ => max_speed,
            };
            // A thrust's burst moves it by its step on top (`crate::thrust`).
            let burst = crate::thrust::burst_moved(o.kind, before.and_then(|b| b.thrust.as_ref()), o.thrust.as_ref());
            // A Silhouette that turns may be pushed out of a contact as it turns, before its move, by at most twice
            // what its corners sweep in the tick's turn (`movement::collide::World::push_clear`). That is the turn's
            // correction, not travel.
            let corrected = match (before, o.def().silhouette_turns(), o.def().silhouette()) {
                (Some(b), true, Some(size)) => {
                    2.0 * crate::math::wrap_angle(o.facing - b.facing).abs() * (size * 0.5).length()
                }
                _ => 0.0,
            };
            // A walker's stride steps up to its longest part's share of the cycle's distance in a tick, give or take
            // its grain.
            let peak = unit.movement.stride_peak();
            // A stride's first tick also plays the share of a cycle that the last stride's last tick had left over
            // (`Mover::stride_carry`): time that passed at that tick's speed, whatever the unit's speed in this one,
            // so up to its longest part's share of that much of the cycle's distance on top.
            let carried = before.map_or(0.0, |b| b.stride_carry) * peak * unit.movement.stride_length();
            let step = max_speed * peak * if drag { 1.0 } else { mover.speed_factor }
                + carried
                + unit.movement.stride_grain()
                + gliders::push_allowance(o)
                + burst.unwrap_or(0.0)
                + corrected;
            let moved = o.pos.distance(o.prev_pos);
            if moved > step * 1.0001 + 1e-3 {
                return fail("I3", format!("moved {moved} su in one tick, more than its {step}"));
            }
            // W1: a wheeled unit turns by its speed, never in place; S1: a tracked one by the tread
            // law.
            let wheeled = o.movement(sim.research()).zip(before);
            if let Some((invariant, message)) =
                wheeled.and_then(|(movement, b)| momentum::turns_by_its_speed(&movement, o.facing, b))
            {
                return fail(invariant, message);
            }
            if let Some(before) = before
                && before.pos != o.prev_pos
                && !teleported.contains(&o.id)
            {
                return fail(
                    "I5",
                    format!("was moved outside the movement step: {} to {}", before.pos, o.prev_pos),
                );
            }
            // I5, I7: a unit without a goal doesn't move, so an Arrived unit never moves again without an order,
            // except by the one short sidestep it takes for a blocked unit of its owner.
            // It may move in a tick it ends without a goal only if it had one before, an order started, or it was
            // taking a sidestep.
            let had_goal = before.is_some_and(|b| b.had_goal);
            let sidestepping = before.is_some_and(|b| b.sidestepping);
            // A unit in an exit doorway walks out of it by itself.
            let leaving = before.is_some_and(|b| b.exit.is_some());
            let order_started = leg_of(o) == Some(tick);
            // A leg is one `Mover::go_to`: an order's move, or one a behaviour starts (a chase, a Patrol's next
            // leg, the way back to an IdleOrigin). `go_to` in this tick left a full count and its tick behind,
            // also when the move ended in the same tick.
            let new_leg = mover.repaths_left == rules().tuning.movement.max_repaths && mover.last_repath == tick;
            let began = order_started || new_leg;
            // A unit with momentum that still had some brakes to a stop, moving meanwhile (`momentum`): a
            // DragMovement unit and a FixedTurnRadiusMovement one. A Glider's is its speed, and it
            // never stops (G1). No other model has momentum, ever.
            let had_momentum = before.is_some_and(|b| b.momentum != Vec2::ZERO);
            if mover.momentum != Vec2::ZERO && !drag && !glides {
                return fail(
                    "I5/I7",
                    format!("has momentum, which its movement model has none of: {mover:?}"),
                );
            }
            let coasting = drag && had_momentum;
            // An idle unit that overlapped another moves off it, and so does one evacuated in this tick, which may have
            // come out in its commands phase, before the movement (`may_overlap`'s exception 3), and one an evacuee
            // came out on (`overlaps::landed_on`).
            let separating = (overlapped.contains(&o.id) || evacuated.contains(&o.id) || landed_on.contains(&o.id))
                && o.orders.as_ref().is_some_and(|orders| orders.is_idle());
            // A Glider flies whether or not it has a goal (G1), and an air unit near another may be pushed off
            // it (`movement::air`), also by one that left after the movement step (`gliders::pushers_gone`).
            let flying = glides || gliders::pushed(sim, o, &self.seen, teleported);
            // A thrust's burst moves it whether or not it has a goal (`crate::thrust`).
            let thrusting = burst.is_some();
            // So does a deploy that drives it ahead (`vehicle_deploy::drive`), its frames under way or its last one
            // done in this tick, which changed its kind.
            let drove = |kind: crate::defs::ObjectKind| crate::vehicle_deploy::drive(kind) > 0.0;
            let driving = (crate::vehicle_deploy::switching(o) && drove(o.kind))
                || sim.events().iter().any(|e| {
                    matches!(*e, crate::events::SimEvent::KindChanged { id, from, .. } if id == o.id && drove(from))
                });
            // A unit that turned in place toward its aim in this tick without a goal
            // (`movement::turn_in_place`, the hull aim: its Orientation Turning, which a unit without a goal has from
            // nothing else, as the step stands every other one) may creep out of the contact of a spin cut short, by at
            // most the un-sticking creep's speed (`momentum::spin_creep`). So may one a defeat made neutral in this
            // tick: the defeat check ends the economy phase, after 5d, and stops it (`economy::defeat`, `Mover::stop`),
            // its Orientation Maintaining as the tick ends whatever its turn in 5d was.
            let neutralized = before.is_some_and(|b| b.owned) && o.owner.is_none();
            let creeping = mover.goal == MoveGoal::None
                && mover.exit.is_none()
                && !glides
                && (matches!(mover.orientation, Orientation::Turning(_)) || neutralized)
                && o.movement(sim.research()).is_some_and(|movement| {
                    o.pos.distance(o.prev_pos) <= momentum::spin_creep(&movement, mover.speed_factor) * 1.0001 + 1e-3
                });
            if o.pos != o.prev_pos
                && mover.goal == MoveGoal::None
                && !had_goal
                && !began
                && !sidestepping
                && !leaving
                && !coasting
                && !separating
                && !flying
                && !creeping
                && !thrusting
                && !driving
            {
                return fail(
                    "I5/I7",
                    format!(
                        "moved from {} to {} without a goal, a new order or move, a sidestep, a doorway to leave, \
                         momentum to brake off, or a unit it overlapped to move off",
                        o.prev_pos, o.pos
                    ),
                );
            }
            // A finished move leaves the unit standing (`docs/movement.md > 6.5`), and so does a finished sidestep.
            // But a unit braking off its momentum (`momentum::braking`).
            let at_rest = mover.velocity == Vec2::ZERO && mover.locomotion == Locomotion::Stationary;
            let braking = drag && momentum::braking(mover, before);
            if mover.goal == MoveGoal::None
                && ((mover.sidestep.is_none()
                    && mover.exit.is_none()
                    && !at_rest
                    && !braking
                    && !separating
                    && !glides)
                    || mover.path_state != PathState::None)
            {
                return fail("I7", format!("has no goal but isn't at rest: {mover:?}"));
            }
            // Only a unit without a goal and without an order takes a sidestep.
            let idle = o.orders.as_ref().is_some_and(|orders| orders.is_idle());
            if mover.sidestep.is_some() && (mover.goal != MoveGoal::None || !idle) {
                return fail("I7", format!("sidesteps though it has a goal or an order: {mover:?}"));
            }
            if mover.goal != MoveGoal::None && mover.status != MoveStatus::Moving {
                return fail("I7", format!("has a goal with status {:?}", mover.status));
            }
            // I6: repaths per leg are capped, and a request doesn't wait for ever.
            if mover.repaths_left > rules().tuning.movement.max_repaths {
                return fail("I6", format!("has {} repaths left", mover.repaths_left));
            }
            // Only a new leg gives repaths back.
            if let Some(before) = before
                && mover.repaths_left > before.repaths_left
                && !new_leg
            {
                return fail(
                    "I6",
                    format!(
                        "got repaths back within one leg: {} to {}",
                        before.repaths_left, mover.repaths_left
                    ),
                );
            }
            if let PathState::Wanted { since, .. } = mover.path_state
                && tick.saturating_sub(since) > MAX_REQUEST_AGE
            {
                return fail("I6", format!("has waited for a path since tick {since}"));
            }
        }
        Ok(())
    }
}

/// V1: the vision phase 5f keeps up incrementally is the one a fresh build from the objects gives, every Visible
/// tile is Explored, and each player's records are those it should keep (`vision::memory`).
fn vision(sim: &Sim) -> Result<(), Violation> {
    sim.vision()
        .check(sim.map(), sim.objects(), sim.tick(), &sim.tech_effects())
        .map_err(|(at, message)| Violation {
            invariant: "V1",
            message,
            at,
        })
}

/// K1: the grids each player plans on are those of what it knows at the end of the tick
/// (`systems/controls/behaviors.md > PathKnowledge`), exactly as a loaded save rebuilds them.
fn path_knowledge(sim: &Sim) -> Result<(), Violation> {
    sim.check_path_knowledge().map_err(|message| Violation {
        invariant: "K1",
        message,
        at: Vec2::ZERO,
    })
}

/// Every object in the game, each with whether it is held: those on the map in id order, then the units held off
/// it (`Sim::held`: in the Tunnel Network or a building), which H1 and A1 check as well.
fn every_object(sim: &Sim) -> impl Iterator<Item = (&Object, bool)> + '_ {
    let held = sim.held().map(|held| (&held.object, true));
    sim.objects().map(|o| (o, false)).chain(held)
}

fn floats_finite(o: &Object) -> bool {
    let core = o.pos.is_finite()
        && o.prev_pos.is_finite()
        && o.facing.is_finite()
        && o.prev_facing.is_finite()
        && o.hp.is_none_or(f32::is_finite);
    let mover = o.mover.as_ref().is_none_or(|m| {
        let goal = match m.goal {
            MoveGoal::None => true,
            MoveGoal::Point(p) => p.is_finite(),
            MoveGoal::Object { reach, .. } => reach.is_finite(),
        };
        goal && m.velocity.is_finite()
            && m.momentum.is_finite()
            && m.exit_heading.is_none_or(Vec2::is_finite)
            && m.speed_factor.is_finite()
            && m.planned_target.is_finite()
            && m.best_remaining.is_finite()
            && m.sidestep
                .is_none_or(|s| s.dir.is_finite() && s.to.is_finite() && s.left.is_finite())
            && m.orbit.is_none_or(Vec2::is_finite)
            && m.strafe.is_none_or(|s| s.range.is_finite())
            && m.path.iter().all(|p| p.is_finite())
    });
    let orders = o.orders.as_ref().is_none_or(|orders| {
        let current = orders.current.iter().map(|active| &active.order);
        current
            .chain(&orders.queue)
            .all(|order| order.slot.is_none_or(Vec2::is_finite) && order.kind.point().is_none_or(Vec2::is_finite))
    });
    let rally = o.rally().is_none_or(|rally| rally.point().is_finite());
    core && mover && orders && rally
}
