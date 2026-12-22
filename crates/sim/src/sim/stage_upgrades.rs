//! Buildings upgraded in place to their next stage in a game (`crate::stage_upgrade`;
//! `factions/colonists/structures/README.md > Portal Upgrade Line > Upgrading a portal`): the gate of
//! `Command::Upgrade`, what applying it does, and the completion, whose frames `Sim::step_upgrades` runs.
//!
//! - **The gate** ([`Sim::check_stage_upgrade`]): the buildings are the player's objects among those named whose type
//!   has an upgrade (`StructureDef::upgrade`), as an order's units are found (`Sim::own_units`); none is
//!   [`Reject::NoUpgrade`]. A **Start** goes, in id order, to each that is finished ([`Reject::NotFinished`]), isn't
//!   upgrading ([`Reject::Upgrading`]), has an empty build queue ([`Reject::QueueNotEmpty`]) and whose upgrade's
//!   required types its player owns ([`Reject::Requires`]), while the bank pays for it, each counting what the ones
//!   before it took ([`Reject::InsufficientCrystals`], [`Reject::InsufficientSupplies`]), as group production
//!   (`systems/controls/selection.md > SelectionGroup > No smart-casting`). None starting, the refusal is the bank's
//!   if one could have started with more, else the first building's. A **Cancel** goes to each that upgrades
//!   ([`Reject::NotUpgrading`]).
//! - **The start** ([`Sim::start_stage_upgrades`]): paid when ordered; the upgrade is the building's
//!   (`Object::stage_upgrade`), none of its frames done; a `SimEvent::StageUpgradeStarted`.
//! - **The frames**: one a tick, in `Sim::step_upgrades` beside the Tunnels' (`sim/upgrades.rs`: the same timing and
//!   the spawn-tick rule).
//! - **Completion** ([`Sim::complete_stage_upgrade`]): the kind change in place (`Sim::change_kind`, on the building's
//!   placement), the grids synced with its footprint (`paths::sync`: after phase 5b); the current HP and Shields move
//!   with the maxima (`transform::follow_max`); the rally point is kept; a `SimEvent::StageUpgradeCompleted` after the
//!   `KindChanged`.
//! - **Cancel** ([`Sim::cancel_stage_upgrades`]): what was paid goes back; a `SimEvent::StageUpgradeCancelled`.
//! - **Destroyed during it**: the upgrade leaves with the object, unrefunded.

use super::Sim;
use super::gate::{Checked, Reject};
use crate::augmentation::Research;
use crate::command::UpgradeCommand;
use crate::economy::Price;
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::paths;
use crate::stage_upgrade::{StageUpgrade, upgrade_of};
use crate::transform::follow_max;

impl Sim {
    /// The gate for `Command::Upgrade` (module docs).
    pub(super) fn check_stage_upgrade(
        &self,
        player: PlayerId,
        objects: &[ObjectId],
        command: UpgradeCommand,
    ) -> Result<Checked, Reject> {
        let buildings = self.own_units(player, objects, |o| upgrade_of(o.kind).is_some())?;
        if buildings.is_empty() {
            return Err(Reject::NoUpgrade);
        }
        if command == UpgradeCommand::Cancel {
            let buildings: Vec<ObjectId> = (buildings.into_iter())
                .filter(|id| self.objects[id].stage_upgrade.is_some())
                .collect();
            if buildings.is_empty() {
                return Err(Reject::NotUpgrading);
            }
            return Ok(Checked::CancelStageUpgrades { buildings });
        }
        let bank = self.player(player).ok_or(Reject::UnknownPlayer(player))?;
        let purse = bank.purse();
        let (mut crystals, mut supplies) = (purse.crystals, purse.supplies);
        let (mut refused, mut short) = (None, None);
        let mut starting = Vec::new();
        for id in buildings {
            let o = &self.objects[&id];
            let Some(recipe) = upgrade_of(o.kind) else {
                continue;
            };
            let refusal = if !o.is_operational() {
                Some(Reject::NotFinished(id))
            } else if o.stage_upgrade.is_some() {
                Some(Reject::Upgrading(id))
            } else if o.production.as_ref().is_some_and(|p| !p.queue.is_empty()) {
                Some(Reject::QueueNotEmpty(id))
            } else {
                (self.unmet_requirement(player, recipe.requires.iter().copied())).map(Reject::Requires)
            };
            if let Some(refusal) = refusal {
                refused.get_or_insert(refusal);
            } else if crystals < recipe.cost {
                short.get_or_insert(Reject::InsufficientCrystals);
            } else if supplies < recipe.supplies {
                short.get_or_insert(Reject::InsufficientSupplies);
            } else {
                crystals -= recipe.cost;
                supplies -= recipe.supplies;
                starting.push(id);
            }
        }
        match short.or(refused) {
            Some(refusal) if starting.is_empty() => Err(refusal),
            _ => Ok(Checked::StartStageUpgrades {
                player,
                buildings: starting,
            }),
        }
    }

    /// `buildings` start their upgrade for `player`, as the gate resolved them (module docs): the bank pays each one's
    /// price, and the upgrade is the building's; a `SimEvent::StageUpgradeStarted` each.
    pub(super) fn start_stage_upgrades(&mut self, player: PlayerId, buildings: &[ObjectId]) {
        for &id in buildings {
            let Some(recipe) = self.objects.get(&id).and_then(|o| upgrade_of(o.kind)) else {
                continue;
            };
            // The gate made sure that the bank pays.
            let Some(bank) = self.players.iter_mut().find(|p| p.id == player) else {
                return;
            };
            let price = Price {
                crystals: recipe.cost,
                supplies: recipe.supplies,
                ..Price::default()
            };
            if !bank.pay(price) {
                continue;
            }
            if let Some(o) = self.objects.get_mut(&id) {
                o.stage_upgrade = Some(StageUpgrade::new(recipe));
            }
            let to = recipe.kind;
            self.events.push(SimEvent::StageUpgradeStarted { id, to });
        }
    }

    /// Building `id`'s upgrade is complete (module docs): it becomes the kind the upgrade names, on its placement, its
    /// HP and Shields moved with their maxima and its rally point kept; a `SimEvent::StageUpgradeCompleted`. Nothing
    /// for an object that doesn't upgrade.
    pub(super) fn complete_stage_upgrade(&mut self, id: ObjectId) {
        let research = Research::new(&self.players);
        let Some(o) = self.objects.get_mut(&id) else {
            return;
        };
        let Some(upgrade) = o.stage_upgrade.take() else {
            return;
        };
        let (hp, shields, placement) = (o.hp, o.shields, o.placement);
        let (max_hp, max_shields) = (o.max_hp_with(research), o.def().max_shields);
        let rally = o.production.as_ref().and_then(|p| p.rally);
        if !self.change_kind(id, upgrade.to, placement) {
            return;
        }
        let research = Research::new(&self.players);
        let Some(o) = self.objects.get_mut(&id) else {
            return;
        };
        let follow = |current: Option<f32>, before: Option<f32>, after: Option<f32>| {
            after.map(|after| follow_max(current.unwrap_or(0.0), before.unwrap_or(0.0), after))
        };
        o.hp = follow(hp, max_hp, o.max_hp_with(research));
        o.shields = follow(shields, max_shields, o.def().max_shields);
        if let Some(production) = &mut o.production
            && production.rally.is_none()
        {
            production.rally = rally;
        }
        // The new kind's footprint may block other tiles (its open sides), and phase 5b is over.
        paths::sync(&mut self.nav, &self.objects, &mut self.nav_version);
        let kind = upgrade.to;
        self.events.push(SimEvent::StageUpgradeCompleted { id, kind });
    }

    /// Cancel Upgrade on `buildings` (their X; module docs): each one's upgrade ends, and its owner gets back what it
    /// paid; a `SimEvent::StageUpgradeCancelled` each.
    pub(super) fn cancel_stage_upgrades(&mut self, buildings: &[ObjectId]) {
        for &id in buildings {
            let Some(o) = self.objects.get_mut(&id) else {
                continue;
            };
            let (Some(owner), Some(upgrade)) = (o.owner, o.stage_upgrade.take()) else {
                continue;
            };
            if let Some(bank) = self.players.iter_mut().find(|p| p.id == owner) {
                bank.refund(Price {
                    crystals: upgrade.crystals,
                    supplies: upgrade.supplies,
                    ..Price::default()
                });
            }
            self.events.push(SimEvent::StageUpgradeCancelled {
                id,
                to: upgrade.to,
                crystals: upgrade.crystals,
                supplies: upgrade.supplies,
            });
        }
    }

    /// Building `id`'s upgrade in place under way (`crate::stage_upgrade`), for its progress bar
    /// (`StageUpgrade::progress`): `None` for an object that doesn't upgrade.
    pub fn stage_upgrade(&self, id: ObjectId) -> Option<StageUpgrade> {
        self.objects.get(&id)?.stage_upgrade
    }
}

#[cfg(test)]
mod tests;
