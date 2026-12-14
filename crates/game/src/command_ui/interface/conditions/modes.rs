//! The selected units' modes ([`Modes`]): which of them take no Attack, carry a load, aren't in operation yet, or
//! hold still for their drones, which are aircraft, with their bases, and which of those have no
//! ammo left, which deploy, into which type, and which can't move, which are illusions, and
//! which are Supply Choppers, with their loads and towers, and which Supply Towers have a chopper attached, and which
//! are in stasis.

use std::collections::{BTreeMap, BTreeSet};

use sc_sim::orders::resolution::Chopper;
use sc_sim::{
    ObjectId, ObjectKind, ShieldMode, Sim, aircraft, combat, mirage, relay, stasis, supply_run, tether, toggle,
    vehicle_deploy,
};

use crate::selection::Selection;

/// What the selected units' modes let them do now: which of them take no Attack (`factions/gdo/units/peacekeeper.md >
/// Riot Shield > During the toggle`: a Peacekeeper (Shielded), whose shield is up, on its way up or waiting for its
/// shot to go up, but not a Peacekeeper whose shield is on its way down, which takes an Attack and holds it until its
/// shield is down; and a unit without a weapon, a Disciple), by the type it groups as in the selection (the type from
/// the press, `crate::selection::ControlState::toggle`) and the sim's own query (`sc_sim::combat::takes_attack_orders`,
/// so that the panel and the right-click never judge a type otherwise than the gate), which of the workers carry a
/// load, which a right-click on a drop-off reads (`factions/colonists/units/drone.md > Right-Click Resolution`) and the
/// Agent's Drop Off, and which of the selected objects aren't in operation yet (`sc_sim::Object::is_operational`: one
/// that transforms, or a site under construction), and which of the units hold still for their drones
/// (`sc_sim::tether::holds`), and which are aircraft, with their bases (`sc_sim::aircraft`), and which of these have no
/// ammo left, taking no Attack then (`sc_sim::aircraft::armed`, the gate's `sc_sim::Reject::OutOfAmmo`). Which way a
/// shield goes is its unit's type, whose panel offers the command that turns it. Which of the units deploy, and into
/// which type (`sc_sim::vehicle_deploy::under_way`): one takes the orders the type it becomes will carry out
/// (`factions/gdo/units/artillery_rig.md > Modes`), the gate's rule (`sc_sim::vehicle_deploy`), so it is judged as that
/// type ([`Modes::becomes`]); and which of the others can't move (`sc_sim::vehicle_deploy::immobile`: a deployed Rig),
/// the gate refusing them every order that would move them (`sc_sim::Reject::CannotMove`). Which are Supply Choppers,
/// whether each carries Supplies and the Supply Tower it is attached to (`sc_sim::orders::resolution::Chopper`, which
/// their right-click reads, and their Drop Off Supplies: `factions/gdo/units/supply_chopper.md >
/// ObjectInterfaceState[SupplyChopper]`), and which of the selected Supply Towers have a chopper attached
/// (`sc_sim::supply_run::attached_chopper`: `factions/gdo/economy.md > SupplyTower >
/// ObjectInterfaceState[SupplyTower]`), the gate's own tests (`sc_sim::Reject::NothingToDeliver`,
/// `sc_sim::Reject::NoChopperAttached`). Which of the units are in stasis (`sc_sim::stasis::holds`), the gate refusing
/// them every order (`systems/mechanics/stasis.md > Rules`; `sc_sim::Reject::InStasis`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Modes {
    /// The units whose type takes no Attack: a Peacekeeper (Shielded), or a unit without a weapon; and the
    /// aircraft out of ammo ([`Modes::empty`]).
    held: BTreeSet<ObjectId>,
    /// Of them, those whose Riot Shield holds them back (`sc_sim::toggle::takes_attack_orders`): the
    /// Peacekeepers (Shielded), which would take an Attack with their shields lowered (`super::WhyUnavailable::ShieldsUp`).
    shielded: BTreeSet<ObjectId>,
    loaded: BTreeSet<ObjectId>,
    transforming: BTreeSet<ObjectId>,
    /// The Drone Operators whose drones are out.
    tethered: BTreeSet<ObjectId>,
    in_stasis: BTreeSet<ObjectId>,
    /// The aircraft, each with the Airfield it is assigned to, if any (`sc_sim::aircraft::base_of`).
    bases: BTreeMap<ObjectId, Option<ObjectId>>,
    /// Of them, those with no ammo left that the gate refuses an Attack for it (`Sim::takes_attack_for_ammo`): not
    /// one that rearms in its network.
    empty: BTreeSet<ObjectId>,
    /// The units that deploy, each with the type it becomes.
    deploying: BTreeMap<ObjectId, ObjectKind>,
    /// The units of a type that can't move, but those that deploy.
    immobile: BTreeSet<ObjectId>,
    /// The illusions (`sc_sim::mirage`), which a building that refuses illusions doesn't take in: the Altar. Read
    /// for a selection its player commands, whose own they are.
    illusions: BTreeSet<ObjectId>,
    /// The Supply Choppers, each with its load and its tower (`sc_sim::supply_run`).
    choppers: BTreeMap<ObjectId, Chopper>,
    /// The selected carriers with a unit aboard (`Sim::passengers`), which take no supply command
    /// (`sc_sim::Reject::CarriesUnits`).
    aboard: BTreeSet<ObjectId>,
    /// The Supply Towers in operation with a chopper attached, which take a Schedule Deliveries.
    attached: BTreeSet<ObjectId>,
    /// The armed Prisms (`sc_sim::relay::armed`), which take an Attack and attack.
    armed: BTreeSet<ObjectId>,
}

impl Modes {
    /// The modes of `selection`'s objects in `sim`.
    pub fn of(sim: &Sim, selection: &Selection) -> Self {
        let empty: BTreeSet<ObjectId> = (selection.ids())
            .filter(|&id| sim.object(id).is_some_and(|o| !sim.takes_attack_for_ammo(o)))
            .collect();
        let deploying: BTreeMap<ObjectId, ObjectKind> = (selection.ids())
            .filter_map(|id| Some((id, vehicle_deploy::under_way(sim.object(id)?)?.0)))
            .collect();
        let becomes = |id: ObjectId, kind: ObjectKind| deploying.get(&id).copied().unwrap_or(kind);
        let armed: BTreeSet<ObjectId> = (selection.ids())
            .filter(|&id| sim.object(id).is_some_and(relay::armed))
            .collect();
        Self {
            held: (selection.members())
                .map(|(id, kind)| (id, becomes(id, kind)))
                .filter(|&(id, kind)| {
                    kind.def().unit.is_some() && !combat::takes_attack_orders(kind) && !armed.contains(&id)
                })
                .map(|(id, _)| id)
                .chain(empty.iter().copied())
                .collect(),
            shielded: (selection.members())
                .filter(|&(_, kind)| !toggle::takes_attack_orders(kind))
                .map(|(id, _)| id)
                .collect(),
            loaded: (selection.ids())
                .filter(|&id| (sim.object(id)).is_some_and(|o| o.worker.is_some_and(|worker| worker.load > 0)))
                .collect(),
            transforming: selection
                .ids()
                .filter(|&id| sim.object(id).is_some_and(|o| !o.is_operational()))
                .collect(),
            illusions: (selection.ids())
                .filter(|&id| sim.object(id).is_some_and(mirage::is_illusion))
                .collect(),
            choppers: (selection.ids())
                .filter_map(|id| sim.object(id).filter(|o| o.chopper.is_some()))
                .map(|o| {
                    let carrying = supply_run::carried(o) > 0;
                    let attached = supply_run::attached_to(o);
                    (
                        o.id,
                        Chopper {
                            carrying,
                            attached,
                            room: sim.room(o.id),
                            extra: sim.extra_places(o),
                        },
                    )
                })
                .collect(),
            aboard: (selection.ids()).filter(|&id| !sim.passengers(id).is_empty()).collect(),
            attached: (selection.ids())
                .filter(|&id| sim.object(id).is_some_and(supply_run::is_tower))
                .filter(|&id| supply_run::attached_chopper(sim.objects(), id).is_some())
                .collect(),
            tethered: (selection.ids())
                .filter(|&id| sim.object(id).is_some_and(tether::holds))
                .collect(),
            in_stasis: (selection.ids())
                .filter(|&id| sim.object(id).is_some_and(stasis::holds))
                .collect(),
            bases: (selection.ids())
                .filter_map(|id| sim.object(id).filter(|o| o.aircraft.is_some()))
                .map(|o| (o.id, aircraft::base_of(o)))
                .collect(),
            empty,
            immobile: (selection.members())
                .filter(|&(id, kind)| !deploying.contains_key(&id) && vehicle_deploy::immobile(kind))
                .map(|(id, _)| id)
                .collect(),
            deploying,
            armed,
        }
    }

    /// Whether `id` is an armed Prism, which attacks with its relaying Batteries' surges.
    pub fn armed(&self, id: ObjectId) -> bool {
        self.armed.contains(&id)
    }

    /// The same, with `ids` armed Prisms, taking an Attack: for the unit tests.
    pub fn with_armed(mut self, ids: impl IntoIterator<Item = ObjectId>) -> Self {
        for id in ids {
            self.held.remove(&id);
            self.armed.insert(id);
        }
        self
    }

    /// The type `id`, of type `kind`, is judged as: the type it becomes while it deploys, `kind` otherwise.
    pub fn becomes(&self, id: ObjectId, kind: ObjectKind) -> ObjectKind {
        self.deploying.get(&id).copied().unwrap_or(kind)
    }

    /// Whether `id` deploys.
    pub fn deploying(&self, id: ObjectId) -> bool {
        self.deploying.contains_key(&id)
    }

    /// The same, with `ids` deploying into `into`, and taking an Attack as `into` does: for the unit tests.
    pub fn with_deploying(mut self, ids: impl IntoIterator<Item = ObjectId>, into: ObjectKind) -> Self {
        for id in ids {
            self.deploying.insert(id, into);
            self.immobile.remove(&id);
            match combat::takes_attack_orders(into) {
                true => self.held.remove(&id),
                false => self.held.insert(id),
            };
        }
        self
    }

    /// Whether `id` is of a type that can't move, and doesn't deploy: the gate refuses it every order that would
    /// move it (`sc_sim::Reject::CannotMove`).
    pub fn immobile(&self, id: ObjectId) -> bool {
        self.immobile.contains(&id)
    }

    /// The same, with `ids` of a type that can't move: for the unit tests.
    pub fn with_immobile(mut self, ids: impl IntoIterator<Item = ObjectId>) -> Self {
        self.immobile.extend(ids);
        self
    }

    /// Whether `id` is an aircraft, and if so the Airfield it is assigned to, if any
    /// (`sc_sim::orders::resolution::Abilities::aircraft`, which its right-click on an own Airfield reads).
    pub fn aircraft(&self, id: ObjectId) -> Option<Option<ObjectId>> {
        self.bases.get(&id).copied()
    }

    /// Whether `id` is an aircraft with no ammo left that doesn't rearm in its network: it takes no Attack nor Attack
    /// Ground (`Reject::OutOfAmmo`, `Sim::takes_attack_for_ammo`).
    pub fn empty(&self, id: ObjectId) -> bool {
        self.empty.contains(&id)
    }

    /// The same, with `ids` aircraft assigned to `base` with `ammo` left: for the unit tests.
    pub fn with_aircraft(mut self, ids: impl IntoIterator<Item = ObjectId>, base: Option<ObjectId>, ammo: u32) -> Self {
        for id in ids {
            self.bases.insert(id, base);
            if ammo == 0 {
                self.empty.insert(id);
                self.held.insert(id);
            }
        }
        self
    }

    /// Whether `id` holds still for its drone, out (`sc_sim::tether::holds`): the gate refuses it every order
    /// that would move it (`sc_sim::Reject::DroneOut`).
    pub fn tethered(&self, id: ObjectId) -> bool {
        self.tethered.contains(&id)
    }

    /// Whether `id` is in stasis (`sc_sim::stasis::holds`): the gate refuses it every order
    /// (`sc_sim::Reject::InStasis`).
    pub fn in_stasis(&self, id: ObjectId) -> bool {
        self.in_stasis.contains(&id)
    }

    /// The same, with `ids` holding still for their drones: for the unit tests.
    pub fn with_tethered(mut self, ids: impl IntoIterator<Item = ObjectId>) -> Self {
        self.tethered.extend(ids);
        self
    }

    /// Whether `id` is an illusion (`sc_sim::mirage`), which the Altar doesn't take in
    /// (`sc_sim::orders::resolution::Abilities::illusion`).
    pub fn illusion(&self, id: ObjectId) -> bool {
        self.illusions.contains(&id)
    }

    /// The same, with `ids` illusions: for the unit tests.
    pub fn with_illusions(mut self, ids: impl IntoIterator<Item = ObjectId>) -> Self {
        self.illusions.extend(ids);
        self
    }

    /// If `id` is a Supply Chopper, whether it carries Supplies and the tower it is attached to
    /// (`sc_sim::orders::resolution::Abilities::chopper`, which its right-click reads).
    pub fn chopper(&self, id: ObjectId) -> Option<Chopper> {
        self.choppers.get(&id).copied()
    }

    /// The same, with `ids` Supply Choppers, carrying Supplies or not, attached to `tower`: for the unit
    /// tests.
    pub fn with_choppers(
        mut self,
        ids: impl IntoIterator<Item = ObjectId>,
        carrying: bool,
        tower: Option<ObjectId>,
    ) -> Self {
        for id in ids {
            let attached = tower;
            self.choppers.insert(
                id,
                Chopper {
                    carrying,
                    attached,
                    room: 4,
                    extra: 0,
                },
            );
        }
        self
    }

    /// Whether `id` is a carrier with a unit aboard.
    pub fn aboard(&self, id: ObjectId) -> bool {
        self.aboard.contains(&id)
    }

    /// The same, with `ids` carriers with a unit aboard: for the unit tests.
    pub fn with_aboard(mut self, ids: impl IntoIterator<Item = ObjectId>) -> Self {
        self.aboard.extend(ids);
        self
    }

    /// Whether `id` is a Supply Tower in operation with a chopper attached, which takes a Schedule Deliveries.
    pub fn has_chopper(&self, id: ObjectId) -> bool {
        self.attached.contains(&id)
    }

    /// The same, with `ids` Supply Towers with a chopper attached: for the unit tests.
    pub fn with_attached(mut self, ids: impl IntoIterator<Item = ObjectId>) -> Self {
        self.attached.extend(ids);
        self
    }

    /// Whether `id` is a worker that carries a load.
    pub fn carries(&self, id: ObjectId) -> bool {
        self.loaded.contains(&id)
    }

    /// The same, with `ids` carrying a load: for the unit tests.
    pub fn with_loaded(mut self, ids: impl IntoIterator<Item = ObjectId>) -> Self {
        self.loaded.extend(ids);
        self
    }

    /// The same, with `ids` transforming: for the unit tests.
    pub fn with_transforming(mut self, ids: impl IntoIterator<Item = ObjectId>) -> Self {
        self.transforming.extend(ids);
        self
    }

    /// The same, with `ids` units without a weapon (a Disciple's): for the unit tests.
    pub fn with_unarmed(mut self, ids: impl IntoIterator<Item = ObjectId>) -> Self {
        self.held.extend(ids);
        self
    }

    /// Whether `id` isn't in operation yet: a Beacon under deployment, a building under Warp In
    /// (`factions/colonists/economy.md > Beacon Deployment > While transforming: only Cancel`), a site under
    /// construction (`factions/syndicate/units/agent.md > While the Tunnel is under construction`); none of its
    /// functions work yet.
    pub fn transforming(&self, id: ObjectId) -> bool {
        self.transforming.contains(&id)
    }

    /// Whether `id` takes an Attack: not a Peacekeeper (Shielded), nor a unit without a weapon
    /// (`sc_sim::combat::takes_attack_orders`). True for an object that isn't a unit, which an Attack never goes to.
    pub fn can_attack(&self, id: ObjectId) -> bool {
        !self.held.contains(&id)
    }

    /// Whether `id` takes no Attack for its Riot Shield, up: a Peacekeeper (Shielded).
    pub fn shielded(&self, id: ObjectId) -> bool {
        self.shielded.contains(&id)
    }
}

/// The modes of units whose Riot Shields do these, for the unit tests: a shield down or on its way down is a
/// Peacekeeper's, which takes an Attack; one up, on its way up or waiting for its shot to go up is a Peacekeeper
/// (Shielded)'s, which takes none.
impl FromIterator<(ObjectId, ShieldMode)> for Modes {
    fn from_iter<I: IntoIterator<Item = (ObjectId, ShieldMode)>>(shields: I) -> Self {
        let held: BTreeSet<ObjectId> = (shields.into_iter())
            .filter(|&(_, mode)| !matches!(mode, ShieldMode::Lowered | ShieldMode::Lowering { .. }))
            .map(|(id, _)| id)
            .collect();
        Self {
            shielded: held.clone(),
            held,
            loaded: BTreeSet::new(),
            transforming: BTreeSet::new(),
            tethered: BTreeSet::new(),
            in_stasis: BTreeSet::new(),
            bases: BTreeMap::new(),
            empty: BTreeSet::new(),
            deploying: BTreeMap::new(),
            immobile: BTreeSet::new(),
            illusions: BTreeSet::new(),
            choppers: BTreeMap::new(),
            aboard: BTreeSet::new(),
            attached: BTreeSet::new(),
            armed: BTreeSet::new(),
        }
    }
}
