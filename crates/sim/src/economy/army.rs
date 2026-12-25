//! Army caps: what a player's army may take up, by faction. Derived from the objects, never stored, like power: a unit
//! takes its cost for as long as it is in the game, and a building provides capacity from the tick it is created until
//! the tick it is removed.
//!
//! - **GDO: Unit Control** (`factions/gdo/overview.md > GDOResources > Unit Control`): a hard cap of 200, always
//!   available.
//! - **Colonists: Beacon Capacity** (`factions/colonists/overview.md > ColonistResources > Beacon Capacity`): each
//!   Beacon provides Beacon Capacity, capped at 200 in total. Every Colonists building provides 5
//!   (`factions/colonists/economy.md > Warp In > Beacon Capacity Retention`), so what is available is min(200, 5 × the
//!   player's Colonists structures), a Beacon under deployment left out: its 5 comes with completion, while the Drone
//!   it was costs nothing from the deployment's first frame on, being a Beacon.
//! - **Syndicate: Tunnel Space** (`factions/syndicate/overview.md > SyndicateResources > Tunnel Space`,
//!   `factions/syndicate/tunnel_area_and_space.md > Tunnel Space`): what is available is min(200, ⌊the unused
//!   tunnel-region cells of the player's Tunnels / 4⌋), derived from the Tunnels and the expansions where they stand
//!   (`tunnel_space.rs`).
//! - **The Cults: Unit Control** (`factions/cults/overview.md > CultsResources > Unit Control`; `cults.rs`): provided
//!   by the Recruitment Halls, with no hard cap; what is available is the sum of the completed Halls' capacities,
//!   rounded down, and what is used is the Halls' usage plus the orphaned points, by the units' lineages
//!   (`factions/cults/structures/recruitment_hall.md > Cults Unit Control HUD Display`; `crate::recruitment`). It
//!   counts the units held off the map as the others do.
//!
//! **A unit costs only in its own faction's resource** ([`ArmyResource::cost_of`]; the Director's decision): another
//! faction's unit, which only a debug or a Custom game can give a player, takes none of it. So a Cults unit of a GDO
//! player's takes none of their Unit Control, nor a GDO unit of a Cults player's any of theirs.
//!
//! **Used** is what the player's units cost, plus their producers' units in production. A unit takes its cost from the
//! tick its producer begins progress on it (`Production::in_production`) for as long as it lives; a unit only queued
//! takes none, nor does one waiting at 0% for room. The Cults' Unit Control reserves nothing at production starts
//! ([`ArmyResource::reserves`]): a Hall counts its own Recruit in production in its LocalUnitControlUsage, from the
//! start of its production, and every other Cults unit counts the Recruits it was made of, which counted as they were.
//!
//! **The vehicle deploys** (`crate::vehicle_deploy`; `factions/gdo/units/prospector.md > Deploy into Outpost
//! (ability)`): a unit takes the cost of the type it becomes from its deploy's first frame
//! (`vehicle_deploy::frames_started`), past its braking and its turn; the deploy can't be cancelled, so nothing takes
//! it back. So a Prospector's cost is released as its frames start, an Outpost costing nothing; the Artillery Rig's,
//! the Laser Battery's and the Subterranean Transport's two types cost the same. The frame is taken in the step
//! before phase 5a, ahead of the economy phase, so a production waiting for the room it releases starts in that tick.
//! A unit killed undeployed releases its cost as it leaves the game, as every unit does.
//!
//! **The check** is made when production starts, not when a unit is queued: the unit at the front of a queue starts
//! only while `available − used ≥ cost` ([`ArmyCap::fits`]); else its producer waits with it at 0% and starts when
//! there is room (`sim/producers/step.rs`, `Production::blocked`). A unit whose cost is 0 always starts, even over
//! capacity. The client names the faction's resource in the wait's line and feedback ([`ArmyResource::name`]). The
//! Cults' Unit Control is never checked: it is for display only, each Hall producing by its own usage and capacity.
//!
//! **Over capacity**: when a Colonists building is lost, or a Beacon's deployment is cancelled, more can be used than
//! is available. That is allowed: nothing is killed or removed, a unit in production finishes, and the
//! units after it wait until there is room again. Being derived, the cap needs no rule of its own for it; the client
//! shows it in red. Tunnel Space alike, when an expansion takes up tunnel-region.
//!
//! **The objects** [`cap`] counts are those it is given: `Sim::army_cap` gives the map's. The units inside the Tunnel
//! Network and an Agent inside its site are alive and use Tunnel Space: the tunnel store's units are chained into that
//! iterator.

mod cults;
mod tunnel_space;

use serde::{Deserialize, Serialize};

use self::tunnel_space::TunnelSpace;
// The caps are the factions' own rules, with their defs (`defs/<faction>.rs`).
use crate::defs::{Category, ObjectKind};
use crate::ids::PlayerId;
use crate::map::Map;
use crate::object::Object;
use crate::player::Faction;
use crate::production::Production;

/// The resource that caps a faction's army.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmyResource {
    /// The GDO's: `factions/gdo/overview.md > GDOResources > Unit Control`.
    UnitControl,
    /// The Colonists': `factions/colonists/overview.md > ColonistResources > Beacon Capacity`.
    BeaconCapacity,
    /// The Syndicate's: `factions/syndicate/overview.md > SyndicateResources > Tunnel Space`.
    TunnelSpace,
    /// The Cults': `factions/cults/overview.md > CultsResources > Unit Control`, which the Recruitment
    /// Halls provide (`cults.rs`).
    CultsUnitControl,
}

impl ArmyResource {
    /// `faction`'s: every faction has its own (the Cults').
    pub fn of(faction: Faction) -> ArmyResource {
        match faction {
            Faction::Gdo => ArmyResource::UnitControl,
            Faction::Colonists => ArmyResource::BeaconCapacity,
            Faction::Syndicate => ArmyResource::TunnelSpace,
            Faction::Cults => ArmyResource::CultsUnitControl,
        }
    }

    /// Its name, as the DisplayHuds give it (`factions/gdo/overview.md > DisplayHud`, `factions/colonists/
    /// overview.md > DisplayHud`, `factions/syndicate/overview.md > DisplayHud`, `factions/cults/overview.md >
    /// DisplayHud`): the GDO and the Cults both call theirs "Unit Control".
    pub fn name(self) -> &'static str {
        match self {
            ArmyResource::UnitControl | ArmyResource::CultsUnitControl => "Unit Control",
            ArmyResource::BeaconCapacity => "Beacon Capacity",
            ArmyResource::TunnelSpace => "Tunnel Space",
        }
    }

    /// What a unit of `kind` takes of it: its UnitControlCost, its BeaconCapacityCost
    /// (`factions/colonists/units/drone.md > BeaconCapacityCost`) or its TunnelSpaceCost
    /// (`factions/syndicate/units/agent.md > TunnelSpaceCost`); 0 for a kind without one, and for another faction's
    /// unit (module docs: a unit costs only in its own faction's resource).
    pub fn cost_of(self, kind: ObjectKind) -> u32 {
        let def = kind.def();
        if def.faction.map(ArmyResource::of) != Some(self) {
            return 0;
        }
        let unit = def.unit.as_ref();
        let cost = match self {
            ArmyResource::UnitControl | ArmyResource::CultsUnitControl => unit.and_then(|u| u.unit_control_cost),
            ArmyResource::BeaconCapacity => unit.and_then(|u| u.beacon_capacity_cost),
            ArmyResource::TunnelSpace => unit.and_then(|u| u.tunnel_space_cost),
        };
        cost.unwrap_or(0)
    }

    /// Whether a unit takes its cost from the start of its production, and its start waits for room: the GDO's, the
    /// Colonists' and the Syndicate's. Not the Cults' Unit Control, whose Halls count their Recruits in production
    /// themselves and which makes no production wait.
    pub fn reserves(self) -> bool {
        self != ArmyResource::CultsUnitControl
    }

    /// What `o` takes up of it for its owner: a unit its cost, and a producer its unit in production's if the resource
    /// [`reserves`](ArmyResource::reserves) (module docs). Never a producer that holds units (`sim/producers/pool.rs`):
    /// it trains its units of the units inside, which count already. A unit whose vehicle deploy has taken its first
    /// frame takes the cost of the type it becomes (module docs: the vehicle deploys).
    fn taken_by(self, o: &Object) -> u32 {
        let deployed = crate::vehicle_deploy::under_way(o).filter(|_| crate::vehicle_deploy::frames_started(o));
        let kind = deployed.map_or(o.kind, |(into, _)| into);
        let in_production = o
            .production
            .as_ref()
            .and_then(Production::in_production)
            .filter(|_| self.reserves() && crate::holding::holds(o).is_none())
            .map_or(0, |kind| self.cost_of(kind));
        self.cost_of(kind).saturating_add(in_production)
    }
}

/// A player's army cap (`Sim::army_cap`): how much of their faction's [`ArmyResource`] their army uses, and how much
/// is available to it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ArmyCap {
    pub resource: ArmyResource,
    /// What the player's units and their producers' units in production take up. It may exceed `available` when
    /// Colonists buildings are lost or a deployment is cancelled.
    pub used: u32,
    /// `GdoRules::unit_control_cap` for Unit Control; min(`ColonistsRules::beacon_capacity_cap`,
    /// `ColonistsRules::beacon_capacity_per_building` × the player's Colonists structures) for Beacon Capacity;
    /// min(`SyndicateRules::tunnel_space_cap`, ⌊the unused tunnel-region cells of the player's Tunnels /
    /// `SyndicateRules::cells_per_tunnel_space`⌋) for Tunnel Space; the
    /// sum of the player's completed Halls' capacities, rounded down, for the Cults' Unit Control (`cults.rs`).
    pub available: u32,
}

impl ArmyCap {
    /// Whether one more unit that costs `cost` fits, `cost == 0 || available − used ≥ cost`: the start check (the unit
    /// needs room, `factions/colonists/overview.md > Beacon
    /// Capacity > Reserved when production starts`; the GDO's Unit Control alike), where a unit without a cost always
    /// fits, even over the cap, for every faction's cap. Today's units all cost something in their own faction's
    /// resource, so only another faction's unit, in a debug or a Custom game, costs 0 ([`ArmyResource::cost_of`]).
    /// Never asked of the Cults' Unit Control, which no production waits for ([`ArmyResource::reserves`]).
    pub fn fits(&self, cost: u32) -> bool {
        cost == 0 || self.used.saturating_add(cost) <= self.available
    }
}

/// The army cap of `player`, whose faction is `faction`, among `objects` (module docs: the map's, and the units held
/// out of it), on `map`. Tunnel Space looks at every object, as a neutral expansion takes up tunnel-region
/// (`tunnel_space.rs`), and so does the Cults' Unit Control, every Hall claiming tiles and every unit's lineage naming
/// its Halls (`cults.rs`); the other figures only at `player`'s.
pub(crate) fn cap<'a>(
    objects: impl IntoIterator<Item = &'a Object>,
    map: &Map,
    player: PlayerId,
    faction: Faction,
) -> ArmyCap {
    let resource = ArmyResource::of(faction);
    if resource == ArmyResource::CultsUnitControl {
        return cults::cap(objects, map, player);
    }
    let (mut used, mut providers) = (0u32, 0u32);
    let mut space = TunnelSpace::default();
    for o in objects {
        if resource == ArmyResource::TunnelSpace {
            space.see(o, player);
        }
        if o.owner != Some(player) {
            continue;
        }
        used = used.saturating_add(resource.taken_by(o));
        providers = providers.saturating_add(u32::from(provides_capacity(o)));
    }
    let available = match resource {
        ArmyResource::UnitControl => crate::ruleset::rules().factions.gdo.unit_control_cap,
        ArmyResource::BeaconCapacity => providers
            .saturating_mul(crate::ruleset::rules().factions.colonists.beacon_capacity_per_building)
            .min(crate::ruleset::rules().factions.colonists.beacon_capacity_cap),
        ArmyResource::TunnelSpace => space.available(),
        // Returned above.
        ArmyResource::CultsUnitControl => 0,
    };
    ArmyCap {
        resource,
        used,
        available,
    }
}

/// The GDO's Unit Control `player` uses among `objects` (`Sim::unit_control`): the UnitControlCost of their GDO units
/// and of their producers' GDO units in production. Another faction's unit costs none of it
/// (module docs).
pub(crate) fn unit_control_used<'a>(objects: impl IntoIterator<Item = &'a Object>, player: PlayerId) -> u32 {
    objects
        .into_iter()
        .filter(|o| o.owner == Some(player))
        .map(|o| ArmyResource::UnitControl.taken_by(o))
        .fold(0, u32::saturating_add)
}

/// Whether `o` provides Beacon Capacity to its owner: a Colonists structure (`factions/colonists/economy.md > Warp In >
/// Beacon Capacity Retention`), complete or warping in, but for a Beacon under deployment ([`Object::is_deploying`]):
/// a Beacon from its first frame, whose 5 arrives only on completion.
fn provides_capacity(o: &Object) -> bool {
    let def = o.kind.def();
    def.category == Category::Structure && def.faction == Some(Faction::Colonists) && !o.is_deploying()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_caps_and_the_costs_follow_the_design() {
        assert_eq!(crate::defs::FactionRules::BUILTIN.gdo.unit_control_cap, 200);
        // `factions/colonists/overview.md > ColonistResources > Beacon Capacity`; `factions/colonists/economy.md >
        // Beacon > BeaconCapacity provided - 5`.
        let colonists = crate::defs::FactionRules::BUILTIN.colonists;
        assert_eq!(
            (colonists.beacon_capacity_cap, colonists.beacon_capacity_per_building),
            (200, 5)
        );
        // `factions/gdo/units/peacekeeper.md > UnitControlCost - 1`; the Syndicate's Guard has none.
        let cost = |kind: ObjectKind| kind.def().unit.as_ref().and_then(|u| u.unit_control_cost);
        assert_eq!(
            (cost(ObjectKind::Peacekeeper), cost(ObjectKind::Guard)),
            (Some(1), None)
        );
        // `factions/colonists/units/README.md`: the Drone's BeaconCapacityCost is 1, the Legionnaires' 2.
        let (uc, bc, ts, cu) = (
            ArmyResource::UnitControl,
            ArmyResource::BeaconCapacity,
            ArmyResource::TunnelSpace,
            ArmyResource::CultsUnitControl,
        );
        let costs = |resource: ArmyResource| {
            [
                ObjectKind::Peacekeeper,
                ObjectKind::Drone,
                ObjectKind::SabreLegionnaire,
                ObjectKind::Guard,
                ObjectKind::Agent,
                ObjectKind::Recruit,
            ]
            .map(|kind| resource.cost_of(kind))
        };
        // The Peacekeeper and the Recruit both have a UnitControlCost of 1, each in its own faction's resource alone
        // (module docs).
        assert_eq!(costs(uc), [1, 0, 0, 0, 0, 0]);
        assert_eq!(costs(bc), [0, 1, 2, 0, 0, 0]);
        // `factions/syndicate/units/guard.md` and `factions/syndicate/units/agent.md > TunnelSpaceCost - 1`.
        assert_eq!(costs(ts), [0, 0, 0, 1, 1, 0]);
        // `factions/cults/overview.md > CultsResources > Unit Control`.
        assert_eq!(costs(cu), [0, 0, 0, 0, 0, 1]);
        assert_eq!(cu.cost_of(ObjectKind::RecruitmentHall), 0);
        assert_eq!(bc.cost_of(ObjectKind::RoboPortal), 0, "a structure costs nothing");
        assert_eq!(ts.cost_of(ObjectKind::Hideout), 0);
        // `factions/syndicate/tunnel_area_and_space.md > Tunnel Space`.
        let syndicate = crate::defs::FactionRules::BUILTIN.syndicate;
        assert_eq!((syndicate.tunnel_space_cap, syndicate.cells_per_tunnel_space), (200, 4));
    }

    /// Each faction has its own cap, named as its DisplayHud names it: the GDO's and the Cults' are both Unit Control
    /// (`factions/cults/overview.md > DisplayHud`), and only the Cults' reserves nothing.
    #[test]
    fn each_faction_has_its_own_cap() {
        let resources = Faction::ALL.iter().map(|&f| ArmyResource::of(f));
        let names: Vec<(&str, bool)> = resources.map(|r| (r.name(), r.reserves())).collect();
        assert_eq!(
            names,
            [
                ("Unit Control", true),
                ("Tunnel Space", true),
                ("Unit Control", false),
                ("Beacon Capacity", true)
            ]
        );
    }

    /// The Director's decision (module docs): a unit costs only in its own faction's resource, both ways. A GDO
    /// player's Recruit takes none of their Unit Control, and a Cults player's Peacekeeper none of theirs, though both
    /// have a UnitControlCost; each player's own unit takes its 1.
    #[test]
    fn another_factions_unit_costs_nothing_in_either_direction() {
        use crate::ids::PlayerId;
        use crate::scenario::SpawnAt;
        use crate::sim::Sim;
        use crate::testing::ScenarioBuilder;
        use crate::units::TilePos;
        let (gdo, cults) = (PlayerId(1), PlayerId(2));
        let used = |spawns: &[(ObjectKind, PlayerId)]| {
            let mut builder = ScenarioBuilder::new(&vec![".".repeat(16); 16].join("\n"))
                .faction(gdo, Faction::Gdo)
                .faction(cults, Faction::Cults);
            for (i, &(kind, owner)) in (0..).zip(spawns) {
                builder = builder.spawn(kind, Some(owner), SpawnAt::Point(TilePos::new(2 + 2 * i, 2).center()));
            }
            let sim = Sim::new(&builder.build());
            let used = |player| sim.army_cap(player).map(|cap| (cap.resource, cap.used));
            (used(gdo), used(cults))
        };
        let (uc, cu) = (ArmyResource::UnitControl, ArmyResource::CultsUnitControl);
        let foreign = [(ObjectKind::Recruit, gdo), (ObjectKind::Peacekeeper, cults)];
        assert_eq!(used(&foreign), (Some((uc, 0)), Some((cu, 0))));
        let own = [(ObjectKind::Peacekeeper, gdo), (ObjectKind::Recruit, cults)];
        assert_eq!(used(&own), (Some((uc, 1)), Some((cu, 1))));
    }

    /// A unit fits while the used figure stays at most at the available one.
    #[test]
    fn a_unit_fits_up_to_the_cap() {
        let cap = |used| ArmyCap {
            resource: ArmyResource::BeaconCapacity,
            used,
            available: 10,
        };
        assert!(cap(8).fits(2) && !cap(9).fits(2));
        assert!(cap(9).fits(1) && !cap(10).fits(1));
        assert!(!cap(u32::MAX).fits(1), "saturates");
    }

    /// `factions/gdo/overview.md > Unit Control`: a zero-cost unit starts even over the cap: the check is `cost == 0 ||
    /// free >= cost`, for every faction's cap. At the cap and over it, a unit of cost 0 starts and one of cost 1 waits.
    #[test]
    fn a_unit_without_a_cost_fits_even_over_the_cap() {
        for resource in [
            ArmyResource::UnitControl,
            ArmyResource::BeaconCapacity,
            ArmyResource::TunnelSpace,
        ] {
            for (used, available) in [(10, 10), (11, 10), (15, 0), (u32::MAX, 0), (0, 0)] {
                let cap = ArmyCap {
                    resource,
                    used,
                    available,
                };
                assert!(cap.fits(0), "{cap:?}: cost 0 passes");
                assert!(!cap.fits(1), "{cap:?}: cost 1 waits");
            }
        }
    }
}
