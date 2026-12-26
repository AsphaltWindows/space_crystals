//! The capabilities of an object: its optional parts (`Object`), each set from its kind's definition or by what
//! happens to it, beside the core every object has (its id, kind, owner, position, facing, HP, Shields, placement and
//! a map resource's state). [`CAPABILITIES`] lists them in the order the state hash writes them, and each one's
//! module implements its steps ([`Capability`]). A new object ([`fresh`]), a loaded state (`sim/load.rs`), a change
//! of kind (`Sim::change_kind`), the removal path (`sim/removal.rs`), the state hash (`crate::hash`) and the
//! invariants (`crate::testing::invariants`) go through the list: `docs/architecture/object-model-state.md > Adding a
//! capability`.

use std::collections::BTreeMap;

use glam::Vec2;

pub(crate) use super::Sim;
use crate::defs::ObjectKind;
pub(crate) use crate::hash::{StateHash, StateHasher};
use crate::ids::{ObjectId, PlayerId};
pub(crate) use crate::object::Object;
use crate::object::{Placement, ResourceState};
use crate::orders::{Behaviour, Order, Orders};
use crate::player::Player;
pub(crate) use crate::testing::invariants::{Checks, Violation};
use crate::units::Tick;

/// One capability's steps through an object's life. A step it doesn't take keeps the default: unset on a new
/// object, nothing to add on a load, kept as it is through a change of kind, no reference to forget, no invariant.
pub(crate) trait Capability: Sync {
    /// Its tags in the state hash, in the order [`Capability::hash`] writes them: unique across the list, and a new
    /// capability's the next free numbers, above the highest in use. Empty for the parts hashed untagged, the first
    /// ones.
    #[cfg_attr(not(test), expect(dead_code, reason = "the list's tests read it"))]
    fn tags(&self) -> &'static [u8];

    /// Writes its state to the hash, under its tags, and only while it is set, so that the states without it hash as
    /// they did before it existed.
    fn hash(&self, o: &Object, h: &mut StateHasher);

    /// Sets it on `o`, a new object of `o.kind` at `o.placement` with no capability set yet, as its kind starts it.
    fn fresh(&self, _o: &mut Object, _at: &Fresh) {}

    /// Completes `o`, loaded from a state that may have been saved before the capability existed.
    fn load(&self, _o: &mut Object) {}

    /// Rebuilds it on `o`, whose kind changes: `fresh` is a new object of the new kind, whose part it may take.
    fn on_change_kind(&self, _o: &mut Object, _fresh: &mut Object, _change: &KindChange) {}

    /// Drops its references to the objects that leave the game.
    fn forget(&self, _o: &mut Object, _gone: &Gone) {}

    /// Its invariant, checked over the whole game after a tick.
    fn invariant(&self, _sim: &Sim, _checks: &Checks) -> Result<(), Violation> {
        Ok(())
    }
}

/// What a new object's capabilities start from: the objects in the game, the tick its functions start in, and the
/// players, whose completed research a unit may take as it is made (`crate::thrust`).
pub(crate) struct Fresh<'a> {
    pub objects: &'a BTreeMap<ObjectId, Object>,
    pub tick: Tick,
    pub players: &'a [Player],
}

/// A change of kind (`Sim::change_kind`), in tick `tick`.
pub(crate) struct KindChange {
    pub from: ObjectKind,
    pub to: ObjectKind,
    pub tick: Tick,
}

/// The objects that leave the game, sorted by id, and whether an object's owner remembers one out of its sight.
pub(crate) struct Gone<'a> {
    pub ids: &'a [ObjectId],
    pub remembered: &'a dyn Fn(ObjectId) -> bool,
}

impl Gone<'_> {
    /// Whether `id` leaves the game.
    pub fn is(&self, id: ObjectId) -> bool {
        self.ids.binary_search(&id).is_ok()
    }
}

/// Every capability, in the order the state hash writes them.
pub(crate) static CAPABILITIES: &[&dyn Capability] = &[
    &OrdersCapability,
    &crate::mover::MoverCapability,
    &crate::combat::AttackCapability,
    &crate::toggle::ModeToggleCapability,
    &crate::economy::mining::ExtractorCapability,
    &crate::production::ProductionCapability,
    &crate::construction::ConstructorCapability,
    &crate::economy::gathering::WorkerCapability,
    &crate::transform::TransformCapability,
    &crate::toggle::ConversionHash,
    &crate::tunnel::TunnelCapability,
    &crate::construction::SiteCapability,
    &super::tunnels::DecayCapability,
    &crate::popup::PopUpCapability,
    &crate::recruitment::LineageCapability,
    &crate::augmentation::AugmentationCapability,
    &crate::energy::EnergyCapability,
    &crate::augmentation::KeptResearchCapability,
    &crate::buffs::BuffsCapability,
    &crate::cooldown::CooldownCapability,
    &crate::stock::StockCapability,
    &crate::tether::TetherCapability,
    &crate::tether::DroneCapability,
    &crate::aircraft::AircraftCapability,
    &crate::mirage::IllusionCapability,
    &crate::combat::AttackedByCapability,
    &crate::patches::TanksCapability,
    &crate::thrust::ThrustCapability,
    &crate::supply_run::SupplyRunCapability,
    &crate::landing::LandingCapability,
    &crate::surge::AmplifiedCapability,
    &crate::relay::RelayCapability,
    &crate::paradrop::FallCapability,
    &crate::combat::mines::FuseCapability,
    &crate::kept_reloads::KeptReloadsCapability,
    &crate::stage_upgrade::StageUpgradeCapability,
    &crate::transport::TransportCapability,
    &crate::stasis::StasisCapability,
    &crate::ability_cooldown::AbilityCooldownsCapability,
    &crate::disable::TetherCapability,
    &crate::anchor::AnchorCapability,
    &crate::grenades::GrenadeCapability,
    &crate::disabled::TimedDisabledCapability,
    &crate::refract::RefractCapability,
    &crate::blight::BlightCapability,
    &crate::cast_source::CastSourceCapability,
];

/// A new object `id` of `kind` with its core state and every capability its kind starts with.
pub(crate) fn fresh(
    id: ObjectId,
    kind: ObjectKind,
    owner: Option<PlayerId>,
    pos: Vec2,
    placement: Option<Placement>,
    resource: Option<ResourceState>,
    at: &Fresh,
) -> Object {
    let mut object = bare(id, kind, owner, pos, placement, resource);
    for capability in CAPABILITIES {
        capability.fresh(&mut object, at);
    }
    object
}

/// An object of `kind` placed at `placement`, with every capability its kind starts with among `objects`, its
/// functions starting in tick `tick`, and no id, owner or place of its own (id 0, at the origin): what a change of
/// kind (`Sim::change_kind`) and a completion (`Sim::start_functions`) take their capabilities from.
pub(crate) fn of_kind(
    objects: &BTreeMap<ObjectId, Object>,
    kind: ObjectKind,
    placement: Option<&Placement>,
    tick: Tick,
) -> Object {
    // No type of the design gains a part made from research by a change of kind.
    let at = Fresh {
        objects,
        tick,
        players: &[],
    };
    fresh(ObjectId(0), kind, None, Vec2::ZERO, placement.copied(), None, &at)
}

/// An object with its core state and no capability set. A new part of `Object` is named here, and listed in
/// [`CAPABILITIES`] unless every object has it.
fn bare(
    id: ObjectId,
    kind: ObjectKind,
    owner: Option<PlayerId>,
    pos: Vec2,
    placement: Option<Placement>,
    resource: Option<ResourceState>,
) -> Object {
    Object {
        placement,
        resource,
        ..Object::new(id, kind, owner, pos)
    }
}

/// The state of a capability after a change of kind: the old state if `keep` and both kinds have the capability,
/// else what the new kind starts with (`None` if it has none).
pub(crate) fn rebuilt<T>(old: Option<T>, fresh: Option<T>, keep: bool) -> Option<T> {
    match (old, fresh) {
        (Some(old), Some(_)) if keep => Some(old),
        (_, fresh) => fresh,
    }
}

/// Hashes `part` under `tag`, only while it is set.
pub(crate) fn tagged<T: StateHash>(h: &mut StateHasher, tag: u8, part: &Option<T>) {
    if let Some(part) = part {
        h.tag(tag);
        part.hash(h);
    }
}

/// [`Object::orders`]: the command queue and the current order of a unit (`systems/units.md > Unit`), which starts
/// idle.
struct OrdersCapability;

impl Capability for OrdersCapability {
    fn tags(&self) -> &'static [u8] {
        &[]
    }

    fn hash(&self, o: &Object, h: &mut StateHasher) {
        o.orders.hash(h);
    }

    fn fresh(&self, o: &mut Object, _at: &Fresh) {
        o.orders = o.def().unit.is_some().then(Orders::default);
    }

    /// A unit that stays a unit keeps its orders.
    fn on_change_kind(&self, o: &mut Object, fresh: &mut Object, _change: &KindChange) {
        o.orders = rebuilt(o.orders.take(), fresh.orders.take(), true);
    }

    /// An order naming an object that is gone completes if current and is dropped if queued, but for those that
    /// outlive their targets (`orders::Order::outlives_target`).
    fn forget(&self, o: &mut Object, gone: &Gone) {
        let ends = |order: &Order, state: Option<&Behaviour>| {
            (order.target()).is_some_and(|id| gone.is(id) && !order.outlives_target(state, (gone.remembered)(id)))
        };
        if let Some(orders) = &mut o.orders {
            if (orders.current.as_ref()).is_some_and(|active| ends(&active.order, Some(&active.state))) {
                orders.current = None;
            }
            orders.queue.retain(|order| !ends(order, None));
            // The enemies its behaviours engaged by themselves (`orders::state`).
            orders.forget(&|id| gone.is(id));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CAPABILITIES;

    /// The tags the state hash wrote, in its order, as the goldens hold them.
    const HASHED: [u8; 26] = [
        1, 2, 3, 4, 5, 6, 7, 51, 8, 9, 10, 11, 12, 13, 14, 15, 37, 24, 17, 50, 27, 28, 36, 23, 32, 35,
    ];

    /// The tags of hashed parts numbered after the unhashed ones: each took the next free number, and is hashed where
    /// its capability's order puts it (`Thrust.extra`'s 50, `Object::energy_raised`'s 51).
    const LATER_HASHED: [u8; 2] = [50, 51];

    #[test]
    fn tags_are_unique_and_in_hash_order() {
        let tags: Vec<u8> = CAPABILITIES.iter().flat_map(|c| c.tags().iter().copied()).collect();
        for (i, tag) in tags.iter().enumerate() {
            assert!(!tags[..i].contains(tag), "tag {tag} is used twice");
        }
        assert_eq!(tags[..HASHED.len()], HASHED, "the hashed capabilities keep their order");
        for (i, tag) in tags.iter().enumerate().skip(HASHED.len()) {
            assert!(
                tags[..i]
                    .iter()
                    .all(|before| LATER_HASHED.contains(before) || before < tag),
                "tag {tag} is not the next free number"
            );
        }
    }

    #[test]
    fn the_untagged_parts_come_first() {
        let untagged = CAPABILITIES.iter().take_while(|c| c.tags().is_empty()).count();
        assert_eq!(untagged, 10);
        assert!(CAPABILITIES[untagged..].iter().all(|c| !c.tags().is_empty()));
    }
}
