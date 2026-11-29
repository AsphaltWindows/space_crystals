//! Unit stocks — `systems/mechanics/spawned_objects.md > Stock and purchase`; the Drone Operator's stock and its
//! Build Drone purchase, `factions/gdo/units/drone_operator.md > Drone Stock`. A unit whose type has a stock
//! (`UnitDef::stock`) holds a [`Stock`]: how many items it has, the purchase under way and those waiting.
//!
//! - **The start**: its type's `start` items as it comes into the game ([`fresh`], `Sim::new_object`).
//! - **Buying** (`Ability::Buy`, the operator's F; `sim/drones.rs`): its type's price in Space Crystals is paid at the
//!   press, through the bank's checked spend, and the purchase takes its type's frames, one in each economy phase from
//!   that of the press on, at full speed whatever the Power: units draw none ([`step`]). Then the stock holds one more.
//!   It keeps the unit's orders, as a Riot Shield or a Convert does. When a press is refused is its type's rule
//!   (`StockDef::purchase`, [`refusal`]), so the stock never passes its type's max:
//!   - [`PurchaseRule::OnceEnded`]: refused while the stock is full, while a purchase runs, and while the unit's drone
//!     is out: Build Drone waits for the operator's drone to end;
//!   - [`PurchaseRule::Queued`]: refused once the items held, the purchase under way and those waiting fill the max.
//!     A press while one runs waits ([`Stock::queued`]), and each starts as the one before it ends, so they take
//!     their type's frames one after another.
//!
//!   The purchases still waiting go with a unit that dies, with no refund: Placeholder (Q0208 point 1). None can be
//!   cancelled: Placeholder (Q0208 point 2).
//! - **Spending** is an order: the operator's Launch (`OrderKind::Launch`, `crate::tether`), and Lay Mine.
//!
//! No type of the design gains or loses a stock by a change of kind: `Sim::change_kind` keeps it.

use crate::sim::capabilities as cap;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::defs::{ObjectKind, PurchaseRule, StockDef};
use crate::economy::RATIO_ONE;
use crate::hash::{StateHash, StateHasher};
use crate::ids::ObjectId;
use crate::object::Object;
use crate::progress::Progress;

/// A unit's stock (module docs).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stock {
    /// The items it holds, from none to its type's max.
    pub count: u32,
    /// The purchase under way, its frames done of its type's; none while it buys nothing. Left out of files while
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buying: Option<Progress>,
    /// The purchases waiting after the one under way, each paid at its press ([`PurchaseRule::Queued`]); none under
    /// the other rule. Left out of files while none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub queued: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// Why a unit can't start a purchase now ([`refusal`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Unbuyable {
    /// Its stock holds its type's max.
    Full,
    /// It buys one already.
    Buying,
    /// Its drone is out (`Object::drone`).
    DroneOut,
}

/// The stock of `kind`'s type, if it has one.
pub fn def_of(kind: ObjectKind) -> Option<StockDef> {
    kind.def().unit.as_ref()?.stock
}

/// What a unit of `kind` starts with (module docs): its type's start, at most its max, nothing being bought; none for
/// a type without a stock.
pub fn fresh(kind: ObjectKind) -> Option<Stock> {
    def_of(kind).map(|def| Stock {
        count: def.start.min(def.max),
        buying: None,
        queued: 0,
    })
}

/// Why `o`, a unit with a stock, can't buy one more now, if it can't, by its type's rule (module docs). Under
/// [`PurchaseRule::OnceEnded`], in this order: its drone is out, it buys one already, its stock is full. Under
/// [`PurchaseRule::Queued`], only full: the items held, the purchase under way and those waiting fill its max.
/// Whether its owner can pay is the gate's to say.
pub fn refusal(o: &Object, stock: &Stock) -> Option<Unbuyable> {
    let (max, rule) = def_of(o.kind).map_or((0, PurchaseRule::OnceEnded), |def| (def.max, def.purchase));
    if rule == PurchaseRule::Queued {
        let bought = stock.count + u32::from(stock.buying.is_some()) + stock.queued;
        return (bought >= max).then_some(Unbuyable::Full);
    }
    if o.drone.is_some() {
        Some(Unbuyable::DroneOut)
    } else if stock.buying.is_some() {
        Some(Unbuyable::Buying)
    } else if stock.count >= max {
        Some(Unbuyable::Full)
    } else {
        None
    }
}

/// The purchase of one more item starts in `o`'s stock (module docs), its type's frames long, or waits for the one
/// under way: the gate checked it may ([`refusal`]), and its owner has paid. Returns whether it did.
pub fn start_buying(o: &mut Object) -> bool {
    let Some(def) = def_of(o.kind) else {
        return false;
    };
    let Some(stock) = &mut o.stock else {
        return false;
    };
    if stock.buying.is_some() {
        stock.queued += 1;
    } else {
        stock.buying = Some(Progress::new(def.frames));
    }
    true
}

/// The stocks' step, in the economy phase: every purchase under way of the units before `first_new` takes one frame at
/// full speed (module docs: units draw no Power), in id order, and one whose frames are done adds its item to the
/// stock, never past its type's max, and the next waiting starts. Returns the units whose purchase completed.
pub fn step(objects: &mut BTreeMap<ObjectId, Object>, first_new: ObjectId) -> Vec<ObjectId> {
    let mut bought = Vec::new();
    for o in objects.range_mut(..first_new).map(|(_, o)| o) {
        let Some(stock) = &mut o.stock else {
            continue;
        };
        let Some(progress) = &mut stock.buying else {
            continue;
        };
        if !progress.step(RATIO_ONE) {
            continue;
        }
        let def = def_of(o.kind);
        if def.is_some_and(|def| stock.count < def.max) {
            stock.count += 1;
        }
        stock.buying = None;
        if let Some(def) = def.filter(|_| stock.queued > 0) {
            stock.queued -= 1;
            stock.buying = Some(Progress::new(def.frames));
        }
        bought.push(o.id);
    }
    bought
}

impl StateHash for Stock {
    fn hash(&self, h: &mut StateHasher) {
        let Stock { count, buying, queued } = self;
        count.hash(h);
        buying.hash(h);
        // Only while some wait, so that a stock without any hashes as before.
        if *queued != 0 {
            1u8.hash(h);
            queued.hash(h);
        }
    }
}

/// `Object::stock` as a capability (`crate::sim::capabilities`): its type's start. No type of the design gains or
/// loses a stock by a change of kind.
pub(crate) struct StockCapability;

impl cap::Capability for StockCapability {
    fn tags(&self) -> &'static [u8] {
        &[11]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 11, &o.stock);
    }

    fn fresh(&self, o: &mut cap::Object, _at: &cap::Fresh) {
        o.stock = self::fresh(o.kind);
    }
}

#[cfg(test)]
mod tests;
