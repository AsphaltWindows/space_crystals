//! The vehicle deploys' step (Progress and completion in a Sim step right after
//! `step_modes`, before 5a; the model is `crate::vehicle_deploy`'s): each deploy under way takes its frame, and one
//! whose frames are done completes, through `Sim::change_kind`, its unit's held and queued orders checked against the
//! new type. A targeted deploy's gate and its arrival at its site, which starts it
//! (`crate::vehicle_deploy`, the targeted form).

use super::Sim;
use super::gate::Reject;
use crate::augmentation::Research;
use crate::defs::{Domain, ObjectKind};
use crate::deploy::on_site;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::object::Placement;
use crate::orders::{Behaviour, OrderKind};
use crate::placement::PlacementCheck;
use crate::scenario::BuildingOrientation;
use crate::units::TilePos;
use crate::{underground, vehicle_deploy};

impl Sim {
    /// The step right after the Modes step (`docs/architecture/tick-pipeline.md > Tick pipeline`), for the units before `first_new`, in
    /// id order: each one that deploys takes one frame of its deploy (`vehicle_deploy::step`), and each whose last frame
    /// that was completes its deploy ([`Sim::complete_vehicle_deploy`]). Before phase 5a, so that the unit acts as its
    /// new type from the tick's first phase, its held order first; a deploy that 5a starts takes its first frame at the
    /// next tick's step (`vehicle_deploy`'s timing).
    pub(super) fn step_vehicle_deploys(&mut self, first_new: ObjectId) {
        // A Burrow or a Surface waits for its check before its first frame (`crate::underground`, their checks).
        let mut digging = Vec::new();
        let research = Research::new(&self.players);
        let mut done: Vec<(ObjectId, (ObjectKind, Option<Placement>))> = (self.objects.range_mut(..first_new))
            .filter_map(|(&id, o)| {
                if let Some(into) = underground::dig_to_start(o) {
                    digging.push((id, into));
                    return None;
                }
                vehicle_deploy::step(o, research).map(|done| (id, done))
            })
            .collect();
        for (id, into) in digging {
            if self.dig_starts(id, into)
                && let Some(finished) =
                    (self.objects.get_mut(&id)).and_then(|o| vehicle_deploy::step(o, Research::new(&self.players)))
            {
                done.push((id, finished));
            }
        }
        for (id, (into, site)) in done {
            match site {
                Some(site) => self.complete_deploy_at(id, into, site),
                None => self.complete_vehicle_deploy(id, into),
            }
        }
    }

    /// The gate for `OrderKind::VehicleDeployAt` (`crate::vehicle_deploy`, the targeted form), given `units`, the
    /// player's units that take orders: the units among them whose type deploys into `into` at a site
    /// ([`vehicle_deploy::deploys_at`]), exactly one, as the unit becomes the structure (one placement each, as for a
    /// Drone's Deploy, `Sim::check_deploy`): else [`Reject::NoWorkers`] or [`Reject::SeveralConstructors`]. Its site
    /// must be allowed as far as the player knows, the sites of its pending worker builds reserved
    /// ([`Sim::vehicle_deploy_check`]): else [`Reject::Unplaceable`] with the first problem.
    pub(crate) fn check_deploy_at(
        &self,
        units: Vec<ObjectId>,
        (into, origin, orientation): (ObjectKind, TilePos, BuildingOrientation),
        queued: bool,
    ) -> Result<Vec<ObjectId>, Reject> {
        let deployers: Vec<ObjectId> = (units.into_iter())
            .filter(|id| (self.objects.get(id)).is_some_and(|o| vehicle_deploy::deploys_at(o.kind, into)))
            .collect();
        let unit = match deployers[..] {
            [] => return Err(Reject::NoWorkers),
            [unit] => unit,
            _ => return Err(Reject::SeveralConstructors),
        };
        let check = (self.vehicle_deploy_check(unit, into, (origin, orientation), queued)).ok_or(Reject::NoWorkers)?;
        if let Some(problem) = check.first_problem() {
            return Err(Reject::Unplaceable(problem));
        }
        Ok(vec![unit])
    }

    /// Unit `unit` is at the end of its walk to the site of its targeted deploy into an `into` at `origin`, turned by
    /// `orientation` (`core/entities.md > Placement Validation > Worker-Built Structures`: validated on arrival). If
    /// it overlaps the footprint ([`on_site`]) and the site is valid on the truth (`Sim::arrival_check`, the unit
    /// itself left out), its deploy starts where it stands: its order's state becomes a deploy's, none of its type's
    /// frames done (`vehicle_deploy::begin`), and the site blocks from phase 5b on (`paths::blocking`). Otherwise the
    /// order fails as a worker's Build does (`Sim::arrive_to_build`): it ends, the unit stops and idles, its queued
    /// orders going on from the next tick, with a `SimEvent::BuildFailed` whose problems are the arrival check's, none
    /// if it stopped short of the footprint.
    pub(super) fn arrive_to_deploy(
        &mut self,
        unit: ObjectId,
        (into, origin, orientation): (ObjectKind, TilePos, BuildingOrientation),
    ) {
        let Some(o) = self.objects.get(&unit) else {
            return;
        };
        let site = vehicle_deploy::site(into, origin, orientation);
        let reached = vehicle_deploy::deploys_at(o.kind, into) && on_site(o.kind, o.pos, &site);
        let problems = match reached {
            true => self.arrival_check(Some(unit), into, origin, orientation),
            false => PlacementCheck::default(),
        };
        let deploys = reached && problems.is_valid();
        let Some(o) = self.objects.get_mut(&unit) else {
            return;
        };
        let kind = o.kind;
        if let Some(mover) = &mut o.mover {
            mover.stop();
        }
        let Some(orders) = &mut o.orders else {
            return;
        };
        if deploys {
            if let Some(active) = &mut orders.current {
                active.state = Behaviour::VehicleDeploy(vehicle_deploy::begin(kind));
            }
            return;
        }
        orders.current = None;
        self.events.push(SimEvent::BuildFailed {
            worker: unit,
            kind: into,
            origin,
            orientation,
            problems,
        });
    }

    /// Unit `id`'s targeted deploy is done (`crate::vehicle_deploy`, the targeted form): it becomes the structure of
    /// type `into` on `site` (`Sim::change_kind`), the damage it had taken carried over
    /// (`factions/gdo/units/prospector.md`: its HP the structure's MaxHP less that damage, at least 1). A structure
    /// carries out no order: each it held or queued is dropped, in order, with a `SimEvent::OrderDropped`. Its Unit
    /// Control goes with the unit, and it counts as a building from this tick on, by its kind.
    fn complete_deploy_at(&mut self, id: ObjectId, into: ObjectKind, site: Placement) {
        let Some(o) = self.objects.get_mut(&id) else {
            return;
        };
        let damage = (o.def().max_hp).zip(o.hp).map_or(0.0, |(max, hp)| (max - hp).max(0.0));
        let dropped: Vec<OrderKind> = (o.orders.as_mut())
            .map(|orders| {
                orders.current = None;
                orders.queue.drain(..).map(|order| order.kind).collect()
            })
            .unwrap_or_default();
        if !self.change_kind(id, into, Some(site)) {
            return;
        }
        if let Some(o) = self.objects.get_mut(&id)
            && let Some(max) = o.def().max_hp
        {
            o.hp = Some((max - damage).max(1.0));
        }
        for order in dropped {
            self.events.push(SimEvent::OrderDropped { unit: id, order });
        }
    }

    /// Unit `id`'s deploy is done (`factions/gdo/units/artillery_rig.md > Modes`): it becomes an Artillery Rig
    /// (Deployed) (type and SelectionGroup) when deploying finishes: its deploy order ends, and it becomes a unit of
    /// type `into` (`Sim::change_kind`, with its `SimEvent::KindChanged`: the same object, its orders and its move
    /// kept, its attack the new type's). Then each order is checked against the deployed unit: one it can't carry out
    /// is dropped, and the next one is tried: each of its queue, in order, by the gate's rule
    /// (`vehicle_deploy::can_take`), the target of an Attack as its owner knows it; each it drops with a
    /// `SimEvent::OrderDropped`. Phase 5a starts the first one it keeps, the held order if it holds one.
    ///
    /// A targeted deploy completes by [`Sim::complete_deploy_at`].
    fn complete_vehicle_deploy(&mut self, id: ObjectId, into: crate::defs::ObjectKind) {
        if let Some(orders) = self.objects.get_mut(&id).and_then(|o| o.orders.as_mut()) {
            orders.current = None;
        }
        if !self.change_kind(id, into, None) {
            return;
        }
        let Some(o) = self.objects.get(&id) else {
            return;
        };
        let Some(orders) = &o.orders else {
            return;
        };
        let research = self.research();
        let owner = o.owner;
        let domain = |kind: OrderKind| -> Option<Domain> {
            let OrderKind::Attack(target) = kind else {
                return None;
            };
            self.known_domain(owner?, target).ok()
        };
        // Up to the next deploy it keeps: an order behind that one runs as the type it makes, as the gate judged it
        // (`vehicle_deploy::can_take_queued`), and is checked as that one completes.
        let mut dropped = Vec::new();
        for (i, order) in orders.queue.iter().enumerate() {
            if vehicle_deploy::can_take(o, order.kind, domain(order.kind), research).is_err() {
                dropped.push(i);
            } else if matches!(
                order.kind,
                OrderKind::VehicleDeploy { .. } | OrderKind::VehicleDeployAt { .. }
            ) {
                break;
            }
        }
        if dropped.is_empty() {
            return;
        }
        let Some(orders) = self.objects.get_mut(&id).and_then(|o| o.orders.as_mut()) else {
            return;
        };
        let mut index = 0;
        let mut gone = Vec::with_capacity(dropped.len());
        orders.queue.retain(|order| {
            let keep = !dropped.contains(&index);
            index += 1;
            if !keep {
                gone.push(order.kind);
            }
            keep
        });
        for order in gone {
            self.events.push(SimEvent::OrderDropped { unit: id, order });
        }
    }
}
