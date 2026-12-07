//! Mines in a game (`crate::combat::mines`): the lays right after phase 5a ([`Sim::step_lays`], `OrderKind::LayMine`),
//! and the triggers and blasts right after phase 5d ([`Sim::step_mines`]).

use super::Sim;
use super::drones::died;
use crate::combat::mines;
use crate::ids::ObjectId;
use crate::orders::lay_mine;
use crate::{paths, stock};

impl Sim {
    /// The lays, right after phase 5a (`orders::lay_mine`): each unit before `first_new` whose current order is a Lay
    /// Mine, in id order, ends it once its laying is done, and lays a mine ([`Sim::lay`]); one with an empty stock ends
    /// it at once, with no lay.
    pub(super) fn step_lays(&mut self, first_new: ObjectId) {
        let tick = self.tick;
        let ending: Vec<(ObjectId, bool)> = (self.objects.range(..first_new))
            .filter_map(|(&id, o)| {
                let laid = lay_mine::laying(o, tick)?;
                let empty = o.stock.is_none_or(|stock| stock.count == 0);
                (laid || empty).then_some((id, laid && !empty))
            })
            .collect();
        for (unit, lays) in ending {
            if let Some(orders) = self.objects.get_mut(&unit).and_then(|o| o.orders.as_mut()) {
                orders.current = None;
            }
            if lays {
                self.lay(unit);
            }
        }
    }

    /// `unit` lays a mine from its stock (`crate::combat::mines`): a mine of its stock's kind, its owner's, comes into
    /// the game where it stands, and its stock holds one less.
    fn lay(&mut self, unit: ObjectId) {
        let Some(o) = self.objects.get(&unit) else {
            return;
        };
        let Some(kind) = stock::def_of(o.kind).map(|def| def.item) else {
            return;
        };
        if mines::def_of(kind).is_none() || self.next_id == u32::MAX {
            return;
        }
        let (owner, pos) = (o.owner, o.pos);
        self.insert_object(kind, owner, pos, None, None);
        if let Some(stock) = self.objects.get_mut(&unit).and_then(|o| o.stock.as_mut()) {
            stock.count = stock.count.saturating_sub(1);
        }
    }

    /// The mines' step, right after phase 5d (`combat::mines::step`): the enemy units within a mine's trigger set its
    /// fuse, and each mine whose fuse runs out in this tick leaves the game, with a `SimEvent::Died`, and drops its
    /// blast, which lands in this tick's phase 5e.
    pub(super) fn step_mines(&mut self, first_new: ObjectId) {
        let due = mines::step(&mut self.objects, first_new, self.tick);
        if due.is_empty() {
            return;
        }
        for &id in &due {
            let Some(o) = self.objects.get(&id) else {
                continue;
            };
            if let Some(def) = mines::def_of(o.kind) {
                self.projectiles.push(mines::blast(o, &def, self.tick));
            }
            self.events.push(died(o, &self.vision));
        }
        self.remove_objects(&due);
        paths::sync(&mut self.nav, &self.objects, &mut self.nav_version);
    }
}
