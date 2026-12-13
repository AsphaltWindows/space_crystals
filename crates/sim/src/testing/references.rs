//! What an object refers to, and the references the removal path must not leave behind (`Sim::remove_objects`).

use crate::combat::AttackPhase;
use crate::ids::ObjectId;
use crate::mover::MoveGoal;
use crate::object::Object;
use crate::production::Rally;
use crate::sim::Sim;

/// The objects `o` refers to, in no particular order: those its orders (current and queued) name, those its behaviours
/// engaged by themselves, its move's goal object, its attack's target, its turret's LockedTarget, its
/// Target Lock's and the target of its attack phase, the patch a plate mines, the object a producer's
/// rally point is on, the building whose exit doorway a unit is leaving, a worker's drop-off, a Tunnel's operation's
/// site and an expansion's building Tunnel, an operator's drone and a drone's operator.
pub fn referenced_ids(o: &Object) -> Vec<ObjectId> {
    let mut ids = Vec::new();
    if let Some(orders) = &o.orders {
        ids.extend(orders.current.as_ref().and_then(|active| active.order.target()));
        ids.extend(orders.queue.iter().filter_map(|order| order.target()));
        ids.extend(orders.behaviour_targets());
    }
    if let Some(MoveGoal::Object { id, .. }) = o.mover.as_ref().map(|m| m.goal) {
        ids.push(id);
    }
    if let Some(attack) = &o.attack {
        ids.extend(attack.target);
        ids.extend(attack.locked());
        ids.extend(attack.target_lock.map(|lock| lock.target));
        if let Some(
            AttackPhase::Aiming { target }
            | AttackPhase::Firing { target: Some(target) }
            | AttackPhase::FiringAt {
                target: Some(target), ..
            },
        ) = attack.phase
        {
            ids.push(target);
        }
    }
    ids.extend(o.extractor.map(|extractor| extractor.patch));
    if let Some(Rally::Object { id, .. }) = o.production.as_ref().and_then(|production| production.rally) {
        ids.push(id);
    }
    ids.extend(o.mover.as_ref().and_then(|mover| mover.exit));
    if let Some(worker) = &o.worker {
        ids.extend(worker.drop_off);
    }
    ids.extend((o.tunnel.as_ref()).and_then(|tunnel| tunnel.operation?.site()));
    ids.extend(o.construction.and_then(|site| site.builder.tunnel()));
    // An operator's drone, and a drone's operator (`crate::tether`).
    ids.extend(o.drone);
    ids.extend(o.tether.map(|tether| tether.operator));
    // An aircraft's Airfield (`crate::aircraft`), which the removal path unassigns as it goes, and
    // the one it is landed on (`crate::landing`), which takes it along as it goes.
    ids.extend(crate::aircraft::base_of(o));
    ids.extend(crate::landing::at(o));
    // A chopper's tower and a tower's station (`crate::supply_run`), which the removal path forgets.
    ids.extend(crate::supply_run::attached_to(o));
    ids.extend(o.schedule);
    // A relaying unit chain and an armed Prism units (`crate::relay`).
    ids.extend(crate::relay::references(o));
    // Not a unit's lineage (`Object::lineage`): its entries name the Halls that produced its Recruits, and they stay
    // when a Hall is gone, the unit's points then being orphaned. A lineage naming a Hall that is gone is the design's
    // own state, not a reference the removal path left behind.
    ids
}

/// Every reference to an object that no longer exists, as `(holder, missing)` pairs ([`binding_references`]). The
/// removal path (`Sim::remove_objects`) leaves none behind.
pub fn dangling_references(sim: &Sim) -> Vec<(ObjectId, ObjectId)> {
    sim.objects()
        .flat_map(|o| binding_references(sim, o).into_iter().map(move |id| (o.id, id)))
        .filter(|&(_, id)| sim.object(id).is_none())
        .collect()
}

/// The references of `o` ([`referenced_ids`]) that must end with the object they name once it leaves the map (removed,
/// or held off it: `Sim::take_off_map`): all but those of the orders that outlive their targets
/// (`orders::Order::outlives_target`) and of a rally point on an object the holder's owner still has a record of,
/// which go on until the owner sees its place.
pub fn binding_references(sim: &Sim, o: &Object) -> Vec<ObjectId> {
    let mut ids = referenced_ids(o);
    let remembered = |id| {
        o.owner
            .and_then(|p| sim.vision().player(p))
            .is_some_and(|v| v.record(id).is_some())
    };
    let mut outliving = Vec::new();
    if let Some(orders) = &o.orders {
        let current = (orders.current.iter()).map(|active| (&active.order, Some(&active.state)));
        let queued = orders.queue.iter().map(|order| (order, None));
        for (order, state) in current.chain(queued) {
            outliving.extend(
                order
                    .target()
                    .filter(|&id| order.outlives_target(state, remembered(id))),
            );
        }
    }
    if let Some(Rally::Object { id, .. }) = o.production.as_ref().and_then(|p| p.rally)
        && remembered(id)
    {
        outliving.push(id);
    }
    // One reference each, so that a move or an attack still naming the object is caught.
    for id in outliving {
        if let Some(i) = ids.iter().position(|&r| r == id) {
            ids.swap_remove(i);
        }
    }
    ids
}
