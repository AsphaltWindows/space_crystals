//! What a kind costs to make: the one lookup behind a repairer's terms and the Arena's running totals
//! (`core/arena.md > Setup > Running cost totals`).
//!
//! A kind is made by a producer's recipe, a constructor's `Constructs` entry or the Beacon's Warp In entry
//! ([`recipe_of`]), by a worker's site (`SiteDef::price`) or by a Tunnel's expansion (`ExpansionDef::cost`).
//! [`price`] reads those into a [`Price`]; a Cults unit's Recruits are its Unit Control cost, at least one, as
//! queuing one reserves them (`QueueEntry::reserved`).

use serde::{Deserialize, Serialize};

use crate::augmentation::{AugmentOrder, Augmentation};
use crate::construction::site::BuildPrice;
use crate::defs::{Category, ObjectKind, Recipe, Resource, SitePrice, Tech};
use crate::economy::ArmyResource;
use crate::player::Faction;
use crate::tunnel;

/// A price in each of the things a kind or a research can cost, each its own figure.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Price {
    /// Space Crystals.
    pub crystals: u32,
    /// Supplies.
    pub supplies: u32,
    /// Flux (`factions/colonists/overview.md > Flux`).
    pub flux: u32,
    /// Alloys (`factions/colonists/overview.md > ColonistResources > Alloys`).
    pub alloys: u32,
    /// Essence (`factions/colonists/overview.md > Essence`). Optional in files (0) and left out of them while 0, so
    /// that the files saved without it still load and the ones without any are written as they were.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub essence: u32,
    /// Recruits (`factions/cults/economy.md`): a Cults unit's Unit Control cost, at least one.
    pub recruits: u32,
}

impl Price {
    /// The sum of two prices, figure by figure.
    #[must_use]
    pub fn plus(self, other: Price) -> Price {
        Price {
            crystals: self.crystals + other.crystals,
            supplies: self.supplies + other.supplies,
            flux: self.flux + other.flux,
            alloys: self.alloys + other.alloys,
            essence: self.essence + other.essence,
            recruits: self.recruits + other.recruits,
        }
    }

    /// A price of `crystals` Space Crystals alone.
    #[must_use]
    pub const fn of_crystals(crystals: u32) -> Price {
        Price {
            crystals,
            supplies: 0,
            flux: 0,
            alloys: 0,
            essence: 0,
            recruits: 0,
        }
    }

    /// A price of `supplies` Supplies alone.
    #[must_use]
    pub const fn of_supplies(supplies: u32) -> Price {
        Price {
            supplies,
            ..Price::of_crystals(0)
        }
    }
}

/// The first entry that makes a `kind`, in the registry's order of the types whose lists have one: a producer's
/// recipe, a constructor's `Constructs` entry, or a Beacon's Warp In entry. **Placeholder (not in the design: a kind
/// two types make at different prices)**: the first type's, there being none so far.
pub fn recipe_of(kind: ObjectKind) -> Option<&'static Recipe> {
    (ObjectKind::ALL.iter())
        .filter_map(|maker| maker.def().structure.as_ref())
        .find_map(|s| {
            let produced = s.production.as_ref().map_or(&[][..], |production| production.recipes);
            (produced.iter().chain(s.constructs).chain(s.warp_in)).find(|recipe| recipe.kind == kind)
        })
}

/// What one object of `kind` costs to make: its site's price (`SiteDef::price`), its expansion's cost
/// (`ExpansionDef::cost`) or the first entry that makes it ([`recipe_of`]), and for a Cults unit its Recruits. `None`
/// for a kind nothing makes. A Tunnel's site price, Supplies per Tunnel owned, is priced as the first one: no Supplies
/// (`BuildPrice::of`); [`tunnel_price`] prices one among others.
pub fn price(kind: ObjectKind) -> Option<Price> {
    let def = kind.def();
    let structure = def.structure.as_ref();
    let mut price = if let Some(site) = structure.and_then(|s| s.site) {
        match site.price {
            SitePrice::SuppliesPerOwned => Price::default(),
            SitePrice::Crystals(crystals) => Price {
                crystals,
                ..Price::default()
            },
        }
    } else if let Some(expansion) = structure.and_then(|s| s.expansion) {
        Price {
            crystals: expansion.cost,
            ..Price::default()
        }
    } else {
        let recipe = recipe_of(kind)?;
        Price {
            crystals: recipe.cost,
            supplies: recipe.supplies,
            flux: recipe.flux,
            alloys: recipe.alloys,
            essence: recipe.essence,
            recruits: 0,
        }
    };
    if def.faction == Some(Faction::Cults) && def.category == Category::Unit {
        price.recruits = ArmyResource::CultsUnitControl.cost_of(kind).max(1);
    }
    Some(price)
}

/// What a Tunnel of `kind` at tier `tier` costs as a game builds and upgrades it, `earlier` being the tiers of its
/// owner's Tunnels of the kind built before it (`factions/syndicate/tunnels.md > Cost Scaling`): its construction with
/// those owned (`BuildPrice::of`, the first one free), and the upgrade to each tier above the base with those at that
/// tier or above counted (`UpgradeDef::price`, as `Sim::upgrade_price` counts the others). `None` for a kind without a
/// tier table or a site.
pub fn tunnel_price(kind: ObjectKind, tier: u8, earlier: &[u8]) -> Option<Price> {
    let tiers = tunnel::def_of(kind)?;
    let site = kind.def().structure.as_ref()?.site?;
    let built = BuildPrice::of(site.price, u32::try_from(earlier.len()).unwrap_or(u32::MAX));
    let mut price = match built.resource {
        Resource::Crystals => Price {
            crystals: built.amount,
            ..Price::default()
        },
        Resource::Supplies => Price {
            supplies: built.amount,
            ..Price::default()
        },
    };
    for to in (tunnel::BASE_TIER + 1)..=tier {
        if let Some(upgrade) = tiers.tier(to).and_then(|row| row.upgrade) {
            let others = earlier.iter().filter(|&&at| at >= to).count();
            price.supplies = price.supplies.saturating_add(upgrade.price(others));
        }
    }
    Some(price)
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// What a technology costs: its Space Crystals and Supplies (`TechDef::cost`, `TechDef::supplies`).
pub fn tech_price(tech: Tech) -> Price {
    let def = tech.def();
    Price {
        crystals: def.cost,
        supplies: def.supplies,
        ..Price::default()
    }
}

/// What the Altar charges for a unit's `augmentation`: the order that gives it (`ProductionDef::augment_recipe`),
/// nothing for a Plain unit.
pub fn augmentation_price(augmentation: Augmentation) -> Price {
    let order = match (augmentation.constitution, augmentation.metabolism) {
        (false, false) => return Price::default(),
        (true, false) => AugmentOrder::EnhancedConstitution,
        (false, true) => AugmentOrder::ImprovedMetabolism,
        (true, true) => AugmentOrder::Both,
    };
    let recipe = ObjectKind::Altar
        .def()
        .structure
        .as_ref()
        .and_then(|s| s.production.as_ref())
        .and_then(|production| production.augment_recipe(order));
    Price {
        crystals: recipe.map_or(0, |recipe| recipe.cost),
        ..Price::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_costs_its_producers_recipe() {
        let recipe = recipe_of(ObjectKind::Peacekeeper).expect("a producer makes it");
        let p = price(ObjectKind::Peacekeeper).unwrap();
        assert_eq!(
            (p.crystals, p.supplies, p.flux, p.recruits),
            (recipe.cost, recipe.supplies, 0, 0)
        );
        assert!(p.crystals > 0);
    }

    #[test]
    fn a_psions_flux_is_its_own_figure() {
        let p = price(ObjectKind::Psion).unwrap();
        assert!(p.flux > 0);
        assert_eq!(p.recruits, 0);
    }

    #[test]
    fn a_cults_unit_costs_a_recruit() {
        let p = price(ObjectKind::Disciple).unwrap();
        assert!(p.recruits >= 1);
    }

    #[test]
    fn a_structure_costs_its_site_or_constructor() {
        let p = price(ObjectKind::Altar).unwrap();
        assert!(p.crystals > 0);
        assert_eq!(p.recruits, 0);
    }

    #[test]
    fn an_expansion_costs_its_cost() {
        let (kind, cost) = ObjectKind::ALL
            .iter()
            .find_map(|k| k.def().structure.as_ref()?.expansion.map(|e| (*k, e.cost)))
            .expect("some expansion exists");
        assert_eq!(price(kind).unwrap().crystals, cost);
    }

    #[test]
    fn a_kind_nothing_makes_has_no_price() {
        let unmade = ObjectKind::ALL.iter().find(|k| price(**k).is_none());
        assert!(unmade.is_some(), "some kind (a resource node, a neutral) has no maker");
    }

    /// A unit's Essence is its recipe's (the Shield Battery's), and a price without any is written and read as one
    /// without the figure: files saved without it load at 0.
    #[test]
    fn a_price_carries_its_essence_and_files_without_it_load() {
        let battery = price(ObjectKind::ShieldBattery).unwrap();
        let recipe = recipe_of(ObjectKind::ShieldBattery).unwrap();
        assert_eq!((battery.crystals, battery.essence), (recipe.cost, recipe.essence));
        assert!(battery.essence > 0);
        let json = serde_json::to_string(&Price::of_crystals(5)).unwrap();
        assert!(!json.contains("essence"), "{json}");
        let read: Price =
            serde_json::from_str(r#"{"crystals":5,"supplies":0,"flux":0,"alloys":0,"recruits":0}"#).unwrap();
        assert_eq!(read, Price::of_crystals(5));
        let back: Price = serde_json::from_str(&serde_json::to_string(&battery).unwrap()).unwrap();
        assert_eq!(back, battery);
    }

    #[test]
    fn augmentations_are_priced_by_their_order() {
        assert_eq!(augmentation_price(Augmentation::NONE), Price::default());
        let both = Augmentation {
            constitution: true,
            metabolism: true,
        };
        assert!(augmentation_price(both).crystals > 0);
    }
}
