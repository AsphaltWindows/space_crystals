//! The gate's checks of a player's orders and abilities (`Command::Order`, `Command::Ability`;
//! `docs/movement.md > 3`). What an order may target is what the player sees or remembers (`gate/targets.rs`).

use glam::Vec2;

use super::Checked;
use crate::command::Ability;
use crate::construction::site::assists;
use crate::defs::SpellDef;
use crate::defs::ToggleCommand;
use crate::ids::{ObjectId, PlayerId};
use crate::object::Object;
use crate::orders::{OrderGate, OrderKind};
use crate::sim::{Reject, Sim};
use crate::stock::{self, Unbuyable};
use crate::{aircraft, combat, mirage, patches, tether, thrust, toggle, vehicle_deploy};

impl Sim {
    /// `docs/movement.md > 3`, with the approved gate change: ids that no longer exist are dropped, and so are units in
    /// stasis, the order refused with [`Reject::InStasis`] if they are all it has (`crate::stasis`). A unit that deploys
    /// passes the capability filters (`crate::vehicle_deploy`: an order arriving during deploying is stored, not
    /// executed or rejected), its order's target checked as any; the last filter, the vehicle deploy model's, holds the
    /// order behind its deploy, and holds every other unit to what its type can carry out ([`Sim::takers`]).
    pub(super) fn check_order(
        &self,
        player: PlayerId,
        units: &[ObjectId],
        kind: OrderKind,
        queue: bool,
    ) -> Result<Checked, Reject> {
        // Only units take orders; the player's other objects ignore this one.
        let ordered = self.own_units(player, units, |o| o.orders.is_some())?;
        if ordered.is_empty() {
            return Err(Reject::NoUnits);
        }
        // A unit in stasis takes no order (`crate::stasis`): left out, the order refused if every unit is in stasis.
        let in_stasis = |id: &ObjectId| self.objects.get(id).is_some_and(crate::stasis::holds);
        if ordered.iter().all(in_stasis) {
            return Err(Reject::InStasis);
        }
        let ordered: Vec<ObjectId> = ordered.into_iter().filter(|id| !in_stasis(id)).collect();
        let kind = self.onto_map(kind)?;
        // The kind's own check, its module's (`orders::Steps::check`).
        let gate = OrderGate {
            sim: self,
            player,
            kind,
            queue,
        };
        let mut ordered = kind.check(&gate, ordered)?;
        // A Drone Operator can't move while it has a drone active (`crate::tether`): a unit that holds
        // still for its drone ignores an order that would move it; if every unit does, the order is refused, with
        // feedback.
        if !tether::allows(kind) {
            ordered.retain(|id| !self.objects.get(id).is_some_and(tether::holds));
            if ordered.is_empty() {
                return Err(Reject::DroneOut);
            }
        }
        // The vehicle deploy model's filter, last (`crate::vehicle_deploy`).
        let ordered = self.takers(player, ordered, kind, queue)?;
        Ok(Checked::Order {
            units: ordered,
            kind,
            queue,
        })
    }

    /// `kind` with its point, if it has one, on the map (`systems/units.md > Air Collision`: orders only target points
    /// inside the map, so the gate clamps them): a point past the map's edge moves to the nearest point of the nearest
    /// edge tile (`Map::clamp_point`), so that a click past the edge sends the units to the edge: no order goes beyond
    /// it. Units that can't stand at the very edge go as near as they get (`systems/controls/command_behaviors.md >
    /// MovingToLocation > Unreachable target location`). A point that isn't finite is [`Reject::OffMap`]: a replay
    /// can't hold it (`docs/architecture/commands-events-replays.md > Commands, events and replays`).
    fn onto_map(&self, kind: OrderKind) -> Result<OrderKind, Reject> {
        let onto = |p: Vec2| {
            if p.is_finite() {
                Ok(self.map.clamp_point(p))
            } else {
                Err(Reject::OffMap)
            }
        };
        let mut kind = kind;
        if let Some(p) = kind.point_mut() {
            *p = onto(*p)?;
        }
        Ok(kind)
    }

    /// `systems/controls/commands.md > Attack` on `id`: of `units`, those that take attack orders and whose weapon can
    /// hit it, with ammo left. A Shift-queued order (`queue`) to a unit whose type changes first passes ([`switching`]).
    pub(crate) fn check_attack(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        id: ObjectId,
        queue: bool,
    ) -> Result<Vec<ObjectId>, Reject> {
        let mut ordered = units;
        // A remembered object by its record (`Sim::known_kind`): whether it still stands, the gate doesn't
        // tell.
        if !self.known_kind(player, id)?.def().destructible {
            return Err(Reject::NotAttackable(id));
        }
        self.check_target_known(player, id)?;
        // `factions/gdo/units/peacekeeper.md > Riot Shield`: no attack orders while the shield is up (the
        // player must lower it before ordering an attack): those units ignore it. Which orders a unit takes
        // follows its type from the press: a Peacekeeper (Shielded), its shield up or on its way up, takes
        // none; a Peacekeeper whose shield is on its way down takes it, and attacks once its shield is down. A
        // unit without a weapon (the Disciple's "AttackAttributes - None") ignores it too, as Attack Ground
        // below (`combat::takes_attack_orders`).
        ordered.retain(|id| {
            (self.objects.get(id))
                .is_some_and(|o| switching(o, queue) || combat::takes_attack_orders(o.kind) || crate::relay::armed(o))
        });
        if ordered.is_empty() {
            return Err(Reject::CannotAttack);
        }
        // `systems/combat.md > ValidTarget` 3: the units whose weapon can hit the target's domain, as
        // the player knows the target (a structure stands on the ground), take it, the others ignore it, as a
        // unit whose attack can't target the ground ignores an Attack Ground: none of them, and the Attack is
        // refused (an Attack on a Peacekeeper is refused, with feedback, for the Twister's
        // anti-air machine gun; `Reject::CannotHit`). An aircraft down on an Airfield's slot is a
        // ground target (`Sim::known_domain`, `crate::landing`). By the client's own check
        // (`combat::can_hit`), which sends those units after the target instead.
        let domain = self.known_domain(player, id)?;
        let research = self.research();
        let hits = |o: &Object| {
            switching(o, queue) || combat::weapons(o, research, &mut combat::WeaponSlots::default()).can_hit(domain)
        };
        ordered.retain(|id| self.objects.get(id).is_some_and(hits));
        if ordered.is_empty() {
            return Err(Reject::CannotHit(id));
        }
        // Nor an aircraft out of ammo, but one that flies home to rearm first (`Sim::step_unarmed`).
        self.armed_among(ordered)
    }

    /// `systems/controls/commands.md > AttackGround`, only for units whose AttackType has CanTargetGround: those units
    /// take it, the others ignore it. The point is the one clicked, on the map; no one needs to see it.
    pub(crate) fn check_attack_ground(&self, units: Vec<ObjectId>, queue: bool) -> Result<Vec<ObjectId>, Reject> {
        let mut ordered = units;
        let research = self.research();
        let can = |o: &Object| {
            switching(o, queue) || combat::weapons(o, research, &mut combat::WeaponSlots::default()).targets_ground()
        };
        ordered.retain(|id| self.objects.get(id).is_some_and(can));
        if ordered.is_empty() {
            return Err(Reject::CannotTargetGround);
        }
        // Nor an aircraft out of ammo, as an Attack.
        self.armed_among(ordered)
    }

    /// `systems/controls/commands.md > Reverse`, only for bases with CanReverse = true: the units that can back up take
    /// it (`UnitDef::can_reverse`), the others ignore it. The point is on the map.
    pub(crate) fn check_reverse(&self, units: Vec<ObjectId>, queue: bool) -> Result<Vec<ObjectId>, Reject> {
        let mut ordered = units;
        let can = |o: &Object| switching(o, queue) || o.def().unit.as_ref().is_some_and(|unit| unit.can_reverse());
        ordered.retain(|id| self.objects.get(id).is_some_and(can));
        if ordered.is_empty() {
            return Err(Reject::CannotReverse);
        }
        Ok(ordered)
    }

    /// `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)` (`crate::relay::check`).
    pub(crate) fn check_relay(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        prism: ObjectId,
    ) -> Result<Vec<ObjectId>, Reject> {
        crate::relay::check(
            &self.objects,
            player,
            units,
            prism,
            crate::augmentation::Research::new(&self.players),
        )
    }

    /// The gate for an Assist of `site` (`factions/cults/economy.md > Assist Construction Command`: Recruits selected,
    /// a left click on a building in progress): the player knows of it (`Sim::check_target_known`; it always sees its
    /// own), and it is a site of the player's that its builders build from outside (`Object::is_built_from_outside`,
    /// `factions/cults/economy.md > Cults Building Mechanics > Group construction rules`: an Assist never targets a
    /// ghost), else [`Reject::NotASite`]. The units of `units` that assist a site of its kind take it
    /// (`construction::site::assists`), else [`Reject::NoWorkers`].
    pub(crate) fn check_assist(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        site: ObjectId,
    ) -> Result<Vec<ObjectId>, Reject> {
        self.check_target_known(player, site)?;
        let target = (self.objects.get(&site))
            .filter(|o| o.owner == Some(player) && o.is_built_from_outside())
            .ok_or(Reject::NotASite(site))?;
        let assisting: Vec<ObjectId> = (units.into_iter())
            .filter(|id| (self.objects.get(id)).is_some_and(|o| assists(o.kind, target.kind)))
            .collect();
        if assisting.is_empty() {
            return Err(Reject::NoWorkers);
        }
        Ok(assisting)
    }

    /// The gate for a Repair of `target` (`factions/cults/units/recruit.md > Recruit ObjectInterfaceState`: D, a
    /// targeted command; `factions/syndicate/units/agent.md > Agent ObjectInterfaceState`): the player knows of it (`Sim::check_target_known`; it always sees its own), and the units of
    /// `units` that can repair it now take it (`Sim::can_repair`: an object of the player's, complete and below its
    /// MaxHP, of a kind their type repairs), else [`Reject::CantRepair`]: a site, an object at full HP, another
    /// player's or nobody's (a Laser Turret whose Tunnel is lost), a glider, a Tunnel's expansion.
    pub(crate) fn check_repair(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        target: ObjectId,
    ) -> Result<Vec<ObjectId>, Reject> {
        self.check_target_known(player, target)?;
        let repairing: Vec<ObjectId> = (units.into_iter()).filter(|&id| self.can_repair(id, target)).collect();
        if repairing.is_empty() {
            return Err(Reject::CantRepair(target));
        }
        Ok(repairing)
    }

    /// The gate for a Target Lock on `target` (`factions/gdo/units/rocketman.md > Target Lock`: units and structures):
    /// the player knows of it (`Sim::check_target_known`, as an Attack's target), and it is destructible
    /// ([`Reject::NotAttackable`]) and another player's ([`Reject::NotAnEnemy`]), as the player knows it (a remembered
    /// one by its record, `Sim::aimed`). The units of `units` whose type has a Target Lock (`UnitDef::target_lock`)
    /// take it, else [`Reject::LacksAbility`]. Nothing asks whether the target is within LockRange: a lock on one
    /// beyond it breaks at once (`crate::combat::target_lock`).
    pub(crate) fn check_target_lock(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        target: ObjectId,
    ) -> Result<Vec<ObjectId>, Reject> {
        self.check_target_known(player, target)?;
        let aimed = self.aimed(player, target).ok_or(Reject::NotVisible(target))?;
        if !aimed.destructible {
            return Err(Reject::NotAttackable(target));
        }
        if !aimed.enemy {
            return Err(Reject::NotAnEnemy(target));
        }
        let locks = |o: &Object| (o.def().unit.as_ref()).is_some_and(|unit| unit.target_lock.is_some());
        let locking: Vec<ObjectId> = (units.into_iter())
            .filter(|id| self.objects.get(id).is_some_and(locks))
            .collect();
        if locking.is_empty() {
            return Err(Reject::LacksAbility);
        }
        Ok(locking)
    }

    /// The gate for a spell's order: the units of `units` whose type casts the spell (the one of their type's
    /// `UnitDef::spells` that `is_spell` picks) take it, else [`Reject::LacksAbility`]; and of them only those with the
    /// energy it needs to start (`defs::SpellDef::affordable`), else [`Reject::NotEnoughEnergy`]: Shroud's
    /// needs at least **10 energy** to start (`factions/cults/units/disciple.md > Placeholder stats > Shroud
    /// numbers`). The check of every spell, the Prayer-mobile's to come too (`factions/cults/units/prayer_mobile.md`).
    /// Of the units whose type casts it, the illusions don't ([`Reject::IllusionsCantCast`],
    /// `factions/cults/units/disciple.md > Spells > Mirage`: illusions can't cast): Shroud and Mirage
    /// alike. Nor the suppressed ones, judged before the energy (`crate::suppress`): [`Reject::Suppressed`] if
    /// every one is.
    pub(crate) fn check_spell(
        &self,
        units: Vec<ObjectId>,
        is_spell: impl Fn(&SpellDef) -> bool,
    ) -> Result<Vec<ObjectId>, Reject> {
        let casters: Vec<(&Object, &'static SpellDef)> = (self.casters(units, is_spell)?.into_iter())
            .filter(|(o, _)| crate::suppress::may_cast(o).is_ok())
            .collect();
        if casters.is_empty() {
            return Err(Reject::Suppressed);
        }
        let ready: Vec<ObjectId> = (casters.into_iter())
            .filter(|(o, spell)| spell.affordable(o))
            .map(|(o, _)| o.id)
            .collect();
        if ready.is_empty() {
            return Err(Reject::NotEnoughEnergy);
        }
        Ok(ready)
    }

    /// [`Sim::check_spell`] without its energy and its Suppress: for a queued Mirage, whose energy is checked when its
    /// turn comes (`orders::mirage`).
    pub(crate) fn check_caster(
        &self,
        units: Vec<ObjectId>,
        is_spell: impl Fn(&SpellDef) -> bool,
    ) -> Result<Vec<ObjectId>, Reject> {
        Ok((self.casters(units, is_spell)?.into_iter())
            .map(|(o, _)| o.id)
            .collect())
    }

    /// The units of `units` whose type casts the spell `is_spell` picks, but illusions ([`Sim::check_spell`]).
    fn casters(
        &self,
        units: Vec<ObjectId>,
        is_spell: impl Fn(&SpellDef) -> bool,
    ) -> Result<Vec<(&Object, &'static SpellDef)>, Reject> {
        let spell_of = |o: &Object| (o.def().unit.as_ref()).and_then(|unit| unit.spells.iter().find(|s| is_spell(s)));
        let casters: Vec<(&Object, &'static SpellDef)> = (units.iter())
            .filter_map(|id| self.objects.get(id))
            .filter_map(|o| Some((o, spell_of(o)?)))
            .collect();
        if casters.is_empty() {
            return Err(Reject::LacksAbility);
        }
        let casters: Vec<(&Object, &'static SpellDef)> =
            (casters.into_iter()).filter(|(o, _)| !mirage::is_illusion(o)).collect();
        if casters.is_empty() {
            return Err(Reject::IllusionsCantCast);
        }
        Ok(casters)
    }

    /// The gate for a Launch (`crate::tether`): the units of `units` whose stock holds drones take it (their
    /// stock's kind is tethered, `UnitDef::tether`), else [`Reject::LacksAbility`]; of them those without a drone out
    /// (one drone at a time per operator), else [`Reject::DroneOut`]; and of them those with a
    /// drone in stock, else [`Reject::StockEmpty`]. A queued Launch is judged as it is given, as a channel's energy
    /// is: one that starts without a drone to launch ends at once (`orders::launch`).
    pub(crate) fn check_launch(&self, units: Vec<ObjectId>) -> Result<Vec<ObjectId>, Reject> {
        let launchers: Vec<&Object> = (units.iter())
            .filter_map(|id| self.objects.get(id))
            .filter(|o| stock::def_of(o.kind).is_some_and(|def| tether::def_of(def.item).is_some()))
            .collect();
        if launchers.is_empty() {
            return Err(Reject::LacksAbility);
        }
        let free: Vec<&Object> = launchers.into_iter().filter(|o| !tether::holds(o)).collect();
        if free.is_empty() {
            return Err(Reject::DroneOut);
        }
        let stocked: Vec<ObjectId> = (free.into_iter())
            .filter(|o| o.stock.is_some_and(|stock| stock.count >= 1))
            .map(|o| o.id)
            .collect();
        if stocked.is_empty() {
            return Err(Reject::StockEmpty);
        }
        Ok(stocked)
    }

    /// The gate for a Lay Mine (`crate::orders::lay_mine`): the units of `units` whose stock holds mines take it
    /// (`combat::mines::carried`), else [`Reject::LacksAbility`]; of them those with a mine in stock, else
    /// [`Reject::StockEmpty`]. A queued Lay Mine is judged as it is given, as a Launch is.
    pub(crate) fn check_lay_mine(&self, units: Vec<ObjectId>) -> Result<Vec<ObjectId>, Reject> {
        let layers: Vec<&Object> = (units.iter())
            .filter_map(|id| self.objects.get(id))
            .filter(|o| crate::combat::mines::carried(o.kind).is_some())
            .collect();
        if layers.is_empty() {
            return Err(Reject::LacksAbility);
        }
        let stocked: Vec<ObjectId> = (layers.into_iter())
            .filter(|o| o.stock.is_some_and(|stock| stock.count >= 1))
            .map(|o| o.id)
            .collect();
        if stocked.is_empty() {
            return Err(Reject::StockEmpty);
        }
        Ok(stocked)
    }

    /// The gate for a Thrust at `at` (`crate::thrust`), queued or not: the units of `units` whose type has thrusts take
    /// it (`thrust::thrusts`), else [`Reject::LacksAbility`]; of them those with a charge left
    /// (`thrust::charges_left`),
    /// else [`Reject::NoCharges`]; of them those with one that no Thrust of their orders claims (`thrust::unclaimed`;
    /// `factions/syndicate/units/prism.md > Placeholder stats`), else [`Reject::ChargesClaimed`]; and of them those
    /// that
    /// don't stand on `at` (`thrust::stands_on`), else [`Reject::ThrustAtSelf`], the last check.
    pub(crate) fn check_thrust(&self, units: Vec<ObjectId>, at: Vec2) -> Result<Vec<ObjectId>, Reject> {
        let thrusting: Vec<&Object> = (units.iter())
            .filter_map(|id| self.objects.get(id))
            .filter(|o| thrust::thrusts(o))
            .collect();
        if thrusting.is_empty() {
            return Err(Reject::LacksAbility);
        }
        let charged: Vec<&Object> = (thrusting.into_iter())
            .filter(|o| thrust::charges_left(o) > 0)
            .collect();
        if charged.is_empty() {
            return Err(Reject::NoCharges);
        }
        let free: Vec<&Object> = (charged.into_iter()).filter(|o| thrust::unclaimed(o) > 0).collect();
        if free.is_empty() {
            return Err(Reject::ChargesClaimed);
        }
        let aimed: Vec<ObjectId> = (free.into_iter())
            .filter(|o| !thrust::stands_on(o, at))
            .map(|o| o.id)
            .collect();
        if aimed.is_empty() {
            return Err(Reject::ThrustAtSelf);
        }
        Ok(aimed)
    }

    /// Of `units`, which the gate's other checks of an order of `kind` took, those that take it by the vehicle
    /// deploy model (`crate::vehicle_deploy`): a unit that deploys takes any order but a vehicle
    /// deploy ([`Reject::Deploying`]), held behind its deploy and checked against its new type as it completes
    /// (`Sim::step_vehicle_deploys`); every other unit an order its type can carry out by the rule that check goes by,
    /// the one `can_take` (`vehicle_deploy::can_take`, an Attack's target as `player` knows it), which adds to the
    /// checks before it that a unit whose type can't move ignores an order that would take it somewhere
    /// ([`Reject::CannotMove`]), and that a vehicle deploy goes to the units whose type deploys into the type it names
    /// ([`Reject::LacksAbility`]). With none of them left, the reason of the first, in id order. An order given with
    /// Shift (`queue`) to a unit that doesn't deploy now is judged by the type the unit will be when it runs, after the
    /// deploys queued before it (`vehicle_deploy::can_take_queued`).
    fn takers(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        kind: OrderKind,
        queue: bool,
    ) -> Result<Vec<ObjectId>, Reject> {
        let research = self.research();
        let domain = match kind {
            OrderKind::Attack(id) => Some(self.known_domain(player, id)?),
            _ => None,
        };
        let mut first = None;
        let taking: Vec<ObjectId> = (units.into_iter())
            .filter(|id| {
                let Some(o) = self.objects.get(id) else {
                    return false;
                };
                let why = if vehicle_deploy::is_deploying(o) {
                    matches!(
                        kind,
                        OrderKind::VehicleDeploy { .. } | OrderKind::VehicleDeployAt { .. }
                    )
                    .then_some(Reject::Deploying)
                } else if queue {
                    vehicle_deploy::can_take_queued(o, kind, domain, research).err()
                } else {
                    vehicle_deploy::can_take(o, kind, domain, research).err()
                };
                if let Some(why) = why {
                    first.get_or_insert(why);
                }
                why.is_none()
            })
            .collect();
        match first {
            Some(why) if taking.is_empty() => Err(why),
            _ => Ok(taking),
        }
    }

    /// The units of `units` whose ammo lets them take an Attack or an Attack Ground (`Sim::takes_attack_for_ammo`:
    /// ammo left, a weapon that never runs out, or rearming in its network), else [`Reject::OutOfAmmo`]: the others,
    /// aircraft out of ammo, ignore it.
    fn armed_among(&self, units: Vec<ObjectId>) -> Result<Vec<ObjectId>, Reject> {
        let armed: Vec<ObjectId> = (units.into_iter())
            .filter(|id| self.objects.get(id).is_some_and(|o| self.takes_attack_for_ammo(o)))
            .collect();
        if armed.is_empty() {
            return Err(Reject::OutOfAmmo);
        }
        Ok(armed)
    }

    /// The gate for a Rebase to `airfield` (`systems/mechanics/aircraft_landing.md > Assigned base`:
    /// a reassignment moves an aircraft to another Airfield that has room: its assignments plus the aircraft in its
    /// production queue must be fewer than 4): it is
    /// an Airfield of the player's in operation (`aircraft::is_airfield`), else [`Reject::NotAnAirfield`]; the aircraft
    /// of `units` take it (`Object::aircraft`), else [`Reject::LacksAbility`]: those assigned to it already, which need
    /// no room, and of the others, in the command's order, as many as it has room for (`aircraft::room`); the others
    /// ignore it. With no room for any of them and none assigned to it: [`Reject::AirfieldFull`]. `Sim::give_order`
    /// assigns them as it gives the order.
    pub(crate) fn check_rebase(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        airfield: ObjectId,
    ) -> Result<Vec<ObjectId>, Reject> {
        let target = self.referenced(airfield, None)?;
        if target.owner != Some(player) || !aircraft::is_airfield(target) {
            return Err(Reject::NotAnAirfield(airfield));
        }
        let aircraft: Vec<&Object> = (units.iter())
            .filter_map(|id| self.objects.get(id))
            .filter(|o| o.aircraft.is_some())
            .collect();
        if aircraft.is_empty() {
            return Err(Reject::LacksAbility);
        }
        let mut room = aircraft::room(&self.objects, airfield);
        let mut taking = Vec::new();
        for o in aircraft {
            if aircraft::base_of(o) == Some(airfield) {
                taking.push(o.id);
            } else if room > 0 {
                room -= 1;
                taking.push(o.id);
            }
        }
        if taking.is_empty() {
            return Err(Reject::AirfieldFull);
        }
        Ok(taking)
    }

    /// The gate for a Return to Base (`systems/mechanics/aircraft_landing.md > Assigned base`,
    /// `systems/mechanics/aircraft_landing.md > Network base`): the aircraft of `units` take it, else
    /// [`Reject::LacksAbility`], and of them those it sends somewhere (`Sim::return_order`): one that rearms in its
    /// network with a Tunnel to land in, another with a base. With none, [`Reject::NoNetworkBase`] if all of them rearm
    /// in their network, else [`Reject::NoBase`].
    pub(crate) fn check_return(&self, units: Vec<ObjectId>) -> Result<Vec<ObjectId>, Reject> {
        let aircraft: Vec<&Object> = (units.iter())
            .filter_map(|id| self.objects.get(id))
            .filter(|o| o.aircraft.is_some())
            .collect();
        if aircraft.is_empty() {
            return Err(Reject::LacksAbility);
        }
        let sent: Vec<ObjectId> = (aircraft.iter())
            .filter(|o| self.return_order(o).is_some())
            .map(|o| o.id)
            .collect();
        if sent.is_empty() {
            let networked = aircraft.iter().all(|o| aircraft::rearms_in_network(o.kind));
            return Err(if networked {
                Reject::NoNetworkBase
            } else {
                Reject::NoBase
            });
        }
        Ok(sent)
    }

    /// The gate for a Buy (`crate::stock`), of `units`, the player's own units with a stock:
    /// those that may start a purchase now (`stock::refusal`), else the reason of the first in id order
    /// ([`Reject::DroneOut`], [`Reject::PurchaseUnderWay`], [`Reject::StockFull`]); and the bank pays for the first
    /// of them, else [`Reject::InsufficientCrystals`] (T7's checked spend). The others are paid at the press in id
    /// order, until the bank can't pay for one (`Sim::use_ability`).
    fn check_buy(&self, player: PlayerId, units: Vec<ObjectId>) -> Result<Vec<ObjectId>, Reject> {
        let mut first = None;
        let mut buying = Vec::new();
        for o in units.iter().filter_map(|id| self.objects.get(id)) {
            let (Some(stock), Some(def)) = (&o.stock, stock::def_of(o.kind)) else {
                continue;
            };
            match stock::refusal(o, stock) {
                Some(reason) => {
                    first.get_or_insert((reason, def.item));
                }
                None => buying.push(o.id),
            }
        }
        let Some(&id) = buying.first() else {
            return Err(match first {
                Some((Unbuyable::DroneOut, _)) => Reject::DroneOut,
                Some((Unbuyable::Buying, _)) => Reject::PurchaseUnderWay,
                Some((Unbuyable::Full, item)) => Reject::StockFull(item),
                None => Reject::LacksAbility,
            });
        };
        let price = (self.objects.get(&id))
            .and_then(|o| stock::def_of(o.kind))
            .map_or(0, |def| def.price);
        if self.player(player).is_none_or(|p| p.purse().crystals < price) {
            return Err(Reject::InsufficientCrystals);
        }
        Ok(buying)
    }

    /// The gate for a Cancel Purchase (`crate::stock`), of `units`, the player's own units with a stock: those buying
    /// one, waiting or under way, else [`Reject::NothingQueued`].
    fn check_cancel_purchase(&self, units: Vec<ObjectId>) -> Result<Vec<ObjectId>, Reject> {
        let buying: Vec<ObjectId> = (units.into_iter())
            .filter(|id| (self.objects.get(id)).is_some_and(|o| o.stock.is_some_and(|s| s.buying.is_some())))
            .collect();
        if buying.is_empty() {
            return Err(Reject::NothingQueued);
        }
        Ok(buying)
    }

    /// [`Command::Ability`](crate::Command::Ability): the player's own units that have the ability. Ids that no
    /// longer exist and the player's objects without the ability are dropped: [`Reject::NoUnits`] if nothing of the
    /// player's remains at all, [`Reject::LacksAbility`] if none of it has the ability. A toggle is never refused for
    /// what the unit is doing (a press flips the unit's target, `sim/modes.rs`): a Convert goes
    /// to every unit with another form (`toggle::converts_to`), a conversion waiting or under way included, and
    /// a Riot Shield's to every unit that carries one, but each to those whose owner has the technology its toggle's
    /// Tech gate asks for the press (`toggle::gate`): [`Reject::RequiresTech`] if none has. A tank's toggle goes to every unit with the tank
    /// (`crate::patches`), but that one switched on goes to those not suppressed (`crate::suppress`: a drain toggle
    /// is a cast), [`Reject::Suppressed`] if none is, whose tank has any charge left: [`Reject::TankEmpty`] if none
    /// has (a toggle switches on with any charge left in its tank).
    ///
    /// TODO(Bunker): units inside a Bunker can't use their abilities (`factions/gdo/structures/bunker.md >
    /// Garrison`: a Peacekeeper cannot raise its Riot Shield); drop them here once units can enter one.
    pub(super) fn check_ability(
        &self,
        player: PlayerId,
        units: &[ObjectId],
        ability: Ability,
    ) -> Result<Checked, Reject> {
        let has = |o: &Object| match ability {
            Ability::RiotShield { .. } => toggle::def_of(o).is_some_and(|def| def.command == ToggleCommand::PerForm),
            Ability::SetDropOff(_) => Sim::sets_drop_off(o),
            Ability::Convert => toggle::converts_to(o.kind).is_some(),
            // A unit with a stock (`crate::stock`).
            Ability::Buy => o.stock.is_some(),
            // A unit with a stock (`crate::stock`); `check_cancel_purchase` keeps those buying one.
            Ability::CancelPurchase => o.stock.is_some(),
            // A unit whose type casts Mirage (`crate::mirage`).
            Ability::Mirage => mirage::def_of(o.kind).is_some(),
            // A unit with the toggle (`crate::patches`): the Shadebringer's Sludge, and its Cover.
            Ability::Sludge { .. } | Ability::Cover { .. } => (ability.toggle())
                .is_some_and(|(kind, _)| o.tanks.is_some() && patches::toggle_def(o.kind, kind).is_some()),
            // A unit whose attack has surges (`crate::surge`), in either of the Laser Battery's modes.
            Ability::Amplify => crate::surge::has(o),
            // A unit whose missile has two payloads (`crate::blight`): the Hand of Heaven.
            Ability::Payload { .. } => crate::blight::payloads_of(o.kind).is_some(),
            // A unit whose type has the targeted unit cast (`sim/cast_on.rs`).
            Ability::CastOn { spell, .. } => crate::sim::cast_on::def_of(o.kind, spell).is_some(),
            // A unit whose type has the cast on itself (`sim/cast_self.rs`).
            Ability::CastSelf { spell } => crate::sim::cast_self::def_of(o.kind, spell).is_some(),
            // A unit whose type launches an anchor (`sim/anchor.rs`).
            Ability::PhaseAnchor { .. } | Ability::PhaseShift => crate::sim::anchor::def_of(o.kind).is_some(),
        };
        let own = self.own_units(player, units, |_| true)?;
        if own.is_empty() {
            return Err(Reject::NoUnits);
        }
        if let Ability::SetDropOff(node) = ability {
            self.check_drop_off(player, node)?;
        }
        // A unit that can't act has no ability until it can (`crate::acts::can_act`): a falling one until it lands
        // (`crate::paradrop`), one in a Transport's delay until it arrives (`crate::transport`), one in stasis or
        // disabled until that ends (`crate::stasis`, `crate::disable`), which name the refusal of a press only units in
        // stasis, or disabled, would take.
        let able = |id: &ObjectId| (self.objects.get(id)).is_some_and(|o| has(o) && crate::acts::can_act(o));
        if !own.iter().any(able) {
            let any = |state: fn(&crate::object::Object) -> bool| {
                own.iter()
                    .any(|id| (self.objects.get(id)).is_some_and(|o| has(o) && state(o)))
            };
            return Err(if any(crate::stasis::holds) {
                Reject::InStasis
            } else if any(crate::disabled::holds) {
                Reject::Disabled
            } else {
                Reject::LacksAbility
            });
        }
        let units: Vec<ObjectId> = own.into_iter().filter(able).collect();
        let units = match ability {
            // One caster, which casts at once or closes in first (`sim/cast_on.rs`).
            Ability::CastOn { spell, target } => return self.check_ability_cast_on(&units, spell, target),
            Ability::Buy => self.check_buy(player, units)?,
            Ability::CancelPurchase => self.check_cancel_purchase(units)?,
            // No illusion, with the energy it costs: "**50 energy**" (`factions/cults/units/disciple.md >
            // Placeholder stats > Mirage numbers`), as a spell's order is checked.
            Ability::Mirage => self.check_spell(units, |spell| matches!(spell, SpellDef::Mirage(_)))?,
            // On, only with a charge left; off, every unit with the tank.
            Ability::Sludge { on: true } | Ability::Cover { on: true } => self.check_charged(units, ability)?,
            // Each that is ready, with the energy it costs (`sim/cast_self.rs`).
            Ability::CastSelf { spell } => self.check_cast_self(units, spell)?,
            // Each that is ready, its anchor not in flight, with the energy it costs (`sim/anchor.rs`), toward the
            // point clamped onto the map as an order's.
            Ability::PhaseAnchor { at } => {
                if !at.is_finite() {
                    return Err(Reject::OffMap);
                }
                let at = self.map.clamp_point(at);
                let units = self.check_anchor(units)?;
                return Ok(Checked::Ability {
                    units,
                    ability: Ability::PhaseAnchor { at },
                });
            }
            // Each whose anchor is in flight (`sim/anchor.rs`).
            Ability::PhaseShift => self.check_shift(units)?,
            // A relaying unit only while the Prism it relays to has an active target (`crate::relay`).
            Ability::Amplify => crate::relay::check_amplify(&self.objects, units)?,
            // Each whose owner has the technology its press needs, if it needs one (`toggle::gate`).
            Ability::RiotShield { .. } | Ability::Convert | Ability::Payload { blight: true } => {
                self.check_tech_gate(player, units, ability)?
            }
            Ability::SetDropOff(_)
            | Ability::Payload { blight: false }
            | Ability::Sludge { on: false }
            | Ability::Cover { on: false } => units,
        };
        Ok(Checked::Ability { units, ability })
    }

    /// Of `units`, which have the mode toggle `ability` presses, those whose press needs no technology `player` lacks
    /// (`core/tech_and_research.md > Tech Gates`; `toggle::gate`): [`Reject::RequiresTech`] if none is left. Read
    /// at each press, so a technology completed later lets the next one through.
    fn check_tech_gate(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        ability: Ability,
    ) -> Result<Vec<ObjectId>, Reject> {
        let has = |tech| self.player(player).is_some_and(|p| p.has(tech));
        let mut lacked = None;
        let units: Vec<ObjectId> = (units.into_iter())
            .filter(|id| {
                let gate = (self.objects.get(id))
                    .and_then(|o| toggle::gate(o.kind, ability).or_else(|| crate::blight::gate(o.kind, ability)));
                match gate {
                    Some(tech) if !has(tech) => {
                        lacked.get_or_insert(tech);
                        false
                    }
                    _ => true,
                }
            })
            .collect();
        match lacked.filter(|_| units.is_empty()) {
            Some(tech) => Err(Reject::RequiresTech(tech)),
            None => Ok(units),
        }
    }

    /// Of `units`, which have the tank `ability` toggles, those not suppressed (`crate::suppress`), else
    /// [`Reject::Suppressed`], whose tank has any charge left, so that a press switches it on (`crate::patches`):
    /// [`Reject::TankEmpty`] if none has.
    fn check_charged(&self, units: Vec<ObjectId>, ability: Ability) -> Result<Vec<ObjectId>, Reject> {
        let Some((kind, _)) = ability.toggle() else {
            return Ok(units);
        };
        let charged = |o: &Object| {
            let (Some(tank), Some(def)) = (o.tanks.as_ref(), patches::tank_def(o.kind)) else {
                return false;
            };
            patches::toggle_def(o.kind, kind).is_some() && tank.switches_on(def)
        };
        let units: Vec<ObjectId> = (units.into_iter())
            .filter(|id| (self.objects.get(id)).is_some_and(|o| crate::suppress::may_cast(o).is_ok()))
            .collect();
        if units.is_empty() {
            return Err(Reject::Suppressed);
        }
        let units: Vec<ObjectId> = (units.into_iter())
            .filter(|id| self.objects.get(id).is_some_and(charged))
            .collect();
        match units.is_empty() {
            true => Err(Reject::TankEmpty),
            false => Ok(units),
        }
    }
}

impl Sim {
    /// `OrderKind::Land` (`factions/cults/units/pilgrim.md > On the runway`): `runway`
    /// must be a runway of the player's that aircraft land on (`landing::runway`), else [`Reject::NotAccepted`]; the
    /// units whose type lands on runways (`landing::lands_on_runways`) take it, the others ignore it
    /// ([`Reject::LacksAbility`] if none does).
    pub(crate) fn check_land(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        runway: ObjectId,
    ) -> Result<Vec<ObjectId>, Reject> {
        let target = self.referenced(runway, None)?;
        if target.owner != Some(player) || crate::landing::runway(target).is_none() {
            return Err(Reject::NotAccepted(runway));
        }
        let lands = |id: &ObjectId| (self.objects.get(id)).is_some_and(|o| crate::landing::lands_on_runways(o.kind));
        let taking: Vec<ObjectId> = units.into_iter().filter(lands).collect();
        if taking.is_empty() {
            return Err(Reject::LacksAbility);
        }
        Ok(taking)
    }
}

/// What a unit that deploys can carry out is checked as its deploy completes, against its new type
/// (`crate::vehicle_deploy`): the filters of what a type can do pass it. So does a Shift-queued order (`queue`) to a
/// unit whose type a deploy before it changes (`vehicle_deploy::kind_then`): [`Sim::takers`] judges it by that type.
fn switching(o: &Object, queue: bool) -> bool {
    vehicle_deploy::is_deploying(o) || (queue && vehicle_deploy::kind_then(o) != o.kind)
}
