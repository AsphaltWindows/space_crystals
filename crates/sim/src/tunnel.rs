//! The Tunnel's tier (`factions/syndicate/tunnels.md > Tunnel > Tiers`): one Tunnel type, whose
//! objects carry their tier ([`TunnelState`], `Object::tunnel`), rather than a type per tier, so that counts,
//! selections and records see the same object through its upgrades. The tier table is the type's
//! (`StructureDef::tunnel`, a `TunnelDef`).
//!
//! - **State**: every object of a type with a tier table has a [`TunnelState`], and no other object; a new one is at
//!   Tier 1 ([`fresh`]: `factions/syndicate/tunnels.md > Starting Conditions`, and a Tunnel an Agent builds starts at
//!   the base tier too). Hashed only while set, and serialized.
//! - **MaxHP** is the tier's (`Object::max_hp`, [`tier_def`]): 600, 800 and 1000.
//! - **A change of tier** ([`set_tier`]) is the one place a tier changes: an upgrade's completion
//!   (`sim/upgrades.rs`) and the debug command (`DebugCommand::SetTier`). The HP follows the MaxHP: on completion,
//!   current HP rises with max HP and damage stays.
//! - **The reserved tier** ([`TunnelState::reserved_tier`]): during an upgrade the Tunnel is at its tier
//!   for everything but the Tunnel Area it holds against the others, which is the target tier's
//!   (`factions/syndicate/tunnels.md > Cost Scaling > Upgrade Costs`).
//!
//! The Tunnel Area's radius and the transit by tier are in the table for the systems that use them.

pub mod area;
mod operation;

pub use operation::Operation;

use crate::sim::capabilities as cap;
use serde::{Deserialize, Serialize};

use crate::defs::{ObjectKind, TierDef, TunnelDef};
/// A Tunnel's hatch squares, read off its sides as placed (`economy::drop_off`): Space Crystals at Side B,
/// Supplies at Side D.
pub use crate::economy::drop_off::{Resource, hatch_square};
use crate::hash::{StateHash, StateHasher};
use crate::network::Eject;
use crate::object::Object;
use crate::production::Rally;
use crate::transform::follow_max;
use crate::units::Tick;

/// The tier a Tunnel starts at: Tier 1, the base (`factions/syndicate/tunnels.md > Tunnel > Tiers`).
pub const BASE_TIER: u8 = 1;

/// A Tunnel's state: its tier, from 1 to the number of its table's tiers (3), its eject queue,
/// its one operation, when an aircraft last passed each of its air doors, and its rally point.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TunnelState {
    pub tier: u8,
    /// `factions/syndicate/tunnel_menus.md > EjectMenu`: the units waiting to come out of this Tunnel's exit path,
    /// first come, first served: those a player's Eject reserved and those a surface rally point sends out by
    /// themselves, each held in its owner's network (`crate::network`). Left out of files
    /// and of the hash while empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub eject: Vec<Eject>,
    /// The operation the Tunnel performs, if any ([`Operation`]): one operation at a time
    /// (`factions/syndicate/tunnels.md > Construction and Upgrade Rules`). Left out of files and of the hash while
    /// `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<Operation>,
    /// The tick the last aircraft came out of the Tunnel's air exit door (`crate::network`): the door has its own
    /// interval: the next comes out `Tunnel::air_door_interval_ticks` after it at the soonest. Left out of files and of
    /// the hash while `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub air_out: Option<Tick>,
    /// The tick the last aircraft began its descent into the Tunnel's air entry door (the same rate as the exit door):
    /// the next begins `Tunnel::air_door_interval_ticks` after it at the soonest. Left out of files
    /// and of the hash while `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub air_in: Option<Tick>,
    /// The rally point of the units it ejects (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState`,
    /// Rally point): none at first; set and kept as a production building's (`production::rally`,
    /// [`Object::rally`]); each unit a player's Eject brings out takes its order on it as it comes out
    /// (`Sim::eject_next`). Left out of files and of the hash while `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rally: Option<Rally>,
}

impl TunnelState {
    /// A Tunnel at `tier` with nothing queued to come out, no operation, no aircraft through its doors yet, and no
    /// rally point.
    pub fn at(tier: u8) -> Self {
        Self {
            tier,
            eject: Vec::new(),
            operation: None,
            air_out: None,
            air_in: None,
            rally: None,
        }
    }

    /// Whether the air door an aircraft last passed in tick `last` (`TunnelState::air_out`,
    /// `TunnelState::air_in`) lets the next through in `tick`: `Tunnel::air_door_interval_ticks` after it, or at once
    /// if none has passed it.
    pub fn door_free(last: Option<Tick>, tick: Tick) -> bool {
        let interval = crate::ruleset::rules().tuning.tunnel.air_door_interval_ticks;
        last.is_none_or(|last| tick >= last.saturating_add(interval))
    }

    /// The tier whose Tunnel Area the Tunnel holds against the others: its tier, but during an upgrade the target
    /// tier's: the target tier's larger area is held from the upgrade's start (`factions/syndicate/tunnels.md > Cost
    /// Scaling > Upgrade Costs`). Transit, the exits, Tunnel Space and reclaiming read the tier itself: the old tier
    /// serves transit until the upgrade finishes.
    pub fn reserved_tier(&self) -> u8 {
        let to = self.operation.and_then(Operation::upgrade_to);
        to.map_or(self.tier, |to| to.max(self.tier))
    }
}

/// The tier table of objects of `kind`: the Tunnel's; `None` for every other type.
pub fn def_of(kind: ObjectKind) -> Option<&'static TunnelDef> {
    kind.def().structure.as_ref()?.tunnel.as_ref()
}

/// Whether objects of `kind` are a Tunnel's expansion buildings (`factions/syndicate/tunnels.md > Losing Tunnels`):
/// what a lost Tunnel leaves neutral and a new one takes back (`sim/tunnels.rs`), and what occupies tunnel-region
/// (`economy::army`). The underground structures (`StructureDef::underground`: the Hideout, the Optics Lab, the
/// Chemical Plant), and the pop-up Laser Turret (`StructureDef::popup`), a Tunnel expansion in all but name that
/// behaves exactly like the Tunnel's other expansions when its Tunnel is lost
/// (`factions/syndicate/structures/laser_turret.md > When its Tunnel is lost`) and takes Tunnel Region as an expansion
/// does (`factions/syndicate/structures/laser_turret.md > Pop-up turret`).
pub fn is_expansion(kind: ObjectKind) -> bool {
    (kind.def().structure.as_ref()).is_some_and(|structure| structure.underground || structure.popup.is_some())
}

/// What a new object of `kind` starts with: a Tunnel at [`BASE_TIER`], every other type nothing.
pub(crate) fn fresh(kind: ObjectKind) -> Option<TunnelState> {
    def_of(kind).map(|_| TunnelState::at(BASE_TIER))
}

/// The row of `o`'s tier in its table: its MaxHP, Tunnel Area radius and transit now. `None` for an object that isn't
/// a Tunnel.
pub fn tier_def(o: &Object) -> Option<&'static TierDef> {
    def_of(o.kind)?.tier(o.tunnel.as_ref()?.tier)
}

/// Object `o`, a Tunnel, goes to tier `tier`: its MaxHP becomes that tier's, and its HP rises or falls by as much,
/// so that the damage it has taken stays (by the rule of a changing maximum:
/// `transform::follow_max`, which never kills a Tunnel lowered by the debug command). Returns whether it did: not for
/// an object that isn't a Tunnel, nor for a tier its table hasn't.
pub(crate) fn set_tier(o: &mut Object, tier: u8) -> bool {
    let Some(def) = def_of(o.kind) else {
        return false;
    };
    let (Some(state), Some(to)) = (o.tunnel.as_mut(), def.tier(tier)) else {
        return false;
    };
    let from = def.tier(state.tier).map_or(to.max_hp, |row| row.max_hp);
    state.tier = tier;
    if let Some(hp) = &mut o.hp {
        *hp = follow_max(*hp, from, to.max_hp);
    }
    true
}

impl StateHash for TunnelState {
    fn hash(&self, h: &mut StateHasher) {
        let TunnelState {
            tier,
            eject,
            operation,
            air_out,
            air_in,
            rally,
        } = self;
        tier.hash(h);
        // Only while something is queued, so that a Tunnel without a queue hashes as before the queue existed.
        if !eject.is_empty() {
            h.tag(1);
            eject.hash(h);
        }
        // The same for the operation.
        if let Some(operation) = operation {
            h.tag(2);
            operation.hash(h);
        }
        // And for the air doors, each under a tag of its own: games in which no aircraft passes one hash as
        // before the fields existed.
        if let Some(tick) = air_out {
            h.tag(3);
            tick.hash(h);
        }
        if let Some(tick) = air_in {
            h.tag(4);
            tick.hash(h);
        }
        // And for the rally point: a Tunnel without one hashes as before it could have one.
        if let Some(rally) = rally {
            h.tag(5);
            rally.hash(h);
        }
    }
}

/// `Object::tunnel` as a capability (`crate::sim::capabilities`): `factions/syndicate/tunnels.md > Tunnel > Tiers`, a
/// Tunnel starts at Tier 1.
pub(crate) struct TunnelCapability;

impl cap::Capability for TunnelCapability {
    fn tags(&self) -> &'static [u8] {
        &[1]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 1, &o.tunnel);
    }

    fn fresh(&self, o: &mut cap::Object, _at: &cap::Fresh) {
        o.tunnel = self::fresh(o.kind);
    }

    /// A Tunnel keeps its tier if it stays a Tunnel (no type of the design becomes one or stops being one).
    fn on_change_kind(&self, o: &mut cap::Object, fresh: &mut cap::Object, change: &cap::KindChange) {
        let keep = def_of(change.from) == def_of(change.to);
        o.tunnel = cap::rebuilt(o.tunnel.take(), fresh.tunnel.take(), keep);
    }

    /// A Tunnel's eject queue (`crate::network`): a queued unit that is gone leaves it, and a rally order on an
    /// object that is gone goes, so that the unit walks straight out and idles (`Eject::order_dropped`). Its rally
    /// point on an object that is gone resets as a producer's does (`production::ProductionCapability`'s).
    fn forget(&self, o: &mut cap::Object, gone: &cap::Gone) {
        if let Some(tunnel) = &mut o.tunnel {
            tunnel.eject.retain(|entry| !gone.is(entry.unit));
            for entry in &mut tunnel.eject {
                if entry
                    .order
                    .and_then(|order| order.target())
                    .is_some_and(|id| gone.is(id))
                {
                    entry.order = None;
                    entry.order_dropped = true;
                }
            }
            crate::production::rally::forget(&mut tunnel.rally, |id| gone.is(id) && !(gone.remembered)(id));
            // The expansion it was building is gone, cancelled or destroyed: its operation ends
            // (`sim/expansions.rs`).
            if (tunnel.operation).is_some_and(|operation| operation.site().is_some_and(|id| gone.is(id))) {
                tunnel.operation = None;
            }
        }
    }

    fn invariant(&self, sim: &cap::Sim, _checks: &cap::Checks) -> Result<(), cap::Violation> {
        crate::testing::invariants::operations::operations(sim)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{ObjectId, PlayerId};
    use crate::object::Placement;
    use crate::progress::Progress;
    use crate::units::TilePos;

    /// A Tunnel of player 1's at Tier 1, as `Sim::insert_object` makes one, with `hp`.
    fn tunnel(hp: f32) -> Object {
        let kind = ObjectKind::Tunnel;
        let placement = Placement::new(TilePos::new(2, 2), kind.def().footprint);
        Object {
            hp: Some(hp),
            shields: None,
            placement: Some(placement),
            tunnel: fresh(kind),
            ..Object::new(ObjectId(1), kind, Some(PlayerId(1)), placement.center())
        }
    }

    /// Only the Tunnel carries a tier, from Tier 1; its MaxHP is its tier's.
    #[test]
    fn a_tunnel_starts_at_tier_1_with_its_max_hp() {
        for &kind in ObjectKind::ALL {
            assert_eq!(fresh(kind).is_some(), kind == ObjectKind::Tunnel, "{kind:?}");
        }
        let t = tunnel(600.0);
        assert_eq!(t.tunnel, Some(TunnelState::at(1)));
        assert_eq!(
            (t.max_hp(), tier_def(&t).map(|row| row.area_radius)),
            (Some(600.0), Some(2))
        );
    }

    /// `factions/syndicate/tunnels.md > Tiers` (HP 600 / 800 / 1000): a Tunnel at 500/600 HP upgraded to Tier 2 ends at
    /// 700/800.
    #[test]
    fn a_change_of_tier_keeps_the_damage() {
        let mut t = tunnel(500.0);
        assert!(set_tier(&mut t, 2));
        assert_eq!((t.hp, t.max_hp()), (Some(700.0), Some(800.0)));
        assert!(set_tier(&mut t, 3));
        assert_eq!((t.hp, t.max_hp()), (Some(900.0), Some(1000.0)));
        // Lowered (by the debug command only): the damage stays, and a Tunnel that would reach 0 keeps its HP.
        assert!(set_tier(&mut t, 1));
        assert_eq!((t.hp, t.max_hp()), (Some(500.0), Some(600.0)));
        let mut low = tunnel(1000.0);
        assert!(set_tier(&mut low, 3));
        low.hp = Some(300.0);
        assert!(set_tier(&mut low, 1));
        assert_eq!(low.hp, Some(300.0));
        // No tier 0 or 4, and nothing but a Tunnel has a tier.
        assert!(!set_tier(&mut t, 0) && !set_tier(&mut t, 4));
        assert_eq!(t.tunnel, Some(TunnelState::at(1)));
        let mut other = tunnel(1.0);
        other.kind = ObjectKind::Hideout;
        assert!(!set_tier(&mut other, 2));
    }

    /// Saves: a Tunnel's object file holds its tier; any other object's has no `tunnel` key, so its file is as it
    /// was before tiers existed, and such a file loads with none.
    #[test]
    fn only_a_tunnel_saves_a_tier() {
        let mut t = tunnel(600.0);
        assert!(set_tier(&mut t, 2));
        let json = serde_json::to_value(&t).unwrap();
        assert_eq!(json["tunnel"], serde_json::json!({ "tier": 2 }));
        assert_eq!(serde_json::from_value::<Object>(json).unwrap(), t);
        let mut other = tunnel(400.0);
        (other.kind, other.tunnel) = (ObjectKind::Hideout, None);
        let json = serde_json::to_value(&other).unwrap();
        assert!(json.get("tunnel").is_none(), "{json}");
        assert_eq!(serde_json::from_value::<Object>(json).unwrap(), other);
    }

    /// The tier hashes as a value of its own; an object without one hashes nothing for it (`Object`'s hash).
    #[test]
    fn the_tier_is_hashed() {
        let hash = |state: TunnelState| {
            let mut h = StateHasher::new();
            state.hash(&mut h);
            h.finish()
        };
        assert_ne!(hash(TunnelState::at(1)), hash(TunnelState::at(2)));
        // The eject queue is hashed while it holds something.
        let queued = TunnelState {
            eject: vec![Eject {
                unit: ObjectId(7),
                order: None,
                order_dropped: false,
                abreast: false,
            }],
            ..TunnelState::at(1)
        };
        assert_ne!(hash(queued.clone()), hash(TunnelState::at(1)));
        // And the operation while there is one, apart from the queue.
        let building = |site| TunnelState {
            operation: Some(Operation::Building(ObjectId(site))),
            ..TunnelState::at(1)
        };
        assert_ne!(hash(building(7)), hash(TunnelState::at(1)));
        assert_ne!(hash(building(7)), hash(building(8)));
        assert_ne!(hash(building(7)), hash(queued));
        // An upgrade: apart from an expansion, by its progress and by its tier.
        let upgrading = |elapsed, to| TunnelState {
            operation: Some(Operation::Upgrading {
                progress: Progress { elapsed, total: 480 },
                to,
            }),
            ..TunnelState::at(1)
        };
        assert_ne!(hash(upgrading(0, 2)), hash(TunnelState::at(1)));
        assert_ne!(hash(upgrading(0, 2)), hash(upgrading(1, 2)));
        assert_ne!(hash(upgrading(0, 2)), hash(upgrading(0, 3)));
        assert_ne!(hash(upgrading(7, 2)), hash(building(7)));
        // The air doors' last aircraft, each while there was one, apart from each other.
        let out = TunnelState {
            air_out: Some(40),
            ..TunnelState::at(3)
        };
        let into = TunnelState {
            air_in: Some(40),
            ..TunnelState::at(3)
        };
        assert_ne!(hash(out.clone()), hash(TunnelState::at(3)));
        assert_ne!(hash(into.clone()), hash(TunnelState::at(3)));
        assert_ne!(hash(out.clone()), hash(into));
        let later = TunnelState {
            air_out: Some(41),
            ..out.clone()
        };
        assert_ne!(hash(out), hash(later));
    }

    /// The air entry door has the exit door's interval: a door an aircraft passed in tick 40
    /// lets the next through from that tick plus the interval; one none has passed, at once.
    #[test]
    fn an_air_door_lets_one_aircraft_through_every_interval() {
        let interval = crate::ruleset::rules().tuning.tunnel.air_door_interval_ticks;
        assert!(TunnelState::door_free(None, 0));
        assert!(!TunnelState::door_free(Some(40), 40));
        assert!(!TunnelState::door_free(Some(40), 40 + interval - 1));
        assert!(TunnelState::door_free(Some(40), 40 + interval));
        assert!(
            TunnelState::door_free(Some(u32::MAX - 1), u32::MAX),
            "no overflow at the last tick"
        );
    }

    /// The Tunnel Area a Tunnel holds is its tier's, but during an upgrade the target tier's.
    #[test]
    fn an_upgrade_reserves_its_target_tier() {
        let mut state = TunnelState::at(2);
        assert_eq!(state.reserved_tier(), 2);
        state.operation = Some(Operation::Building(ObjectId(9)));
        assert_eq!(state.reserved_tier(), 2, "an expansion reserves nothing more");
        state.operation = Some(Operation::Upgrading {
            progress: Progress::new(480),
            to: 3,
        });
        assert_eq!((state.tier, state.reserved_tier()), (2, 3));
    }

    /// Saves: a Tunnel's operation is in its file while it has one, and a file without one loads with none, as the
    /// earlier test's file shows.
    #[test]
    fn a_tunnels_operation_is_saved() {
        let mut t = tunnel(600.0);
        if let Some(state) = &mut t.tunnel {
            state.operation = Some(Operation::Building(ObjectId(9)));
        }
        let json = serde_json::to_value(&t).unwrap();
        assert_eq!(
            json["tunnel"],
            serde_json::json!({ "tier": 1, "operation": { "Building": 9 } })
        );
        assert_eq!(serde_json::from_value::<Object>(json).unwrap(), t);
        // An upgrade with its progress and its tier.
        if let Some(state) = &mut t.tunnel {
            state.operation = Some(Operation::Upgrading {
                progress: Progress { elapsed: 5, total: 480 },
                to: 2,
            });
        }
        let json = serde_json::to_value(&t).unwrap();
        assert_eq!(
            json["tunnel"]["operation"],
            serde_json::json!({ "Upgrading": { "progress": { "progress": 5, "total": 480 }, "to": 2 } })
        );
        assert_eq!(serde_json::from_value::<Object>(json).unwrap(), t);
    }

    /// The rally point (`TunnelState::rally`): a Tunnel without one hashes and saves as before it could have one, its
    /// file with no `rally` key, and such a file loads with none; one with one hashes apart, by its rally point, and
    /// saves it.
    #[test]
    fn the_rally_point_is_hashed_and_saved_only_while_set() {
        let hash = |state: &TunnelState| {
            let mut h = StateHasher::new();
            state.hash(&mut h);
            h.finish()
        };
        let none = TunnelState::at(1);
        let with = |rally| TunnelState {
            rally: Some(rally),
            ..TunnelState::at(1)
        };
        let at = glam::Vec2::new(500.0, 300.0);
        let (point, object) = (with(Rally::Point(at)), with(Rally::Object { id: ObjectId(7), at }));
        assert_ne!(hash(&point), hash(&none));
        assert_ne!(hash(&point), hash(&with(Rally::Point(at + glam::Vec2::X))));
        assert_ne!(hash(&object), hash(&point));
        // Cleared, it hashes as one never set.
        assert_eq!(
            hash(&TunnelState {
                rally: None,
                ..point.clone()
            }),
            hash(&none)
        );
        // A file written before the rally point existed (no `rally` key) loads with none, and none saves so.
        let loaded = serde_json::from_value::<TunnelState>(serde_json::json!({ "tier": 1 })).unwrap();
        assert_eq!(loaded, none);
        assert_eq!(serde_json::to_value(&none).unwrap(), serde_json::json!({ "tier": 1 }));
        for state in [point, object] {
            let json = serde_json::to_value(&state).unwrap();
            assert!(json.get("rally").is_some(), "{json}");
            assert_eq!(serde_json::from_value::<TunnelState>(json).unwrap(), state);
        }
    }
}
