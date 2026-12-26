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
use crate::player::{Banks, Faction};
use crate::ruleset::rules;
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

    /// What a purchase priced at it charges: itself, or while the rules charge the refined resources as Space Crystals
    /// (`ColonistsRules::refined_as_crystals`; `factions/colonists/overview.md > ColonistResources`),
    /// [`Price::folded`]. Every price is paid, checked, refunded and shown as charged; the defs keep the designed
    /// prices.
    #[must_use]
    pub fn charged(self) -> Price {
        if rules().factions.colonists.refined_as_crystals {
            self.folded()
        } else {
            self
        }
    }

    /// Its Flux, Alloys and Essence added to its Space Crystals, one for one, and none of them left.
    #[must_use]
    pub fn folded(self) -> Price {
        Price {
            crystals: self.crystals + self.flux + self.alloys + self.essence,
            flux: 0,
            alloys: 0,
            essence: 0,
            ..self
        }
    }

    /// What `purse` lacks of it, bank by bank: 0 where the purse covers the figure. Its Recruits are Unit Control, not
    /// a bank, so none of them is lacking.
    #[must_use]
    pub fn shortfall(self, purse: Banks) -> Price {
        Price {
            crystals: self.crystals.saturating_sub(purse.crystals),
            supplies: self.supplies.saturating_sub(purse.supplies),
            flux: self.flux.saturating_sub(purse.flux),
            alloys: self.alloys.saturating_sub(purse.alloys),
            essence: self.essence.saturating_sub(purse.essence),
            recruits: 0,
        }
    }

    /// Whether `purse` covers it in every bank (no [`Price::shortfall`]): a purchase is paid all or not at all
    /// (`Player::pay`).
    #[must_use]
    pub fn covered_by(self, purse: Banks) -> bool {
        self.shortfall(purse) == Price::default()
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
/// (`BuildPrice::of`); [`tunnel_price`] prices one among others. As charged ([`Price::charged`]).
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
        recipe_of(kind)?.price()
    };
    if def.faction == Some(Faction::Cults) && def.category == Category::Unit {
        price.recruits = ArmyResource::CultsUnitControl.cost_of(kind).max(1);
    }
    Some(price.charged())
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

/// What a technology charges: its Space Crystals, Supplies, Flux, Alloys and Essence (`TechDef::cost`,
/// `TechDef::supplies`, `TechDef::flux`, `TechDef::alloys`, `TechDef::essence`), as charged ([`Price::charged`]).
pub fn tech_price(tech: Tech) -> Price {
    let def = tech.def();
    let price = Price {
        crystals: def.cost,
        supplies: def.supplies,
        flux: def.flux,
        alloys: def.alloys,
        essence: def.essence,
        recruits: 0,
    };
    price.charged()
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
    use crate::sim::Reject;

    /// A multi-resource price against a purse: what each bank lacks, the purse counted down by it, and the refusal,
    /// the first bank short in the order Space Crystals, Supplies, Flux, Alloys, Essence.
    #[test]
    fn a_price_is_covered_only_by_every_bank() {
        let price = Price {
            crystals: 100,
            alloys: 100,
            flux: 100,
            ..Price::default()
        };
        let purse = Banks {
            crystals: 500,
            alloys: 99,
            flux: 40,
            ..Banks::default()
        };
        let short = price.shortfall(purse);
        assert_eq!(
            short,
            Price {
                alloys: 1,
                flux: 60,
                ..Price::default()
            }
        );
        assert!(!price.covered_by(purse));
        assert_eq!(Reject::insufficient(short), Some(Reject::InsufficientFlux));
        let rich = Banks {
            alloys: 100,
            flux: 100,
            ..purse
        };
        assert!(price.covered_by(rich));
        assert_eq!(Reject::insufficient(price.shortfall(rich)), None);
        assert_eq!(
            rich.less(price),
            Banks {
                crystals: 400,
                ..Banks::default()
            }
        );
        // No Space Crystals at all for a price of none, as a Psion's.
        let psion = Price {
            essence: 50,
            flux: 150,
            ..Price::default()
        };
        let refined = Banks {
            essence: 50,
            flux: 150,
            ..Banks::default()
        };
        assert!(psion.covered_by(refined));
        let crystals_only = Banks {
            crystals: 1000,
            ..Banks::default()
        };
        assert_eq!(
            Reject::insufficient(psion.shortfall(crystals_only)),
            Some(Reject::InsufficientFlux)
        );
        // The built-in rules charge the refined resources as as many Space Crystals: the Psion's 200.
        assert!(rules().factions.colonists.refined_as_crystals);
        assert_eq!(psion.charged(), Price::of_crystals(200));
        assert_eq!(psion.folded(), psion.charged());
        let with_supplies = Price {
            supplies: 2,
            alloys: 50,
            ..Price::of_crystals(100)
        };
        assert_eq!(
            with_supplies.folded(),
            Price {
                supplies: 2,
                ..Price::of_crystals(150)
            },
            "Supplies aren't refined"
        );
        // A Recruits figure is Unit Control, never lacking from a bank.
        let recruits = Price {
            recruits: 3,
            ..Price::default()
        };
        assert!(recruits.covered_by(Banks::default()));
    }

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

    /// A Psion's price is what it charges: its 50 Essence and 150 Flux as 200 Space Crystals on the built-in rules
    /// (`ColonistsRules::refined_as_crystals`).
    #[test]
    fn a_psions_price_is_what_it_charges() {
        let p = price(ObjectKind::Psion).unwrap();
        let recipe = recipe_of(ObjectKind::Psion).unwrap();
        assert_eq!((recipe.cost, recipe.essence, recipe.flux), (0, 50, 150));
        assert_eq!(p, Price::of_crystals(200));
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

    /// A unit's Essence is its recipe's (the Shield Battery's), charged as Space Crystals on the built-in rules, and a
    /// price without any is written and read as one without the figure: files saved without it load at 0.
    #[test]
    fn a_price_carries_its_essence_and_files_without_it_load() {
        let battery = price(ObjectKind::ShieldBattery).unwrap();
        let recipe = recipe_of(ObjectKind::ShieldBattery).unwrap();
        assert!(recipe.essence > 0);
        assert_eq!(battery, recipe.price().folded());
        let json = serde_json::to_string(&recipe.price()).unwrap();
        assert!(json.contains(r#""essence":100"#), "{json}");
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
