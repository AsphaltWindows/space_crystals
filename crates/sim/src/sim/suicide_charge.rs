//! Suicide charges in a game (`crate::suicide_charge`, its module docs the rules): the gate of the order
//! ([`Sim::check_suicide_charge`], `OrderKind::SuicideCharge`), and the detonations right after phase 5d
//! ([`Sim::step_charges`]).

use super::Sim;
use super::drones::died;
use crate::ids::{ObjectId, PlayerId};
use crate::orders::suicide_charge::charging;
use crate::shape::Shape;
use crate::sim::Reject;
use crate::{paths, suicide_charge};

impl Sim {
    /// The gate of a suicide charge on `target`: an object `player` knows (`Sim::check_target_known`), a destructible
    /// one ([`Reject::NotAttackable`]). Of `units`, those that have a charge ([`Reject::LacksAbility`] if none has),
    /// whose owner has its technology ([`Reject::RequiresTech`]), and whose charge reaches the target's domain as the
    /// player knows it ([`Reject::CannotHit`]), the target itself left out, take it; the others ignore it.
    pub(crate) fn check_suicide_charge(
        &self,
        player: PlayerId,
        units: Vec<ObjectId>,
        target: ObjectId,
    ) -> Result<Vec<ObjectId>, Reject> {
        if !self.known_kind(player, target)?.def().destructible {
            return Err(Reject::NotAttackable(target));
        }
        self.check_target_known(player, target)?;
        let charges = |id: &ObjectId| (self.objects.get(id)).and_then(|o| Some((o, suicide_charge::def_of(o.kind)?)));
        let mut ordered: Vec<ObjectId> = (units.into_iter())
            .filter(|id| *id != target && charges(id).is_some())
            .collect();
        if ordered.is_empty() {
            return Err(Reject::LacksAbility);
        }
        let mut lacking = None;
        ordered.retain(|id| {
            let Some((o, def)) = charges(id) else {
                return false;
            };
            let has = (o.owner.and_then(|p| self.player(p))).is_some_and(|p| p.has(def.gate));
            if !has {
                lacking.get_or_insert(def.gate);
            }
            has
        });
        if let (true, Some(tech)) = (ordered.is_empty(), lacking) {
            return Err(Reject::RequiresTech(tech));
        }
        let domain = self.known_domain(player, target)?;
        ordered.retain(|id| charges(id).is_some_and(|(_, def)| suicide_charge::reaches(def, domain)));
        if ordered.is_empty() {
            return Err(Reject::CannotHit(target));
        }
        Ok(ordered)
    }

    /// The detonations, right after phase 5d (`crate::suicide_charge`, module docs): each unit charging an object it
    /// touches where 5d left them, neither of them held (the unit in stasis or disabled, the target in stasis), leaves
    /// the game with a `SimEvent::Died` and drops its blast at the point of the target nearest to it, which lands in
    /// this tick's phase 5e. In id order.
    pub(super) fn step_charges(&mut self, first_new: ObjectId) {
        let mut due = Vec::new();
        for o in self.objects.range(..first_new).map(|(_, o)| o) {
            let (Some(target), Some(def)) = (charging(o), suicide_charge::def_of(o.kind)) else {
                continue;
            };
            let Some(t) = self.objects.get(&target) else {
                continue;
            };
            if o.stasis.is_some() || o.disabled.is_some() || t.stasis.is_some() {
                continue;
            }
            // Its body as the movement step measures an object goal's reach (`movement::follow`): its turned
            // silhouette's bounding box, so that a charger its mover deems arrived touches.
            let silhouette = Shape::on_map(o, &self.map);
            let mine = Shape::rect(silhouette.centre(), silhouette.bound_half());
            let theirs = Shape::on_map(t, &self.map);
            if suicide_charge::touches(&mine, &theirs) {
                due.push((o.id, suicide_charge::blast(o, def, theirs.nearest_to(&mine), self.tick)));
            }
        }
        if due.is_empty() {
            return;
        }
        let mut gone = Vec::with_capacity(due.len());
        for (id, blast) in due {
            if let Some(o) = self.objects.get(&id) {
                self.events.push(died(o, &self.vision));
            }
            self.projectiles.push(blast);
            gone.push(id);
        }
        self.remove_objects(&gone);
        paths::sync(&mut self.nav, &self.objects, &mut self.nav_version);
    }
}
