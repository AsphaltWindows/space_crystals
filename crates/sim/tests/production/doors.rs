//! Helpers for the doorway tests (`exit`, `stalls`, `portals`).

use sc_sim::testing::TestSim;
use sc_sim::{
    DebugCommand, Door, Doorway, ExitDoor, ObjectId, ProductionCommand, Shape, Sim, SimEvent, Target, Tick, Vec2,
};

use super::{P1, PK, production};

pub(super) const DOOR: Vec2 = Vec2::new(704.0, 320.0);

/// A Peacekeeper's radius: round (`systems/units.md > Unit > Silhouette`), it touches a side with its centre as far
/// from it.
pub(super) const RADIUS: f32 = sc_sim::defs::LIGHT_INFANTRY_DIAMETER / 2.0;

/// Where a unit that walked straight out of [`DOOR`] stands: touching side B from outside.
pub(super) const OUTSIDE: Vec2 = Vec2::new(DOOR.x + RADIUS, DOOR.y);

/// Where a unit in the doorway of [`DOOR`] stands fully inside: touching side B from inside.
pub(super) const INSIDE: Vec2 = Vec2::new(DOOR.x - RADIUS, DOOR.y);

/// Fills player 1's bank and queues `n` Peacekeepers at `producer` in tick 1.
pub(super) fn queue(t: &mut TestSim, producer: ObjectId, n: usize) {
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 10_000,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    for _ in 0..n {
        t.at(1, P1, production(&[producer], ProductionCommand::Train(PK)));
    }
}

pub(super) fn rally(t: &mut TestSim, tick: Tick, producer: ObjectId, point: Vec2) {
    t.at(
        tick,
        P1,
        production(&[producer], ProductionCommand::SetRally(Target::Point(point))),
    );
}

/// The units produced so far: `(tick, unit)`.
pub(super) fn produced(t: &TestSim) -> Vec<(Tick, ObjectId)> {
    t.events()
        .iter()
        .filter_map(|(tick, e)| match e {
            SimEvent::UnitProduced { unit, .. } => Some((*tick, *unit)),
            _ => None,
        })
        .collect()
}

pub(super) fn exit_of(sim: &Sim, unit: ObjectId) -> Option<ObjectId> {
    sim.object(unit).unwrap().mover.as_ref().unwrap().exit
}

/// The one door of `building`, a Barracks.
pub(super) fn door_of(sim: &Sim, building: ObjectId) -> Door {
    let doors = doors_of(sim, building);
    assert_eq!(doors.len(), 1, "one door");
    doors[0]
}

/// The doors of `building`: top, right, bottom, left as it is placed.
pub(super) fn doors_of(sim: &Sim, building: ObjectId) -> Vec<Door> {
    Doorway::of(sim.object(building).unwrap()).unwrap().doors().collect()
}

/// Whether the finished unit of `producer` waits inside.
pub(super) fn waiting(sim: &Sim, producer: ObjectId) -> bool {
    sim.production_status(producer).is_some_and(|status| status.waiting)
}

/// Steps once and checks the doorway rule from outside, for every unit: a unit overlaps a producer (a Barracks, a
/// portal) only while it is that producer's released unit, and one that is out never overlaps a producer again. The
/// doorway holds a released unit while its box (around its Silhouette as it lies) overlaps the footprint
/// ([`ExitDoor::holds`]); any other unit overlaps it by its Silhouette, and a round one's box may reach past a corner
/// its circle stays clear of.
pub(super) fn step_checked(t: &mut TestSim, out: &mut Vec<ObjectId>) {
    t.step();
    let sim = t.sim();
    let doors: Vec<(ObjectId, ExitDoor, Vec2, Vec2)> = sim
        .objects()
        .filter_map(|o| {
            let placement = o.placement.as_ref()?;
            let lo = placement.origin.corner();
            let hi = lo + Vec2::new(placement.w as f32, placement.h as f32) * sc_sim::SU_PER_GU;
            Some((o.id, ExitDoor::of(o)?, lo, hi))
        })
        .collect();
    for o in sim.objects().filter(|o| o.mover.is_some()) {
        let exit = o.mover.as_ref().unwrap().exit;
        let half = Shape::of(o).bound_half();
        for (building, door, lo, hi) in &doors {
            let overlaps = match o.def().radius() {
                Some(radius) if exit != Some(*building) => o.pos.distance(o.pos.clamp(*lo, *hi)) < radius,
                _ => door.holds(o.pos, half),
            };
            assert_eq!(
                overlaps,
                exit == Some(*building),
                "tick {}: #{} at {} and the doorway of #{}",
                sim.tick(),
                o.id.0,
                o.pos,
                building.0
            );
        }
        if exit.is_none() && !out.contains(&o.id) {
            out.push(o.id);
        }
        assert!(exit.is_none() || !out.contains(&o.id), "#{} went back in", o.id.0);
    }
}

pub(super) fn run_checked(t: &mut TestSim, until: Tick) {
    let mut out = Vec::new();
    while t.sim().tick() < until {
        step_checked(t, &mut out);
    }
}
