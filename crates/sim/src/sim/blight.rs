//! Blight in a game (`crate::blight`): its step, right after phase 5e's dead have left ([`Sim::step_blight`]).

use super::Sim;
use crate::blight::{self, Patch, Poisoned};
use crate::events::SimEvent;
use crate::ids::{ObjectId, PlayerId};
use crate::object::Object;
use crate::paths;
use crate::shape::Shape;
use crate::vision::Hiding;

impl Sim {
    /// The blight's tick (`crate::blight`), after phase 5e's dead have left: the patches whose time is over go; each
    /// Blight missile due lands, in launch order, and lays its patch over its Blight's circle (`BlightDef::radius`),
    /// which every object inside it that picks up Blight (`blight::picks_up`) picks up under its whole shape at once,
    /// revealing the missile's shooter to their owners as a damaging hit would; then each ground unit on the map picks
    /// up what its shape covers in this tick, in id order; then every poisoned object, on the map and held, runs its
    /// timer a tick (`blight::poison`), and those it kills leave the game through the removal path, credited to no one.
    pub(super) fn step_blight(&mut self) {
        let tick = self.tick;
        self.blights.expire(tick);
        let mut due = Vec::new();
        self.projectiles.retain(|p| match p.blight {
            Some(def) if p.lands_at <= tick => {
                due.push((p.shooter, Patch::lay(p.to, tick, &def)));
                false
            }
            _ => true,
        });
        for (shooter, patch) in due {
            self.land_blight(shooter, patch);
        }
        if !self.blights.is_empty() {
            for o in self.objects.values_mut() {
                if o.placement.is_none() && blight::picks_up(o) {
                    self.blights.pick_up(o, tick);
                }
            }
        }
        self.poison_all();
    }

    /// Blight patch `patch`, laid by `shooter`'s missile, lands: every object near it that picks up Blight picks up
    /// what its whole shape covers of it, in id order, and its owner sees `shooter` while it lives
    /// (`Vision::reveal`). The patch joins the store.
    fn land_blight(&mut self, shooter: ObjectId, mut patch: Patch) {
        let tick = self.tick;
        let mut owners: Vec<PlayerId> = Vec::new();
        for o in self.objects.values_mut() {
            if !blight::picks_up(o) {
                continue;
            }
            let shape = Shape::of(o);
            if !patch.near(&shape) {
                continue;
            }
            let cells = patch.pick_up(&shape);
            if cells == 0 {
                continue;
            }
            Poisoned::add(&mut o.blight, patch.dose(cells, tick), patch.pulse);
            if let Some(owner) = o.owner.filter(|owner| !owners.contains(owner)) {
                owners.push(owner);
            }
        }
        if let Some(attacker) = self.objects.get(&shooter) {
            for owner in owners {
                self.vision.reveal(owner, attacker, tick);
            }
        }
        self.blights.patches.push(patch);
    }

    /// Every poisoned object runs its timer a tick (`blight::poison`), on the map and held, in id order. Those it
    /// kills leave the game: one on the map with a `SimEvent::Died` through the removal path, the grids following; a
    /// held one through [`Sim::passengers_die`] and `Sim::remove_held`.
    fn poison_all(&mut self) {
        let mut dead: Vec<ObjectId> = Vec::new();
        for o in self.objects.values_mut() {
            if o.blight.is_some() && blight::poison(o) {
                dead.push(o.id);
                self.events.push(SimEvent::Died {
                    id: o.id,
                    kind: o.kind,
                    owner: o.owner,
                    pos: o.pos,
                    hiding: Hiding::of(o, &self.vision),
                });
            }
        }
        let mut dead_held: Vec<ObjectId> = Vec::new();
        for (&id, held) in self.held.iter_mut() {
            let o: &mut Object = &mut held.object;
            if o.blight.is_some() && blight::poison(o) {
                dead_held.push(id);
            }
        }
        if !dead.is_empty() {
            self.remove_objects(&dead);
            paths::sync(&mut self.nav, &self.objects, &mut self.nav_version);
        }
        // A held one dead with its carrier above is gone already.
        dead_held.retain(|id| self.held.contains_key(id));
        if !dead_held.is_empty() {
            self.passengers_die(&dead_held);
            self.remove_held(&dead_held);
        }
    }
}
