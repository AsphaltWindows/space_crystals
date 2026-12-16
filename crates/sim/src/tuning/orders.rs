//! Orders and behaviours (`systems/controls/behaviors.md`): the leashes, Proximity, Patrol's failed legs, the
//! auto-targeting's retries and priorities, and when the reach rule judges an enemy again (`crate::orders`).

use crate::math;
use crate::units::{SU_PER_GU, Tick, secs};

tunables! {
    /// The tunables of orders (module docs).
    Orders;

    /// `systems/controls/behaviors.md > BaseAutoTargeting > Global Constant: IdleLeashDistance`: 4 grid units. An idle
    /// unit farther than this from where it acquired its target disengages and returns.
    idle_leash_gu: f32 = 4.0,

    /// `systems/controls/command_behaviors.md > AttackMovingToLocation > Global Constant: AttackMoveLeashDistance`: 6
    /// grid units, measured from the leg's PathReference. It limits chasing only: a unit won't
    /// move farther than this from the PathReference to chase a target out of weapon range (`orders::travel::march`).
    attack_move_leash_gu: f32 = 6.0,

    /// `systems/controls/command_behaviors.md > MovingToObject > Proximity`: "within proximity" is
    /// at most 8 space units from the unit's Silhouette to the object's shape, edge to edge.
    proximity_su: f32 = 8.0,

    /// `systems/controls/command_behaviors.md > Patrolling > Failed legs`: this many failed legs
    /// in a row end a Patrol.
    patrol_failed_legs: u8 = 2,

    /// An idle unit that acquired an enemy by itself and couldn't get to it doesn't acquire that same enemy again for
    /// this many ticks, so that it doesn't set off for it again every tick: `systems/controls/behaviors.md >
    /// BaseAutoTargeting > Unreachable auto-targets`. 2 s.
    give_up_retry_ticks: Tick = secs(2.0),

    /// An enemy that has moved this far from where it was judged (a meaningful distance) is judged again, space units.
    /// A placeholder (the Director's): 1 grid unit.
    rejudge_move_su: f32 = SU_PER_GU,

    /// A rejection by the reach rule is judged again once the unit stands this far from where it judged, space units. A
    /// placeholder of the design's (`tests/attack_move_perf.rs` measures it): 1 grid unit.
    rejudge_self_su: f32 = SU_PER_GU,

    /// The rotation a target needs is compared in steps of 45° (a placeholder), radians
    /// (`systems/controls/behaviors.md > TurretAutonomousScanning > Target Selection Priority` 2).
    rotation_step: f32 = math::PI / 4.0,

    /// `systems/controls/command_behaviors.md > AttackingObject`, step 4's Pursuit braking: a chaser brakes only while
    /// its target would stay this far inside its Range, as the distance its top speed covers in this time, so that it
    /// is the same distance at any tick rate (`orders::engage::close_in`). Placeholder (the design's): a sixteenth of a
    /// second.
    pursuit_margin_ticks: Tick = secs(0.0625),

    /// `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`: how far beyond its MinRange
    /// a unit backs off from a target inside it, grid units (`orders::engage::too_close`).
    back_off_gu: f32 = 1.0,

    /// `systems/controls/command_behaviors.md > AttackingObject > Can't aim from where it stands`: a unit that must
    /// move to attack looks for a spot it can on rings round it this far apart, at points this far apart along each,
    /// space units (`orders::aim`). Placeholder (not in the design: how finely the unit looks for its spot).
    aim_spot_step_su: f32 = 16.0,

    /// How far from the unit it looks for that spot at most, grid units (`orders::aim`). Placeholder (not in the
    /// design: how far the unit looks).
    aim_spot_radius_gu: f32 = 4.0,

    /// A unit that can't turn in place, with a narrow turret (the Assault Bike, the Raptor), can't come round onto a
    /// target that lies inside either of the circles it turns on or less than this beyond their rims, space units
    /// (`orders::aim`, whose margin adds the weapon's MinRange). Placeholder (not in the design: how far out a wheeled
    /// vehicle needs a target to point it into its arc): 1 grid unit.
    aim_turn_margin_su: f32 = SU_PER_GU,

    /// A unit on an order's own target that finds no spot within `aim_spot_radius_gu` looks this far from it at most,
    /// at the tiles' centres, its way there however long, grid units (`orders::aim`). Placeholder (not in the design:
    /// how far the unit looks once no spot is near).
    aim_spot_far_gu: f32 = 16.0,

    /// `systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing position: a unit
    /// whose turret's arc is less than a full turn plans its way to a firing position once its centre is within its
    /// Range plus this of its target's shape, and drives at most the time twice this takes at its MaxSpeed, so that a
    /// way round a short wall counts, grid units (`orders::engage::close_in`, `orders::approach`). Placeholder (not in
    /// the design: how near a unit plans its way and how far it looks).
    approach_reach_gu: f32 = 8.0,

    /// `systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle` (Acquisition reach): the sight part of
    /// a unit's acquisition reach is its unbuffed SightRange less this, grid units: 1, more than half a tile's
    /// diagonal, so a target within it is on a tile the unit itself sees (`orders::world::scan::Acquisition`).
    acquisition_sight_inset_gu: f32 = 1.0,
}
