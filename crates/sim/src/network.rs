//! The Tunnel Network — `factions/syndicate/tunnels.md > Tunnel Network`, `factions/syndicate/tunnels.md > Tunnel >
//! SymmetryType - ABCD` (Side A's paths), `factions/syndicate/tunnel_menus.md > EjectMenu`;
//! `systems/controls/commands.md > Enter`. A Syndicate player's Tunnels share one network.
//!
//! - **Units off the map**: a unit inside the network is not among the sim's objects. It is
//!   [`Held`] in one store beside them (`Sim::held`), with its id, at a [`Place`]. So every system that walks the
//!   objects (movement, collision, vision, targeting, picking, records) passes it by without a filter, and a
//!   forgotten case can't show, move or hit a unit that isn't there. What must count the held units says so:
//!   Tunnel Space (`Sim::army_cap`), the invariants (`testing::invariants`), the hash and the saves, the client's
//!   control groups.
//! - **Inside**: the unit is inert. Its orders are cleared, queued ones included, its move and
//!   its attack end; an Agent keeps its load. It regenerates a share of its MaxHP every second, the Tunnel's
//!   `TunnelDef::regen_per_second` ([`Held::regenerate`]).
//! - **The transit delay**: a unit that walked in can exit only once the Tunnel's
//!   `TunnelDef::transit_delay` has passed, from any Tunnel; a unit produced inside has none ([`Held::may_exit`]).
//!   These two numbers are the Tunnel Network's, so the Tunnel type's: every Tunnel is one, at any tier
//!   ([`rules`]).
//! - **Side A's two paths** ([`Paths`], `network/paths.rs`): the exit path is Side A's Side B half, the entry path its
//!   Side D half. Each turns and flips with the Tunnel and has one fixed spot on the side's line,
//!   half its width ([`path_width`], by the Tunnel's tier) from its middle, where the client draws the path
//!   (`object_render::tunnel`).
//! - **Two abreast** ([`Paths::abreast`], from Tier 2; `factions/syndicate/tunnels.md > Tunnel > Look by tier`): two
//!   units whose widths fit together ([`pair`]) go side by side, one on each half of a path ([`Paths::halves`]): out
//!   of the exit path, the next two of the eject queue's ground lane, each on the first half's spot that is clear,
//!   a unit that pairs with neither its neighbour before nor after it alone on the path's spot ([`Eject::abreast`],
//!   `sim/network/ejects.rs`); into the entry path, a unit narrow enough to pair with its own type on the half on its
//!   side ([`EntryPath::walk_to`], [`EntryPath::reached_by`]).
//! - **The air doors** ([`Paths::air_entry`], [`Paths::air_exit`]): an air unit goes in and
//!   comes out only through the two doors on a Tier 3 Tunnel's roof, never by Side A's paths
//!   (`factions/syndicate/tunnels.md > Tunnel > Look by tier`; [`uses_air_doors`]). It rises out of the exit door,
//!   and descends into the entry door, for its type's
//!   `UnitDef::air_door_ticks`, on the map meanwhile, an air target; each door lets one aircraft
//!   through every `Tunnel::air_door_interval_ticks` (`TunnelState::air_out`, `TunnelState::air_in`), beside the ground
//!   lane (`sim/network/ejects.rs`, `sim/network/entries.rs`).
//! - **Which Tunnels** ([`admits`]): one whose tier's Transit lists the unit's base, at its pre-upgrade tier while it
//!   upgrades (`TunnelState::tier` is that tier until an upgrade completes): an air unit at Tier 3, through the air
//!   doors.
//! - **The services** ([`services`]): the manned units inside take their turns in their
//!   owner's Null Chambers ([`Held::service`]), and leave the network buffed once their turn is done.
//!
//! The steps that take units in and let them out are the sim's (`sim/network.rs`); the walk to the entry path, and the
//! flight to the air entry door, are the Enter order's (`orders::enter`).

mod paths;
pub mod services;

#[cfg(test)]
pub(crate) use paths::WALL_CLEARANCE;
pub use paths::{EntryPath, Paths, at_air_door, door_spot, glides, over_door, pair, path_width};
pub use services::Service;

use serde::{Deserialize, Serialize};

use crate::augmentation::Research;
use crate::defs::{ObjectKind, Transit, TunnelDef};
use crate::hash::{StateHash, StateHasher};
use crate::hp_restoration::regeneration::{self, Rate};
use crate::ids::ObjectId;
use crate::object::Object;
use crate::orders::state::{AttackOrder, Behaviour, Enter};
use crate::service_aboard::Charge;
use crate::tunnel;
use crate::units::Tick;

/// The Tunnel Network's rules (module docs), the Tunnel type's def: its transit delay and its regeneration
/// (`factions/syndicate/tunnels.md > Tunnel Network > Transit delay`, `factions/syndicate/tunnels.md > Regeneration
/// inside`).
pub fn rules() -> &'static TunnelDef {
    tunnel::def_of(ObjectKind::Tunnel).expect("the Tunnel has a tier table")
}

/// Where a held unit is. Match it exhaustively, and never assume a held unit's place is on the
/// map: a carrier's passengers are held at their carrier ([`Place::Carrier`]), which may itself be held.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    /// In its owner's Tunnel Network.
    Network,
    /// Inside the site it builds, this object (`construction::site`; `factions/syndicate/units/agent.md >
    /// Building > Tunnel Construction Flow`): not in the network, so no Eject brings it out and it doesn't regenerate.
    /// It comes out at the site's centre if the site goes, into the network once it completes (`sim/sites.rs`).
    Site(ObjectId),
    /// Inside this building that holds units (`crate::holding`; `systems/controls/commands.md > Enter`): an Armory's
    /// internal pool (`factions/cults/structures/armory.md > InternalRecruitCapacity`). It comes out through the
    /// building's exit doorway (Eject All), or around its footprint, alive, when the building is destroyed
    /// (`factions/cults/economy.md > Cults Building Mechanics > Evacuation on Destruction`; `sim/holding.rs`). Not in
    /// any network: it doesn't regenerate.
    Building(ObjectId),
    /// Aboard this carrier (`crate::carry`): a passenger of the Subterranean Transport
    /// (`factions/syndicate/units/subterranean_transport.md`). It comes out around the carrier as it unloads (Unload
    /// All), and dies with it (`factions/syndicate/units/subterranean_transport.md > Destroyed with passengers`). The
    /// carrier is on the map, or held itself in its owner's Tunnel Network
    /// (`factions/syndicate/units/subterranean_transport.md > Entering the Tunnel Network loaded`), where its
    /// passengers still aren't in the network: the carrier alone gets the services.
    Carrier(ObjectId),
}

/// A unit off the map (module docs): the object, with its id, where it is and since when.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Held {
    /// The unit, as it left the map but for what entering clears (module docs): its `pos` is where it stood last,
    /// and means nothing while it is held.
    pub object: Object,
    pub place: Place,
    /// The tick it came to its place: `factions/syndicate/tunnel_menus.md > EjectMenu`'s unit that has been inside
    /// the network longest comes out first; in a building, the pool's order
    /// (`Sim::held_in`).
    pub since: Tick,
    /// Whether it walked in, so that the transit delay applies from `since`; `false` for a unit produced inside,
    /// rallied into the network included, and for the Agent that finished a Tunnel (it can be ejected at once).
    pub entered: bool,
    /// The tick from which it is ready to leave the building it is in through the building's exit
    /// doorway: ejected (`factions/cults/structures/armory.md > Eject All`), or reserved by the entry at the front of
    /// the building's queue, which finished in that tick (a Release lets it out unchanged, a training trains it as it
    /// comes out: `sim/producers/pool.rs`). The building lets its ready units out one at a time, in the order they are
    /// ready (`factions/cults/structures/README.md > Choosing Recruits, Release and Eject All`), each
    /// once its doorway is free (`Sim::step_holding`). Inside until then. Saved and hashed only while set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaving: Option<Tick>,
    /// Its turns at its network's services ([`services`]): its Null Chamber turn, under way
    /// or done, while it is inside. Saved and hashed only while it has one.
    #[serde(default, skip_serializing_if = "Service::is_none")]
    pub service: Service,
    /// Its charging aboard a Hangar carrier ([`Charge`], `crate::service_aboard`): under way, or Charged. Saved and
    /// hashed only while it has one.
    #[serde(default, skip_serializing_if = "Charge::is_none")]
    pub charge: Charge,
}

impl Held {
    /// Whether the unit may leave the network in `tick`: at once if it was produced
    /// inside, the transit delay ([`rules`]) after it walked in otherwise.
    pub fn may_exit(&self, tick: Tick) -> bool {
        !self.entered || tick >= self.since.saturating_add(rules().transit_delay)
    }

    /// One tick of `factions/syndicate/tunnels.md > Regeneration inside`: the network's share of
    /// its MaxHP a second ([`rules`]), up to its MaxHP (`crate::hp_restoration::regeneration`, the rule of the Tunnel expansions' too),
    /// its Augmentations' included, at its owner's levels in `research`. Only inside the Tunnel Network: a
    /// unit held elsewhere regenerates nothing, a carrier's passengers included, wherever their carrier is.
    pub(crate) fn regenerate(&mut self, research: Research) {
        match self.place {
            Place::Network => {
                regeneration::regenerate(&mut self.object, Rate::Share(rules().regen_per_second), research)
            }
            Place::Site(_) | Place::Building(_) | Place::Carrier(_) => {}
        }
    }
}

/// Why a structure doesn't let a unit in, or a Tunnel doesn't let one out ([`admits`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum NoTransit {
    /// The object takes no units in: it is neither a Tunnel nor a building that holds units, or isn't one that works
    /// yet (under construction); nor a carrier that loads now (`carry::loads`: not the burrowed Subterranean
    /// Transport).
    NotATunnel,
    /// The kind isn't a unit.
    NotAUnit,
    /// Its tier's Transit doesn't list the unit's base (`factions/syndicate/tunnels.md > Transit Tier Requirements`):
    /// an air unit's below Tier 3 too, the doors being Tier 3's.
    Tier,
    /// A building that holds units, whose type doesn't take units of the kind in (`HoldsDef::accepts`;
    /// `systems/controls/commands.md > Enter`); a carrier, whose
    /// type carries no unit of the kind's base (`CarrierDef::places`).
    NotAccepted,
    /// A Tunnel, on the way in ([`lets_in`]), to a unit whose type never goes back into the Tunnel Network
    /// ([`one_way`]).
    OneWay,
}

/// Whether `target` lets a unit of `kind` in: a carrier by its own rule (`carry::admits`),
/// a building that holds units by its own (`holding::admits`), and a Tunnel into or out of the network by
/// `factions/syndicate/tunnels.md > Tunnel Network > Transit Tier Requirements`: it is a Tunnel in operation
/// ([`is_exit`]) whose tier's Transit lists the unit's base: Infantry from Tier 1, Vehicles from Tier 2, Air
/// units from Tier 3, by its air doors. The tier is the one the Tunnel has (`TunnelState::tier`), which an upgrade
/// under way leaves alone until it completes: a Tunnel upgrading to
/// Tier 3 lets no aircraft through (`factions/syndicate/units/specter.md`).
pub fn admits(target: &Object, kind: ObjectKind) -> Result<(), NoTransit> {
    if crate::carry::def_of(target).is_some() {
        return crate::carry::admits(target, kind);
    }
    if crate::holding::holds(target).is_some() {
        return crate::holding::admits(target, kind);
    }
    let tunnel = target;
    if !is_exit(tunnel) {
        return Err(NoTransit::NotATunnel);
    }
    let row = tunnel::tier_def(tunnel).ok_or(NoTransit::NotATunnel)?;
    let unit = kind.def().unit.as_ref().ok_or(NoTransit::NotAUnit)?;
    if passes(row.transit, Transit::of(unit.base)) {
        Ok(())
    } else {
        Err(NoTransit::Tier)
    }
}

/// Whether `target` lets a unit of `kind` in, on a way in (the gate's Enter and the entries' step; the default command
/// by the same rule, `orders::resolution`): [`admits`], and a Tunnel takes no unit whose type is one way ([`one_way`],
/// [`NoTransit::OneWay`]). The way out is [`admits`] alone, so that a one-way unit produced inside leaves. A building
/// that holds units and a carrier let in by their own rules.
pub fn lets_in(target: &Object, kind: ObjectKind) -> Result<(), NoTransit> {
    admits(target, kind)?;
    let tunnel = crate::carry::def_of(target).is_none() && crate::holding::holds(target).is_none();
    match tunnel && one_way(kind) {
        true => Err(NoTransit::OneWay),
        false => Ok(()),
    }
}

/// Whether a unit of `kind` never goes back into the Tunnel Network once out of it (`UnitDef::one_way`;
/// `factions/syndicate/units/prism.md > One way only`).
pub fn one_way(kind: ObjectKind) -> bool {
    kind.def().unit.as_ref().is_some_and(|unit| unit.one_way)
}

/// Whether a Tunnel whose tier's Transit is `transit` lets a unit of `class` through: the tier lists the class. The one
/// rule of the gate, the steps and the default command (`orders::resolution`). Air units pass at Tier 3, by the
/// air doors.
pub fn passes(transit: &[Transit], class: Transit) -> bool {
    transit.contains(&class)
}

/// Whether a unit of `kind` goes in and comes out by a Tunnel's air doors rather than Side A's paths: an air
/// unit, a Hover Craft's or a Glider's (`Transit::Air`; `factions/syndicate/tunnels.md > Tunnel > Look by tier`).
pub fn uses_air_doors(kind: ObjectKind) -> bool {
    (kind.def().unit.as_ref()).is_some_and(|unit| Transit::of(unit.base) == Transit::Air)
}

/// How far up out of an air door unit `o` is while it rises out of the exit door (`Mover::rise`) or descends
/// into the entry door (`Enter::descent`): from 0, in the door, to 1, in the air, by the whole
/// ticks of it done. `None` for a unit doing neither, in the air as any air unit is. The client draws its height by it
/// (`object_render::flight`).
pub fn door_lift(o: &Object) -> Option<f32> {
    if let Some(rise) = o.mover.as_ref().and_then(|mover| mover.rise) {
        return Some(rise.ratio());
    }
    let descent = entry(o)?.1.descent?;
    Some(1.0 - descent.ratio())
}

/// The Tunnel or carrier unit `o` is on its way into and its Enter's state: an Enter's, or an unarmed aircraft's
/// flight home with its Attack standing (`AttackOrder::home`), once begun.
pub fn entry(o: &Object) -> Option<(ObjectId, &Enter)> {
    let active = o.orders.as_ref()?.current.as_ref()?;
    match (active.order.kind, &active.state) {
        (crate::orders::OrderKind::Enter(target), Behaviour::Enter(state)) => Some((target, state)),
        (crate::orders::OrderKind::Attack(_), Behaviour::Attack(AttackOrder { home: Some(home), .. }))
            if home.flying =>
        {
            Some((home.tunnel, &home.entry))
        }
        _ => None,
    }
}

/// Whether `tunnel` is a way into and out of the network: a Tunnel with an owner, in operation
/// (`factions/syndicate/tunnels.md > Losing Tunnels`; `Object::is_operational`).
pub fn is_exit(tunnel: &Object) -> bool {
    tunnel.tunnel.is_some() && tunnel.placement.is_some() && tunnel.owner.is_some() && tunnel.is_operational()
}

/// One entry of a Tunnel's eject queue (`TunnelState::eject`; `factions/syndicate/tunnel_menus.md > EjectMenu`):
/// each click reserves a specific unit, and the queue can't be cancelled.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Eject {
    /// The reserved unit, held in the Tunnel owner's network.
    pub unit: ObjectId,
    /// The order it gets as it comes out: a produced unit's default command on its producer's rally point
    /// (`factions/syndicate/structures/README.md > Rally Point Behavior`). `None` for a player's Eject, whose unit
    /// takes the Tunnel's rally point's order as it comes out (`TunnelState::rally`), and for a rally order whose
    /// target left the game meanwhile ([`Eject::order_dropped`]).
    pub order: Option<crate::orders::OrderKind>,
    /// Whether `order` was a produced unit's rally order whose target left the game meanwhile: the unit walks straight
    /// out and idles, as with no rally point, rather than taking the Tunnel's, which is not for the units an expansion
    /// produces (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`, Rally point). Left out of files
    /// and of the hash while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub order_dropped: bool,
    /// Whether its unit is the second of a pair whose first has come out on one half of a path that takes two
    /// abreast (`Paths::abreast`; `sim/network/ejects.rs`): it comes out on a half too, the first that is clear, though
    /// no unit after it pairs with it. Left out of files and of the hash while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub abreast: bool,
}

impl StateHash for Place {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            Place::Network => h.tag(0),
            Place::Site(site) => {
                h.tag(1);
                site.hash(h);
            }
            // A tag of its own: a state with no unit in a building hashes as it did before.
            Place::Building(building) => {
                h.tag(2);
                building.hash(h);
            }
            // A tag of its own, the same way.
            Place::Carrier(carrier) => {
                h.tag(3);
                carrier.hash(h);
            }
        }
    }
}

impl StateHash for Held {
    fn hash(&self, h: &mut StateHasher) {
        let Held {
            object,
            place,
            since,
            entered,
            leaving,
            service,
            charge,
        } = self;
        object.hash(h);
        place.hash(h);
        since.hash(h);
        entered.hash(h);
        // Only while set, under a tag of its own: the goldens stand.
        if let Some(tick) = leaving {
            h.tag(1);
            tick.hash(h);
        }
        // The same for its services' turns.
        if !service.is_none() {
            h.tag(2);
            service.hash(h);
        }
        // The same for its charging aboard.
        if !charge.is_none() {
            h.tag(3);
            charge.hash(h);
        }
    }
}

impl StateHash for Eject {
    fn hash(&self, h: &mut StateHasher) {
        let Eject {
            unit,
            order,
            order_dropped,
            abreast,
        } = self;
        unit.hash(h);
        order.hash(h);
        // Only while set, under a tag of its own: the entries that could exist before it hash as they did.
        if *order_dropped {
            h.tag(1);
        }
        if *abreast {
            h.tag(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    /// A Guard, as a game has one.
    fn guard() -> Object {
        let mut t = crate::testing::ScenarioBuilder::new(&"........\n".repeat(6)).start();
        t.spawn_unit_at(1, ObjectKind::Guard, crate::ids::PlayerId(1), Vec2::new(100.0, 100.0))
            .run(1);
        t.sim().objects().next().expect("the Guard").clone()
    }

    /// A unit that walked in may leave 64 frames later, a produced one at once.
    #[test]
    fn the_transit_delay_is_for_units_that_walked_in() {
        let object = guard();
        let held = |entered| Held {
            object: object.clone(),
            place: Place::Network,
            since: 10,
            entered,
            leaving: None,
            service: Service::default(),
            charge: Default::default(),
        };
        assert!(!held(true).may_exit(10) && !held(true).may_exit(73) && held(true).may_exit(74));
        assert!(held(false).may_exit(10));
    }

    /// 1% of MaxHP a second, never above MaxHP.
    #[test]
    fn a_held_unit_regenerates_a_hundredth_of_its_max_hp_a_second() {
        let mut held = Held {
            object: guard(),
            place: Place::Network,
            since: 0,
            entered: true,
            leaving: None,
            service: Service::default(),
            charge: Default::default(),
        };
        held.object.hp = Some(60.0);
        for _ in 0..320 {
            held.regenerate(Research::NONE);
        }
        let hp = held.object.hp.unwrap();
        assert!(
            (hp - 72.0).abs() < 1e-3,
            "10 s: 50% to 60% of 120 (the Guard's MaxHP), got {hp}"
        );
        held.object.hp = Some(119.99);
        held.regenerate(Research::NONE);
        assert_eq!(held.object.hp, Some(120.0));
    }

    /// [`Eject::order_dropped`]: an entry without the mark hashes and saves as before it could have it, its file with
    /// no `order_dropped` key, and such a file loads unmarked; a marked one hashes apart from a player's Eject's entry,
    /// which has no order either, and saves the mark.
    #[test]
    fn a_dropped_order_is_hashed_and_saved_only_while_set() {
        let hash = |entry: Eject| {
            let mut h = StateHasher::new();
            entry.hash(&mut h);
            h.finish()
        };
        let entry = Eject {
            unit: ObjectId(7),
            order: None,
            order_dropped: false,
            abreast: false,
        };
        let dropped = Eject {
            order_dropped: true,
            ..entry
        };
        let to = crate::orders::Target::Point(Vec2::new(500.0, 300.0));
        let ordered = Eject {
            order: Some(crate::orders::OrderKind::Move(to)),
            ..entry
        };
        assert_ne!(hash(dropped), hash(entry));
        assert_ne!(hash(ordered), hash(entry));
        assert_ne!(hash(ordered), hash(dropped));
        // Unmarked, it hashes as an entry that never had the mark.
        assert_eq!(
            hash(Eject {
                order_dropped: false,
                ..dropped
            }),
            hash(entry)
        );
        // A file written before the mark existed (no `order_dropped` key) loads unmarked, and unmarked saves so.
        let loaded = serde_json::from_value::<Eject>(serde_json::json!({ "unit": 7, "order": null })).unwrap();
        assert_eq!(loaded, entry);
        let json = serde_json::to_value(entry).unwrap();
        assert!(json.get("order_dropped").is_none(), "{json}");
        let json = serde_json::to_value(dropped).unwrap();
        assert_eq!(serde_json::from_value::<Eject>(json).unwrap(), dropped);
    }

    /// The mark of a pair's second unit ([`Eject::abreast`]) is hashed and saved only while set, apart from a dropped
    /// order's: an unmarked entry saves with no `abreast` key, and a marked one loads marked.
    #[test]
    fn the_abreast_mark_is_hashed_and_saved_only_while_set() {
        let hash = |entry: Eject| {
            let mut h = StateHasher::new();
            entry.hash(&mut h);
            h.finish()
        };
        let entry = Eject {
            unit: ObjectId(7),
            order: None,
            order_dropped: false,
            abreast: false,
        };
        let marked = Eject { abreast: true, ..entry };
        let dropped = Eject {
            order_dropped: true,
            ..entry
        };
        assert_ne!(hash(marked), hash(entry));
        assert_ne!(hash(marked), hash(dropped));
        let json = serde_json::to_value(entry).unwrap();
        assert!(json.get("abreast").is_none(), "{json}");
        let json = serde_json::to_value(marked).unwrap();
        assert_eq!(serde_json::from_value::<Eject>(json).unwrap(), marked);
    }
}
