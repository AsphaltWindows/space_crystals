//! The commands phase (`docs/architecture/commands-events-replays.md > Commands, events and replays`): each player command, once the gate has
//! checked it ([`Sim::validate`]), applied; an order only fills the units' queues (`systems/controls/commands.md >
//! Unit Command`), which phase 5a then starts.

use super::Sim;
use super::gate::Checked;
use crate::aircraft;
use crate::augmentation::{self, Research};
use crate::command::{Command, DebugCommand, PlayerCommand};
use crate::defs::MovementAttrs;
use crate::ids::{ObjectId, PlayerId};
use crate::orders::{Order, OrderGroup, OrderKind, destinations};

impl Sim {
    /// `docs/architecture/commands-events-replays.md > Commands, events and replays`: every command passes the gate ([`Sim::validate`]) first.
    /// A rejected one changes nothing; player input never panics the sim. The one rejection the sim reports is a
    /// Place the placement check refuses (`Sim::report_refusal`).
    ///
    /// A leave adds its player to `leavers` (once), whom the tick's defeat check defeats (`economy::defeat`).
    pub(super) fn apply_command(&mut self, cmd: &PlayerCommand, leavers: &mut Vec<PlayerId>) {
        let checked = match self.check(cmd) {
            Ok(checked) => checked,
            Err(reject) => return self.report_refusal(cmd, reject),
        };
        match checked {
            Checked::Order { units, kind, queue } => {
                // `factions/gdo/economy.md > SupplyTower > Landing and Attachment`: an attached Supply Chopper loses
                // its attachment to a command (`sim/supply_run.rs`).
                self.detach(&units);
                // An aircraft that stayed out unarmed carries out its orders, then flies home
                // (`factions/syndicate/units/specter.md > Attack`, `Sim::step_unarmed`).
                for id in &units {
                    if let Some(state) = self.objects.get_mut(id).and_then(|o| o.aircraft.as_mut()) {
                        state.stays_out = false;
                    }
                }
                self.give_order(&units, kind, queue);
                // `systems/units.md > StrideMovement > Rules` (Start jitter): each command marks the StrideMovement
                // units it is given to, immediate or queued, for a wait at their next set-off on an order
                // (`crate::jitter`). Only a command: the orders the sim gives a unit itself never mark it.
                if self.jitter_seed.is_some() {
                    let research = Research::new(&self.players);
                    for id in &units {
                        if let Some(o) = self.objects.get_mut(id)
                            && matches!(o.movement(research), Some(MovementAttrs::Stride { .. }))
                            && let Some(mover) = &mut o.mover
                        {
                            mover.jitter.marked = true;
                        }
                    }
                }
            }
            Checked::Ability { units, ability } => self.use_ability(&units, ability),
            Checked::Spawn {
                kind,
                owner,
                pos,
                placement,
            } => {
                self.insert_object(kind, owner, pos, placement, None);
                // A debug spawn is the one way a unit comes into the game from nothing, between two grid syncs: the
                // first of its class builds its grid now (`paths`), for the commands after it.
                self.cover_kind(kind);
            }
            Checked::Remove(id) => self.remove_objects(&[id]),
            Checked::Teleport { id, pos } => {
                if let Some(o) = self.objects.get_mut(&id) {
                    // A unit driving through a burrow or a surface stands on the spot its drive starts or ends on
                    // (`crate::underground::surface_pos`), which the gate checked at `pos`: that spot moves there,
                    // and the unit with it, the rest of its drive kept.
                    let pos = pos + (o.pos - crate::underground::surface_pos(o));
                    // No interpolation from the old position.
                    o.pos = pos;
                    o.prev_pos = pos;
                    // A path from the old position leads nowhere now.
                    if let Some(mover) = &mut o.mover {
                        mover.repath(self.tick);
                        // Nor does it arrive with the speed it had (`Mover::momentum`).
                        mover.momentum = glam::Vec2::ZERO;
                    }
                }
            }
            Checked::AutoTargeting(on) => self.auto_targeting = on,
            Checked::SetResources { player, banks } => self.set_resources(player, banks),
            Checked::SetTier { id, tier } => self.set_tier(id, tier),
            Checked::CompleteResearch { player, tech } => {
                self.give_tech(player, tech);
            }
            Checked::Eject { tunnel, unit } => self.queue_eject(tunnel, unit, None),
            Checked::Expand {
                tunnel,
                kind,
                placement,
            } => self.start_expansion(cmd.player, tunnel, kind, placement),
            Checked::CancelOperation { tunnel } => self.cancel_operation(tunnel),
            Checked::Upgrade { tunnel, to, price } => self.start_upgrade(cmd.player, tunnel, to, price),
            Checked::Production { player, plan } => self.apply_production(player, plan),
            Checked::Construction { player, resolved } => self.apply_construction(player, resolved),
            Checked::Holding { buildings, command } => self.apply_holding(&buildings, command),
            Checked::Cast { caster, ability, at } => self.cast(caster, ability, at),
            Checked::SetAugmentation { id, augmentation } => {
                // Its HP follows its MaxHP (`augmentation::set`).
                let research = Research::new(&self.players);
                if let Some(o) = self.objects.get_mut(&id) {
                    augmentation::set(o, augmentation, research);
                }
            }
            // The towers' Scheduled Supply Delivery Station (`sim/supply_run.rs`).
            Checked::Schedule { towers, station } => self.schedule(&towers, station),
            Checked::StartStageUpgrades { player, buildings } => self.start_stage_upgrades(player, &buildings),
            Checked::CancelStageUpgrades { buildings } => self.cancel_stage_upgrades(&buildings),
            Checked::Leave => {
                if !leavers.contains(&cmd.player) {
                    leavers.push(cmd.player);
                }
            }
            // The next tick starts on the command's rules (`sim/rules.rs`).
            Checked::SetRules => {
                if let Command::Debug(DebugCommand::SetRules(rules)) = &cmd.command {
                    self.set_rules(rules);
                }
            }
        }
    }

    /// `systems/controls/commands.md > Unit Command`: one order for each of `units` (checked: unique existing
    /// units), sharing a new order group. A location order (Move to a point, AttackMove, Patrol, Reverse, Lay Mine)
    /// gives each unit of a group its own destination by the magic box (`> Group Destinations (Magic Box)`,
    /// `docs/movement.md > 6.4`),
    /// resolved here, at the click, and kept in the unit's order; a Shift-queued one builds the
    /// box where the units' earlier orders leave them. Orders only fill queues here; phase 5a
    /// starts them. An order given without Shift replaces the unit's, a Build among them refunded, and a Build is paid
    /// for as it is given (`sim/builds.rs`). A group's Build is one order, paid once (`sim/builds/shared.rs`).
    /// A Rebase reassigns each aircraft that takes it as it is given (`Sim::rebase`); a Return to Base sends each one
    /// home by its rearming archetype (`Sim::return_order`).
    pub(super) fn give_order(&mut self, units: &[ObjectId], kind: OrderKind, queue: bool) {
        let group = OrderGroup(self.next_group);
        self.next_group = self.next_group.wrapping_add(1);
        let slots = match kind.point().filter(|_| kind.spec().to_point) {
            Some(click) => {
                // One player's units (the gate), sent by what that player knows of the ground.
                let owner = units.first().and_then(|id| self.objects.get(id)).and_then(|o| o.owner);
                if let Some(player) = owner {
                    self.nav.ensure_known(player);
                }
                destinations::assign(self.nav.planning(owner), &self.map, &self.objects, units, click, queue)
            }
            // Each unit goes by the order itself (no magic box).
            None => vec![None; units.len()],
        };
        if self.gives_shared_build(units, kind) {
            return self.give_shared_build(units, kind, queue, group);
        }
        for (id, slot) in units.iter().zip(slots) {
            // An aircraft that rearms in its network takes a Return to Base as an Enter into the Tunnel nearest it now
            // (`Sim::return_order`).
            let networked = self.objects.get(id).filter(|o| aircraft::rearms_in_network(o.kind));
            let kind = match (kind, networked) {
                (OrderKind::ReturnToBase, Some(o)) => match self.return_order(o) {
                    Some(home) => home,
                    None => continue,
                },
                (kind, _) => kind,
            };
            // A Rebase assigns the aircraft as it is given (`Sim::rebase`): one the Airfield has no room for
            // any more gets no order.
            if let OrderKind::Rebase(airfield) = kind
                && !self.rebase(*id, airfield)
            {
                continue;
            }
            if !queue {
                self.drop_orders(*id);
            }
            let price = self.price_of_order(*id, kind);
            // An Enter onto a Tunnel while burrowed surfaces first (`Sim::surface_ahead`).
            let surface = self.surface_ahead(*id, kind);
            // A full queue drops the order for this unit only.
            let given =
                (self.objects.get_mut(id).and_then(|o| o.orders.as_mut())).is_some_and(|orders| match surface {
                    Some(surface) => {
                        let ahead = Order {
                            kind: surface,
                            group,
                            slot: None,
                        };
                        orders.give(ahead, queue) && orders.give(Order { kind, group, slot }, true)
                    }
                    None => orders.give(Order { kind, group, slot }, queue),
                });
            if let (true, Some((player, price))) = (given, price) {
                self.pay_build(player, price);
            }
        }
    }
}
