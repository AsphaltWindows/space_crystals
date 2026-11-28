//! The state hash of the orders (`crate::hash`): each type's fields in a fixed encoding, destructured without `..`.

use super::{ActiveOrder, Order, OrderGroup, Orders, Target};
use crate::hash::{StateHash, StateHasher};
use crate::scenario::BuildingOrientation;

impl StateHash for OrderGroup {
    fn hash(&self, h: &mut StateHasher) {
        self.0.hash(h);
    }
}

impl StateHash for Target {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            Target::Point(p) => {
                h.tag(0);
                p.hash(h);
            }
            Target::Object(id) => {
                h.tag(1);
                id.hash(h);
            }
        }
    }
}

/// Part of a Build's order (`OrderKind::Build`).
impl StateHash for BuildingOrientation {
    fn hash(&self, h: &mut StateHasher) {
        let BuildingOrientation {
            rotation,
            flip_h,
            flip_v,
        } = self;
        rotation.hash(h);
        flip_h.hash(h);
        flip_v.hash(h);
    }
}

impl StateHash for Order {
    fn hash(&self, h: &mut StateHasher) {
        let Order { kind, group, slot } = self;
        kind.hash(h);
        group.hash(h);
        slot.hash(h);
    }
}

impl StateHash for ActiveOrder {
    fn hash(&self, h: &mut StateHasher) {
        let ActiveOrder { order, since, state } = self;
        order.hash(h);
        since.hash(h);
        state.hash(h);
    }
}

impl StateHash for Orders {
    fn hash(&self, h: &mut StateHasher) {
        let Orders { queue, current, auto } = self;
        queue.hash(h);
        current.hash(h);
        auto.hash(h);
    }
}
