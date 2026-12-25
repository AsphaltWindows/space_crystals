//! The vehicle deploy model: a unit of a pair of types becomes the pair's other type in place, by an order that takes
//! its type's frames and can't be cancelled. The Artillery Rig's Deploy and Undeploy
//! (`factions/gdo/units/artillery_rig.md > Modes`): deploy is an order, not a mode switch. With a mode switch the
//! unit's type changes instantly and the unit catches up in its own time. With deployment, the deploying process is
//! what actually changes the unit: it stays the mobile type until the process completes. Kept apart from the toggles
//! (`crate::toggle`: the Riot Shield, a Weapon Conversion), from a transformation (`crate::transform`) and from the
//! Drone's Deploy (`crate::deploy`: a Drone turns into a Beacon at once, cancellably).
//!
//! - **Data, not code**: each type of a pair has a row, `UnitDef::vehicle_deploy` ([`VehicleDeploy`]: the type it
//!   becomes, `into`, and its frames). Nothing here names a type: the Artillery Rig's two rows make it deploy (48
//!   frames into the Artillery Rig (Deployed)) and undeploy (48 frames back); the Laser Battery and the Transport are a
//!   row on each of their types.
//! - **The order** (`OrderKind::VehicleDeploy`, the panel's R, Deploy when mobile and Undeploy when deployed): it is
//!   queueable with Shift. It names the type the unit becomes, so that only the units
//!   that deploy into it take it ([`can_take`]: a Deploy pressed twice is no Undeploy).
//! - **While it deploys** ([`is_deploying`]): from its start in
//!   phase 5a (`orders::vehicle_deploy`) the unit stands where it stopped, with no goal (a vehicle with momentum brakes
//!   to a complete stop first, as at any order that stops it: `Mover::stop`, and its frames wait for that: the
//!   timing, below); it engages nothing, its turret locks nothing and
//!   picks nothing (it can't attack now, `orders::world::Unit::weapons`), so phase 5e starts no attack sequence for it, a
//!   shot already under way landing as it would; and with an order it yields to no one and nothing pushes it
//!   (`movement::yielding`). It stays its type until the process completes, fully attackable.
//! - **Not cancellable**: an order given meanwhile goes behind it (`Orders::give`, `Sim::drop_orders`): the last order
//!   given without Shift is held and runs first once the deploy completes, the Shift-queued ones after it. A Stop is
//!   held as any order: it takes the held orders off, and the deploy goes on.
//! - **The gate** (`Sim::check_order`): it skips its per-unit capability filters for a deploying unit; its target
//!   checks still apply. Orders arriving during deploying are stored, not executed or rejected; when deploying
//!   completes, they are validated against the deployed type. A unit that deploys takes an
//!   order whatever its type can do now, so that the mobile Rig holds an Attack it will carry out deployed, but a
//!   vehicle deploy ([`Reject::Deploying`]: Undeploy is only available once deployment is complete). Every other
//!   unit takes an order its type can carry out ([`can_take`]), which adds to the gate's own rules that a unit whose
//!   type can't move ignores an order that would take it somewhere ([`moves`], [`immobile`]).
//!   An order given with Shift to a unit that doesn't deploy now is judged against the type the unit will be when it
//!   runs, after the deploys queued before it ([`kind_then`], [`can_take_queued`]; `systems/mechanics/modes.md >
//!   Archetype: Deploy (an order)`): a Move Shift-queued behind an Undeploy is taken, a Deploy behind a Deploy isn't.
//! - **Completion** (the step right after the Modes step, before phase 5a, `Sim::step_vehicle_deploys`): the
//!   frame that is the deploy's last done, the unit becomes a unit of type `into` (`Sim::change_kind`: the same object,
//!   its orders and its move kept, its attack the new type's, a `SimEvent::KindChanged`, which moves it to its new
//!   SelectionGroup on the client), its deploy order ends, and each order of its queue
//!   is checked against the new type ([`can_take`], the gate's rule): one it can't carry out is dropped, with a
//!   `SimEvent::OrderDropped`, which the client says as the usual unavailable-command feedback. The unit acts as its
//!   new type from that tick's first phase on, its held order first. The orders queued behind a later deploy it keeps
//!   are checked as that one completes, against the type it makes.
//! - **Timing** (as `docs/architecture/economy.md > Economy > Recipe timing` counts frames): a deploy of N frames given
//!   in tick `t` to a unit at rest with nothing before it starts in phase 5a of `t`; the unit deploys in ticks `t` to
//!   `t + N - 1` as its old type, and is its new type from tick `t + N` on, whose step completes the deploy. A unit
//!   that still has momentum (`Mover::momentum`) brakes first (`systems/mechanics/modes.md > Archetype: Deploy (an
//!   order)`): its frames start in the tick `t + B` whose phase 5d brings its momentum to zero ([`switching`]), the
//!   step taking no frame before, so it is its new type from tick `t + B + N` on. The same holds for a targeted deploy
//!   whose unit arrives at its site still moving: its deploy starts on arrival, and its frames once it is at rest and
//!   has turned (below): a turn of `K` ticks makes it its new type from tick `t + B + K + N` on.
//! - **The drive** (`VehicleDeploy::advances`, the Transport's Burrow and Surface;
//!   `factions/syndicate/units/subterranean_transport.md > Burrowing and surfacing drive it forward one length`): the
//!   unit stands on one spot through its deploy's frames, and ends it one of its lengths straight ahead along its
//!   facing ([`drive`]). It jumps there in one frame, without a slide (`Object::prev_pos` too), the frame in which it
//!   leaves the ground or goes under: a Surface's first ([`driven`]), any other deploy's last. Until then it stands
//!   where its deploy began ([`start_pos`]), from then on where it leaves it ([`end_pos`]). Its facing and the rest of
//!   the model stay as above.
//! - **The targeted form** (`VehicleDeploy::targeted`; `systems/mechanics/modes.md > Archetype: Deploy (an order)`,
//!   its parameters): its order, `OrderKind::VehicleDeployAt`, names the site of the structure the unit becomes, by
//!   its footprint's top-left tile and its orientation ([`site`]). Its gate, its walk, its check on arrival and its
//!   pending site are a
//!   worker build's (`core/entities.md > Placement Validation > Worker-Built Structures` and
//!   `core/entities.md > Lingering build ghosts`;
//!   `sim/vehicle_deploy.rs`, `orders::build`, `Sim::pending_builds`). On arrival the deploy starts where the unit
//!   stands, and runs as the deploy in place, held orders and all. From then on its site blocks the ground units
//!   ([`site_under_way`], `paths::blocking`). At rest, before its first frame, the unit turns in place to its
//!   [`facing`], its front towards the structure's Side B (`factions/gdo/units/prospector.md > Deploy into Outpost
//!   (ability)`), by at most its SpinRate a tick (`MovementAttrs::spin_rate`), in the step that takes the frames,
//!   each tick of the turn taking none ([`step`]): `⌈angle ÷ SpinRate⌉` ticks, none for a unit that faces so already.
//!   The turn is the deploy's in every other respect: not cancellable, its orders held, attacking nothing; it changes
//!   the unit's facing alone, as an aim spins a hull, and contact doesn't stop it. At completion the unit becomes the
//!   structure on its site, turned as ordered, its damage taken carried over (`factions/gdo/units/prospector.md`), and
//!   its orders are all dropped, a structure carrying out none.
//! - **Its cost** (`economy::army`): from its first frame ([`frames_started`]), past the braking and the turn, a unit
//!   costs what its new type costs.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::Vec2;

use crate::augmentation::Research;
use crate::combat;
use crate::defs::{Domain, ObjectKind, VehicleDeploy};
use crate::economy::RATIO_ONE;
use crate::object::Object;
use crate::object::Placement;
use crate::orders::{Behaviour, OrderKind};
use crate::progress::Progress;
use crate::scenario::BuildingOrientation;
use crate::sides::SideLetter;
use crate::sim::Reject;
use crate::units::TilePos;
use crate::{aircraft, carry, math, tether};

/// The deploy of a `kind` unit, its def's (`UnitDef::vehicle_deploy`): the type it becomes and the frames that takes.
/// `None` for a type that doesn't deploy.
pub fn def_of(kind: ObjectKind) -> Option<VehicleDeploy> {
    kind.def().unit.as_ref()?.vehicle_deploy
}

/// How far a `kind` unit's deploy drives it straight ahead, su (module docs, the drive): its Silhouette's length if its
/// row advances (`VehicleDeploy::advances`), else 0.
pub fn drive(kind: ObjectKind) -> f32 {
    match def_of(kind) {
        Some(deploy) if deploy.advances => kind.def().silhouette().map_or(0.0, |silhouette| silhouette.x),
        _ => 0.0,
    }
}

/// Where `o`'s deploy leaves it (module docs, the drive): its position moved on along its facing by its type's
/// [`drive`] until its deploy has driven it ([`driven`]), the spot Burrow's and Surface's checks take; where it stands
/// from then on, and for a deploy that doesn't drive it.
pub fn end_pos(o: &Object) -> Vec2 {
    match driven(o) {
        true => o.pos,
        false => o.pos + math::facing_vector(o.facing) * drive(o.kind),
    }
}

/// Where `o`'s deploy began (module docs, the drive): its position moved back along its facing by its type's
/// [`drive`] once its deploy has driven it ([`driven`]); where it stands until then, and for a unit that doesn't
/// deploy or a deploy that doesn't drive it.
pub fn start_pos(o: &Object) -> Vec2 {
    match driven(o) {
        true => o.pos - math::facing_vector(o.facing) * drive(o.kind),
        false => o.pos,
    }
}

/// Whether `o` is a deploy under way that has driven it (module docs, the drive): a Surface whose first frame is done.
/// Any other deploy drives its unit with its last frame, which ends it.
fn driven(o: &Object) -> bool {
    under_way(o).is_some_and(|(into, progress)| progress.elapsed > 0 && drives_first(o.kind, into))
}

/// Whether a `kind` unit's deploy into `into` drives it with its first frame (module docs, the drive): a Surface, the
/// unit on the spot it surfaces onto from then on (`crate::underground::surfaces`).
fn drives_first(kind: ObjectKind, into: ObjectKind) -> bool {
    crate::underground::surfaces(kind, into)
}

/// Whether a `kind` unit deploys into a unit of type `into`: what a vehicle deploy order asks of the units it goes to.
pub fn deploys_into(kind: ObjectKind, into: ObjectKind) -> bool {
    def_of(kind).is_some_and(|deploy| deploy.into == into)
}

/// Whether a `kind` unit deploys into a structure of type `into` at a site: what a targeted deploy order
/// (`OrderKind::VehicleDeployAt`) asks of the unit it goes to (`VehicleDeploy::targeted`).
pub fn deploys_at(kind: ObjectKind, into: ObjectKind) -> bool {
    def_of(kind).is_some_and(|deploy| deploy.targeted && deploy.into == into)
}

/// The footprint of the structure of type `into` that a targeted deploy with the top-left tile `origin` puts down,
/// turned by `orientation` (`core/entities.md > Structure Type`): what the gate, the walk, the arrival, the blocking
/// and the completion take.
pub fn site(into: ObjectKind, origin: TilePos, orientation: BuildingOrientation) -> Placement {
    let unturned = Placement::new(origin, into.def().footprint);
    let (w, h) = match orientation.swaps_axes() {
        true => (unturned.h, unturned.w),
        false => (unturned.w, unturned.h),
    };
    Placement {
        w,
        h,
        rotation: orientation.rotation,
        flip_h: orientation.flip_h,
        flip_v: orientation.flip_v,
        ..unturned
    }
}

/// The facing a unit takes before the frames of its targeted deploy into a structure of type `into` turned by
/// `orientation`: its front towards the structure's Side B (`factions/gdo/units/prospector.md > Deploy into Outpost
/// (ability)`; `crate::sides`), radians as `Object::facing` counts them. `None` for a structure without a Side B,
/// which takes no turn.
pub fn facing(into: ObjectKind, orientation: BuildingOrientation) -> Option<f32> {
    let sides = crate::sides::sides(into, orientation)?;
    let side = sides.iter().position(|&letter| letter == SideLetter::B)?;
    Some(match crate::sides::DIRECTIONS[side] {
        (1, 0) => 0.0,
        (0, 1) => FRAC_PI_2,
        (-1, 0) => PI,
        _ => -FRAC_PI_2,
    })
}

/// `o`'s targeted deploy under way, once it has started (module docs): the structure it becomes and its site, which
/// blocks the ground units until the structure stands on it (`paths::blocking`).
pub fn site_under_way(o: &Object) -> Option<(ObjectKind, Placement)> {
    let active = o.orders.as_ref()?.current.as_ref()?;
    match (active.order.kind, &active.state) {
        (
            OrderKind::VehicleDeployAt {
                into,
                origin,
                orientation,
            },
            Behaviour::VehicleDeploy(_),
        ) => Some((into, site(into, origin, orientation))),
        _ => None,
    }
}

/// Whether `o` deploys now (module docs): its current order is a vehicle deploy that has started (`Orders::deploying`).
pub fn is_deploying(o: &Object) -> bool {
    o.orders.as_ref().is_some_and(|orders| orders.deploying())
}

/// Whether `o`'s deploy has taken its first frame (module docs: the timing): its braking and its turn are behind it.
/// From that tick on it costs what its new type costs (`economy::army`).
pub fn frames_started(o: &Object) -> bool {
    under_way(o).is_some_and(|(_, progress)| progress.elapsed > 0)
}

/// `o`'s deploy under way, if it deploys: the type it becomes and the frames done of its type's, which the client shows
/// (its InfoPanel's line and its R's bar).
pub fn under_way(o: &Object) -> Option<(ObjectKind, Progress)> {
    let active = o.orders.as_ref()?.current.as_ref()?;
    match (active.order.kind, &active.state) {
        (
            OrderKind::VehicleDeploy { into } | OrderKind::VehicleDeployAt { into, .. },
            Behaviour::VehicleDeploy(progress),
        ) => Some((into, *progress)),
        _ => None,
    }
}

/// Whether a `kind` unit can't move at all, by its def: its MaxSpeed is 0, so that cannot-move and never-yields
/// follow from the existing rules. The Artillery Rig (Deployed) and the Laser Battery (Deployed). `false` for a type
/// that isn't a unit.
pub fn immobile(kind: ObjectKind) -> bool {
    kind.def()
        .unit
        .as_ref()
        .is_some_and(|unit| unit.movement.max_speed() <= 0.0)
}

/// Whether an order of `kind` takes its unit somewhere, its point being where the unit goes: a unit that can't move
/// can't carry one out ([`immobile`]; `factions/gdo/units/artillery_rig.md > Modes`). A Move, to a point or to an
/// object, an Attack Move, a Patrol and a Reverse; a worker's jobs, an Enter, and an aircraft's flight to its Airfield.
/// Not an Attack nor an Attack Ground, which a unit in range carries out where it stands (an immobile unit's with its
/// target inside its MinRange fails: `systems/controls/command_behaviors.md > AttackingObject > Target inside
/// MinRange`), nor a Hold or a Stop, nor the orders carried out where the unit stands. **Reading**: the design names
/// the Move alone; an Attack Move and a Patrol are moves too, whose attacks are on the way.
pub fn moves(kind: OrderKind) -> bool {
    kind.spec().moves
}

/// The one `can_take(object, order)`: why `o`, as it is now, can't carry out an order of `kind`, if it can't; `target`
/// is the domain of an Attack's target as `o`'s owner knows it (a structure stands on the ground), and `research` its
/// owner's levels, which its weapon follows (`combat::weapons`). The gate asks it of every unit an order goes to but the
/// ones that deploy (`Sim::check_order`), and a completed deploy of each order its unit held or queued
/// (`Sim::step_vehicle_deploys`), so that both judge an order by the same rules: those of the unit on its own that a
/// change of type can break, each the gate's.
/// - **A vehicle deploy**: its type deploys into the type the order names, in place or at a site as the order's form
///   is (`VehicleDeploy::targeted`), else [`Reject::LacksAbility`]; and it doesn't deploy now, else
///   [`Reject::Deploying`].
/// - **An Attack**: its type takes Attack orders (`combat::takes_attack_orders`, the mobile Rig's doesn't: it has no
///   attack), else [`Reject::CannotAttack`]; its weapon targets the target's domain (`systems/combat.md > ValidTarget`
///   3, the deployed Rig's shell has TargetDomain Ground), else [`Reject::CannotHit`]; and an aircraft has ammo
///   left, else [`Reject::OutOfAmmo`].
/// - **An Attack Ground**: its weapon can target the ground (`combat::can_target_ground`), else
///   [`Reject::CannotTargetGround`]; with ammo, as an Attack.
/// - **A Reverse**: it can back up (`UnitDef::can_reverse`), else [`Reject::CannotReverse`].
/// - **An Unload All**: it is a carrier that unloads now (`carry::loads`: the Subterranean Transport above
///   ground), else [`Reject::LacksAbility`].
/// - **An order that takes it somewhere** ([`moves`]): its type can move ([`immobile`]), else [`Reject::CannotMove`];
///   and its drone isn't out (`tether::holds`), else [`Reject::DroneOut`].
///
/// The rules of the other orders, a worker's, a caster's, a launcher's, an aircraft's flight home, are the gate's
/// alone (`Sim::check_order`): no pair's types differ in them, neither of the Rig's being a worker, a caster, a
/// launcher or an aircraft.
pub fn can_take(o: &Object, kind: OrderKind, target: Option<Domain>, research: Research) -> Result<(), Reject> {
    match kind {
        OrderKind::VehicleDeploy { into } | OrderKind::VehicleDeployAt { into, .. } => {
            let at = matches!(kind, OrderKind::VehicleDeployAt { .. });
            if !(def_of(o.kind)).is_some_and(|deploy| deploy.into == into && deploy.targeted == at) {
                return Err(Reject::LacksAbility);
            }
            if is_deploying(o) {
                return Err(Reject::Deploying);
            }
        }
        OrderKind::Attack(id) => {
            if !combat::takes_attack_orders(o.kind) && !crate::relay::armed(o) {
                return Err(Reject::CannotAttack);
            }
            if let Some(domain) = target
                && !combat::weapons(o, research, &mut combat::WeaponSlots::default()).can_hit(domain)
            {
                return Err(Reject::CannotHit(id));
            }
            // One that rearms in its network takes it, as the gate does (`Sim::takes_attack_for_ammo`).
            if !aircraft::armed(o) && !aircraft::unarmed_in_network(o) {
                return Err(Reject::OutOfAmmo);
            }
        }
        OrderKind::AttackGround(_) => {
            if !combat::weapons(o, research, &mut combat::WeaponSlots::default()).targets_ground() {
                return Err(Reject::CannotTargetGround);
            }
            // As an Attack (`factions/syndicate/units/specter.md > Attack`).
            if !aircraft::armed(o) && !aircraft::unarmed_in_network(o) {
                return Err(Reject::OutOfAmmo);
            }
        }
        OrderKind::Reverse(_) if !o.def().unit.as_ref().is_some_and(|unit| unit.can_reverse()) => {
            return Err(Reject::CannotReverse);
        }
        // A Docked carrier's is the sim's to judge, by its structure (`Sim::check_unload`).
        OrderKind::UnloadAll if !carry::def_of(o).is_some_and(carry::docks) && !carry::loads(o, None) => {
            return Err(Reject::LacksAbility);
        }
        _ => {}
    }
    // A relaying unit is locked in (`crate::relay`): it takes only a Stop or another Relay.
    if crate::relay::locked_in(o) && !crate::relay::allows(kind) {
        return Err(Reject::Relaying);
    }
    if moves(kind) && immobile(o.kind) {
        return Err(Reject::CannotMove);
    }
    if !tether::allows(kind) && tether::holds(o) {
        return Err(Reject::DroneOut);
    }
    Ok(())
}

/// The type `o` will be once the vehicle deploys among its orders are done, the one under way and those queued
/// (`systems/mechanics/modes.md > Archetype: Deploy (an order)`: each order is then checked against the new type):
/// what an order Shift-queued now is judged against ([`can_take_queued`]). Each deploy in turn makes the
/// type it names if the type before it deploys into that one; one that doesn't changes nothing, dropped as the deploy
/// before it completes (`Sim::step_vehicle_deploys`). Driven by the defs' pairs (`UnitDef::vehicle_deploy`): its type
/// now for a unit with no deploy among its orders.
pub fn kind_then(o: &Object) -> ObjectKind {
    let Some(orders) = &o.orders else {
        return o.kind;
    };
    let current = orders.current.iter().map(|active| active.order.kind);
    let queued = orders.queue.iter().map(|order| order.kind);
    current.chain(queued).fold(o.kind, |kind, order| match order {
        OrderKind::VehicleDeploy { into } | OrderKind::VehicleDeployAt { into, .. } if deploys_into(kind, into) => into,
        _ => kind,
    })
}

/// [`can_take`] for an order of `kind` given with Shift to `o`, which doesn't deploy now: why the unit it will be when
/// the order runs can't carry it out, if it can't. That unit is `o` of the type [`kind_then`] makes, with no deploy
/// under way (those before the order done), as `Sim::change_kind` leaves it: the same object, of the new type. The
/// gate's (`Sim::check_order`); an order it takes is checked again, against the type the deploy right before it makes,
/// as that one completes (`Sim::step_vehicle_deploys`). Behind a deploy into a structure, which carries out no order,
/// none is taken ([`Reject::LacksAbility`]).
pub fn can_take_queued(o: &Object, kind: OrderKind, target: Option<Domain>, research: Research) -> Result<(), Reject> {
    let then = kind_then(o);
    if then == o.kind {
        return can_take(o, kind, target, research);
    }
    if then.def().unit.is_none() {
        return Err(Reject::LacksAbility);
    }
    let mut later = o.clone();
    later.kind = then;
    if let Some(orders) = &mut later.orders {
        orders.current = None;
    }
    can_take(&later, kind, target, research)
}

/// The state a deploy of a `kind` unit starts with, as its order starts in phase 5a (`orders::vehicle_deploy`): none of
/// its type's frames done. A unit of a type that doesn't deploy has none to do (a save edited by hand): its deploy
/// completes at the next step, into the type its order names.
pub(crate) fn begin(kind: ObjectKind) -> Progress {
    Progress::new(def_of(kind).map_or(0, |deploy| deploy.frames))
}

/// Whether `o`'s deploy stands at rest, its turn or its frames under way ([`is_deploying`] and at rest: module docs,
/// the timing): a deploy whose unit still brakes off its momentum has started neither. A turn changes the unit's facing
/// alone, never its position.
pub fn switching(o: &Object) -> bool {
    is_deploying(o) && at_rest(o)
}

/// Whether `o` carries no momentum (`Mover::momentum`): a unit without a mover never does.
fn at_rest(o: &Object) -> bool {
    o.mover.as_ref().is_none_or(|mover| mover.momentum == glam::Vec2::ZERO)
}

/// One frame of `o`'s deploy, if it deploys at rest (the step before phase 5a, `Sim::step_vehicle_deploys`): the type it
/// becomes once this frame was the last of its deploy's, with its site for a targeted deploy ([`site`]); `None` while
/// frames are left, while it still brakes (no frame taken: [`switching`]), while a targeted deploy turns to its
/// [`facing`] before its first frame (no frame taken: [`turn`]), in stasis or disabled (`crate::acts::held`) or for a
/// unit that doesn't deploy.
pub(crate) fn step(o: &mut Object, research: Research) -> Option<(ObjectKind, Option<Placement>)> {
    if !at_rest(o) {
        return None;
    }
    let held = crate::acts::held(o);
    let spin = o.movement(research).and_then(|movement| movement.spin_rate());
    let facing = &mut o.facing;
    let active = o.orders.as_mut()?.current.as_mut()?;
    let (into, at, wanted) = match active.order.kind {
        OrderKind::VehicleDeploy { into } => (into, None, None),
        OrderKind::VehicleDeployAt {
            into,
            origin,
            orientation,
        } => (
            into,
            Some(site(into, origin, orientation)),
            self::facing(into, orientation),
        ),
        _ => return None,
    };
    let (first, done) = match &mut active.state {
        // A deploy in stasis or disabled holds its frame, and its turn (`crate::acts::held`).
        Behaviour::VehicleDeploy(_) if held => return None,
        Behaviour::VehicleDeploy(progress) => {
            // A tick of its turn takes no frame (module docs, the targeted form).
            if progress.elapsed == 0 && turn(facing, wanted, spin) {
                return None;
            }
            (progress.elapsed == 0, progress.step(RATIO_ONE))
        }
        _ => return None,
    };
    // The whole drive in one frame, without a slide (module docs).
    let drive = drive(o.kind);
    let drives = match drives_first(o.kind, into) {
        true => first,
        false => done,
    };
    if drive > 0.0 && drives {
        o.pos += math::facing_vector(o.facing) * drive;
        o.prev_pos = o.pos;
    }
    done.then_some((into, at))
}

/// A targeted deploy's turn before its first frame (module docs): `facing` turned towards `wanted` by at most `spin`,
/// the unit's SpinRate at rest (`MovementAttrs::spin_rate`); whether it turned in this tick, which then takes no frame.
/// A facing within the rounding of `wanted` is set onto it, unturned; a unit without a spin, or a deploy without a
/// facing, takes no turn.
fn turn(facing: &mut f32, wanted: Option<f32>, spin: Option<f32>) -> bool {
    let (Some(wanted), Some(spin)) = (wanted, spin.filter(|&spin| spin > 0.0)) else {
        return false;
    };
    if math::wrap_angle(wanted - *facing).abs() <= math::TURN_ROUNDING {
        *facing = wanted;
        return false;
    }
    math::turn_toward(facing, wanted, spin);
    true
}

#[cfg(test)]
mod tests;
