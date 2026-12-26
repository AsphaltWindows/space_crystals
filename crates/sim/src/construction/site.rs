//! On-site construction: a structure that a worker builds where it stands, from its first frame the object it will be —
//! the Tunnel an Agent builds. A Tunnel builds its expansions so too (`sim/expansions.rs`): the Hideout it places in
//! its Tunnel Area.
//!
//! - **The state** ([`Construction`], `Object::construction`): its progress, the shared [`Progress`] over its def's
//!   frames (`SiteDef::frames`, a Tunnel's expansion `ExpansionDef::frames`), and its [`Builder`]: the unit held inside
//!   it (`network::Place::Site`), the Tunnel whose operation it is (`tunnel::Operation::Building`), or the group that
//!   builds it from outside, of which nothing is stored (`Builder::Recruits`, the Cults' buildings,
//!   `factions/cults/economy.md > Cults Building Mechanics`; a frame for each builder within reach in each tick,
//!   `sim/sites.rs`). Hashed only while set, and left out of files while `None`, so that the states of games without a
//!   site are as they were.
//! - **HP**: the rule gives the **maximum**, [`Construction::max_hp`], the share it starts at being its builder's def's
//!   (`SiteDef::start_hp`, `ExpansionDef::start_hp`: [`Construction::max_hp_of`]). The current HP follows the maximum
//!   as it rises, so the damage taken stays (`transform::follow_max`, the Warp In's rule).
//! - **Seen** by the other players as the structure it will be, and remembered in the fog as last seen
//!   (`core/vision.md > Explored`): a site at the progress it had then, without who builds it
//!   (`vision::LastKnown::site`, [`max_hp_seen`]).
//! - **Operational** ([`Object::is_operational`]): a site does nothing but cancel, and neither does a building still
//!   transforming. One predicate, for every function that waits for completion: the exits and the Enter target
//!   (`network::is_exit`), the drop-offs (`orders::world`, `Sim::nearest_drop_off`, the gate) and Tunnel Space
//!   (`economy::army`).
//! - **The order, the price and the steps** are the game's: `sim/builds.rs` and `sim/sites.rs`. A price is in its
//!   def's resource ([`BuildPrice`]): Supplies for a Tunnel, Space Crystals for a Cults building.

use serde::{Deserialize, Serialize};

use crate::defs::{ExpansionDef, ObjectKind, Recipe, Resource, SiteDef, SitePrice};
use crate::economy::{Price, Refund};
use crate::hash::{StateHash, StateHasher};
use crate::ids::ObjectId;
use crate::object::Object;
use crate::player::Player;
use crate::progress::Progress;

/// What a worker's Build of a type costs now (`SiteDef::price`, `Sim::build_price`): an amount of one resource,
/// Supplies for a Tunnel (`factions/syndicate/tunnels.md > Cost Scaling > Construction Cost`), Space Crystals for a
/// Cults building. Paid as the order is given, and given back in the same resource. Also a technology's or a unit's
/// price, for a panel to show ([`BuildPrice::crystals_and_supplies`], [`BuildPrice::of_recipe`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BuildPrice {
    pub resource: Resource,
    pub amount: u32,
    /// Supplies a research adds beside its Space Crystals (`TechDef::supplies`), for a panel to show; 0 for every
    /// build, whose price is the one resource. The research gate takes them, not [`pay`].
    ///
    /// [`pay`]: BuildPrice::pay
    pub plus_supplies: u32,
    /// Flux a unit's recipe adds beside its Space Crystals (`Recipe::flux`; `factions/colonists/overview.md > Flux`),
    /// for a panel to show; 0 for every build. The production gate takes it, not [`pay`].
    ///
    /// [`pay`]: BuildPrice::pay
    pub plus_flux: u32,
    /// Alloys a unit's recipe adds beside its Space Crystals (`Recipe::alloys`;
    /// `factions/colonists/overview.md > ColonistResources > Alloys`), for a panel to show; 0 for every build. The
    /// production gate takes it, not [`pay`].
    ///
    /// [`pay`]: BuildPrice::pay
    pub plus_alloys: u32,
    /// Essence a unit's recipe adds beside its Space Crystals (`Recipe::essence`;
    /// `factions/colonists/overview.md > Essence`), for a panel to show; 0 for every build. The production gate takes
    /// it, not [`pay`].
    ///
    /// [`pay`]: BuildPrice::pay
    pub plus_essence: u32,
}

impl BuildPrice {
    /// `amount` Supplies.
    pub const fn supplies(amount: u32) -> Self {
        Self {
            resource: Resource::Supplies,
            amount,
            plus_supplies: 0,
            plus_flux: 0,
            plus_alloys: 0,
            plus_essence: 0,
        }
    }

    /// `amount` Space Crystals.
    pub const fn crystals(amount: u32) -> Self {
        Self {
            resource: Resource::Crystals,
            amount,
            plus_supplies: 0,
            plus_flux: 0,
            plus_alloys: 0,
            plus_essence: 0,
        }
    }

    /// `amount` Space Crystals and `supplies` Supplies: a technology's price.
    pub const fn crystals_and_supplies(amount: u32, supplies: u32) -> Self {
        Self {
            resource: Resource::Crystals,
            amount,
            plus_supplies: supplies,
            plus_flux: 0,
            plus_alloys: 0,
            plus_essence: 0,
        }
    }

    /// A unit's, a Warp In's or a stage upgrade's price by its `recipe`: its Space Crystals, Supplies, Flux, Alloys
    /// and Essence as charged (`Recipe::price`, `Price::charged`), which queuing it, starting it or ordering it takes
    /// (`sim/producers.rs`, `sim/transform.rs`, `sim/stage_upgrades.rs`).
    pub fn of_recipe(recipe: &Recipe) -> Self {
        Self::of_price(recipe.price().charged())
    }

    /// A `price` in several resources, its Space Crystals first and the others on top of them: a technology's
    /// (`economy::price::tech_price`) or a recipe's ([`BuildPrice::of_recipe`]). Its Recruits aren't shown.
    pub const fn of_price(price: Price) -> Self {
        Self {
            resource: Resource::Crystals,
            amount: price.crystals,
            plus_supplies: price.supplies,
            plus_flux: price.flux,
            plus_alloys: price.alloys,
            plus_essence: price.essence,
        }
    }

    /// Every resource of it at once: its amount in its resource and the amounts on top of it.
    pub const fn total(self) -> Price {
        let (crystals, supplies) = match self.resource {
            Resource::Crystals => (self.amount, self.plus_supplies),
            Resource::Supplies => (0, self.amount + self.plus_supplies),
        };
        Price {
            crystals,
            supplies,
            flux: self.plus_flux,
            alloys: self.plus_alloys,
            essence: self.plus_essence,
            recruits: 0,
        }
    }

    /// The price by the rule `price`, `owned` being how many structures of the type the player has for it.
    pub fn of(price: SitePrice, owned: u32) -> Self {
        match price {
            SitePrice::SuppliesPerOwned => Self::supplies(owned),
            SitePrice::Crystals(amount) => Self::crystals(amount),
        }
    }

    /// What `player`'s purchases may draw on of its resource (`Player::purse`).
    pub fn banked(self, player: &Player) -> u32 {
        let purse = player.purse();
        match self.resource {
            Resource::Crystals => purse.crystals,
            Resource::Supplies => purse.supplies,
        }
    }

    /// Its amount of its resource, what [`BuildPrice::pay`] takes.
    fn taken(self) -> Price {
        match self.resource {
            Resource::Crystals => Price::of_crystals(self.amount),
            Resource::Supplies => Price::of_supplies(self.amount),
        }
    }

    /// `player` pays it, if the bank holds it, and says whether it did (`Player::pay`: a spend is refused, never
    /// taken below 0; nothing taken in a game whose purchases are free).
    #[must_use]
    pub fn pay(self, player: &mut Player) -> bool {
        player.pay(self.taken())
    }

    /// `player` gets it back (`Player::refund`).
    pub fn refund(self, player: &mut Player) {
        player.refund(self.taken());
    }

    /// What cancelling a site gives back, `self` being the price of the next one once the site has gone
    /// (`Sim::build_price`) and `rule` its type's (`SiteDef::price`): a Tunnel's all of it; a Cults building's 75%,
    /// rounded down (`factions/cults/economy.md > Cancel Construction`; `Refund::Expansion`, an expansion's share).
    pub fn cancelled(self, rule: SitePrice) -> Self {
        let amount = match rule {
            SitePrice::SuppliesPerOwned => self.amount,
            SitePrice::Crystals(_) => Refund::Expansion.of(self.amount),
        };
        Self { amount, ..self }
    }
}

/// A structure under construction on its site (module docs): how far it is, and who builds it.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Construction {
    /// Its frames done, out of its def's [`SiteDef::frames`]: a frame a tick from the tick after the site appears, a new
    /// object (`docs/architecture/tick-pipeline.md > Tick pipeline > Spawn tick`), so that a site started in tick `t` completes at the end
    /// of tick `t + frames`.
    pub progress: Progress,
    pub builder: Builder,
}

/// Who builds a site.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Builder {
    /// A unit held inside the site, off the map (`network::Place::Site`): the Agent of a Tunnel.
    Held(ObjectId),
    /// The Tunnel building the site, an expansion in its Tunnel Area, as its one operation
    /// (`tunnel::Operation::Building`; `factions/syndicate/tunnel_menus.md > Expansions under construction`). It stays
    /// on the map, and its Eject still works.
    Tunnel(ObjectId),
    /// The workers that build it from outside, a group sharing its build. Nothing of them is stored: they are the units
    /// on an Assist of it within reach of its footprint's edge, their walk over, derived each tick
    /// (`crate::spot_work`), and none of them leaves the map.
    Recruits,
}

impl Builder {
    /// The unit that builds, held inside the site; `None` for a Tunnel's expansion and a site built from outside.
    pub fn unit(self) -> Option<ObjectId> {
        match self {
            Builder::Held(unit) => Some(unit),
            Builder::Tunnel(_) | Builder::Recruits => None,
        }
    }

    /// The Tunnel that builds, for its expansion; `None` for a worker's site.
    pub fn tunnel(self) -> Option<ObjectId> {
        match self {
            Builder::Held(_) | Builder::Recruits => None,
            Builder::Tunnel(tunnel) => Some(tunnel),
        }
    }
}

impl Construction {
    /// A site of `def`'s, built by `builder`, with no frame done.
    pub fn new(def: &SiteDef, builder: Builder) -> Self {
        Self {
            progress: Progress::new(def.frames),
            builder,
        }
    }

    /// An expansion of `def`'s that Tunnel `tunnel` builds, with no frame done.
    pub fn expansion(def: &ExpansionDef, tunnel: ObjectId) -> Self {
        Self {
            progress: Progress::new(def.frames),
            builder: Builder::Tunnel(tunnel),
        }
    }

    /// `core/entities.md > ConstructionHP Rule`: the maximum HP of a site of `def`'s whose structure has `full` MaxHP
    /// once built, the progress in whole frames done ([`Progress::ratio`]).
    pub fn max_hp(&self, def: &SiteDef, full: f32) -> f32 {
        self.max_hp_from(def.start_hp, full)
    }

    /// The same for a site of `kind`'s, by its builder's def: a worker's [`SiteDef`], a Tunnel's [`ExpansionDef`].
    /// `None` for a kind its builder doesn't build.
    pub fn max_hp_of(&self, kind: ObjectKind, full: f32) -> Option<f32> {
        let start_hp = match self.builder {
            Builder::Held(_) | Builder::Recruits => site_def(kind)?.start_hp,
            Builder::Tunnel(_) => expansion_def(kind)?.start_hp,
        };
        Some(self.max_hp_from(start_hp, full))
    }

    /// The rule, from the share `start_hp` of `full`.
    fn max_hp_from(&self, start_hp: f32, full: f32) -> f32 {
        rule_max_hp(start_hp, &self.progress, full)
    }
}

/// The ConstructionHP Rule's maximum for a site of `kind`'s seen at `progress`, whose structure has `full` MaxHP once
/// built: what a player who saw it remembers (`vision::LastKnown::max_hp`), not knowing who builds it. Its kind tells
/// the share it starts at: a worker's site's ([`site_def`]) or a Tunnel's expansion's ([`expansion_def`]), no kind
/// being built both ways (a test holds every kind to it). `None` for a kind no one builds on a site.
pub fn max_hp_seen(kind: ObjectKind, progress: &Progress, full: f32) -> Option<f32> {
    let start_hp = match (site_def(kind), expansion_def(kind)) {
        (Some(def), _) => def.start_hp,
        (None, Some(def)) => def.start_hp,
        (None, None) => return None,
    };
    Some(rule_max_hp(start_hp, progress, full))
}

/// The rule's maximum HP, from the share `start_hp` of `full` at `progress`.
fn rule_max_hp(start_hp: f32, progress: &Progress, full: f32) -> f32 {
    full * (start_hp + (1.0 - start_hp) * progress.ratio())
}

/// How a worker builds a structure of `kind` (`StructureDef::site`): `None` for a kind no worker builds.
pub fn site_def(kind: ObjectKind) -> Option<&'static SiteDef> {
    kind.def().structure.as_ref()?.site.as_ref()
}

/// How a Tunnel builds an expansion of `kind` (`StructureDef::expansion`): its Tier Requirement, cost and build time.
/// `None` for a kind no Tunnel builds.
pub fn expansion_def(kind: ObjectKind) -> Option<&'static ExpansionDef> {
    kind.def().structure.as_ref()?.expansion.as_ref()
}

/// Whether a unit of `builder` builds a structure of `kind` on its site: its def lists it (`UnitDef::builds`),
/// and it is a kind that a worker builds ([`site_def`]). The Agent builds the Tunnel.
pub fn builds(builder: ObjectKind, kind: ObjectKind) -> bool {
    let unit = builder.def().unit.as_ref();
    unit.is_some_and(|unit| unit.builds.contains(&kind)) && site_def(kind).is_some()
}

/// Whether a unit of `builder` builds anything on a site.
pub fn builds_any(builder: ObjectKind) -> bool {
    let unit = builder.def().unit.as_ref();
    unit.is_some_and(|unit| unit.builds.iter().any(|&kind| site_def(kind).is_some()))
}

/// Whether units of `kind` share a build (`UnitDef::shares_builds`): the Recruit.
pub fn shares_builds(kind: ObjectKind) -> bool {
    kind.def().unit.as_ref().is_some_and(|unit| unit.shares_builds)
}

/// Whether a unit of `builder` assists the construction of a site of `kind` (`OrderKind::Assist`;
/// `factions/cults/economy.md > Assist Construction Command`): it builds the kind ([`builds`]) with the others, sharing
/// the build ([`shares_builds`]). The Recruit assists every building it constructs.
pub fn assists(builder: ObjectKind, kind: ObjectKind) -> bool {
    shares_builds(builder) && builds(builder, kind)
}

impl Object {
    /// Whether it is a site, a structure under construction (module docs).
    pub fn is_site(&self) -> bool {
        self.construction.is_some()
    }

    /// Whether it is a site its builders build from outside (`Builder::Recruits`): the one target of an Assist
    /// (`OrderKind::Assist`).
    pub fn is_built_from_outside(&self) -> bool {
        self.construction.is_some_and(|site| site.builder == Builder::Recruits)
    }

    /// Whether it does what its type does (module docs): it is neither a site nor transforming into its kind
    /// (`crate::transform`: a building warped in, a Beacon being deployed, whose functions wait for completion). Every
    /// function that waits for completion asks this.
    pub fn is_operational(&self) -> bool {
        !self.is_site() && !self.is_transforming()
    }
}

impl StateHash for Builder {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            Builder::Held(unit) => {
                h.tag(0);
                unit.hash(h);
            }
            Builder::Tunnel(tunnel) => {
                h.tag(1);
                tunnel.hash(h);
            }
            Builder::Recruits => h.tag(2),
        }
    }
}

impl StateHash for Construction {
    fn hash(&self, h: &mut StateHasher) {
        let Construction { progress, builder } = self;
        progress.hash(h);
        builder.hash(h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::RATIO_ONE;

    /// `core/entities.md > ConstructionHP Rule`: a Tunnel site's maximum is 10% of the Tunnel's 600 as it starts, and
    /// grows linearly to the whole over its 960 frames.
    #[test]
    fn the_maximum_grows_from_a_tenth_to_the_whole() {
        let def = site_def(ObjectKind::Tunnel).unwrap();
        let mut site = Construction::new(def, Builder::Held(ObjectId(7)));
        assert_eq!(site.max_hp(def, 600.0), 60.0);
        assert!(!site.progress.step(480 * RATIO_ONE));
        assert!((site.max_hp(def, 600.0) - 330.0).abs() < 1e-3);
        assert!(site.progress.step(480 * RATIO_ONE));
        assert_eq!(site.max_hp(def, 600.0), 600.0);
    }

    /// `factions/syndicate/structures/hideout.md` ("HP - 400") and a Hideout a Tunnel builds has a maximum of 40 as it
    /// starts, 220 halfway and 400 once its 800 frames are done. The builder picks the def: as a worker's site the
    /// Hideout has none.
    #[test]
    fn an_expansion_grows_from_a_tenth_too() {
        let def = expansion_def(ObjectKind::Hideout).unwrap();
        let mut site = Construction::expansion(def, ObjectId(3));
        assert_eq!(site.builder, Builder::Tunnel(ObjectId(3)));
        assert_eq!(site.max_hp_of(ObjectKind::Hideout, 400.0), Some(40.0));
        assert!(!site.progress.step(400 * RATIO_ONE));
        assert!((site.max_hp_of(ObjectKind::Hideout, 400.0).unwrap() - 220.0).abs() < 1e-3);
        assert!(site.progress.step(400 * RATIO_ONE));
        assert_eq!(site.max_hp_of(ObjectKind::Hideout, 400.0), Some(400.0));
        let held = Construction {
            builder: Builder::Held(ObjectId(4)),
            ..site
        };
        assert_eq!(held.max_hp_of(ObjectKind::Hideout, 400.0), None);
        assert_eq!(expansion_def(ObjectKind::Tunnel), None);
        assert_eq!((held.builder.unit(), held.builder.tunnel()), (Some(ObjectId(4)), None));
        assert_eq!((site.builder.unit(), site.builder.tunnel()), (None, Some(ObjectId(3))));
    }

    /// The three builders hash apart, by their tags. A site built from outside starts at its def's share, as a held
    /// builder's does (a Storage's 25 of 250).
    #[test]
    fn the_builders_hash_apart() {
        let hash = |builder: Builder| {
            let mut h = StateHasher::new();
            builder.hash(&mut h);
            h.finish()
        };
        let builders = [
            Builder::Held(ObjectId(5)),
            Builder::Tunnel(ObjectId(5)),
            Builder::Recruits,
        ];
        for (i, a) in builders.iter().enumerate() {
            for b in &builders[i + 1..] {
                assert_ne!(hash(*a), hash(*b), "{a:?} {b:?}");
            }
        }
        let storage = Construction::new(site_def(ObjectKind::Storage).unwrap(), Builder::Recruits);
        assert_eq!(storage.max_hp_of(ObjectKind::Storage, 250.0), Some(25.0));
        assert_eq!((Builder::Recruits.unit(), Builder::Recruits.tunnel()), (None, None));
    }

    /// A record of a site keeps its progress, not who builds it: its maximum takes the share it started at by its kind,
    /// as its builder's def gave it, a Tunnel site's halfway 330 of 600 and a Hideout's 220 of 400. No kind is built
    /// both ways, so its kind tells its builder; none for a kind never built so.
    #[test]
    fn a_record_takes_the_rule_by_its_kind() {
        let halfway = |frames: u32| Progress {
            elapsed: frames / 2 * RATIO_ONE,
            total: frames,
        };
        let tunnel = Construction::new(site_def(ObjectKind::Tunnel).unwrap(), Builder::Held(ObjectId(4)));
        let tunnel = Construction {
            progress: halfway(tunnel.progress.total),
            ..tunnel
        };
        let hideout = Construction::expansion(expansion_def(ObjectKind::Hideout).unwrap(), ObjectId(3));
        let hideout = Construction {
            progress: halfway(hideout.progress.total),
            ..hideout
        };
        for (kind, site, full, max) in [
            (ObjectKind::Tunnel, tunnel, 600.0, 330.0),
            (ObjectKind::Hideout, hideout, 400.0, 220.0),
        ] {
            let seen = max_hp_seen(kind, &site.progress, full).unwrap();
            assert!((seen - max).abs() < 1e-3, "{kind:?}: {seen}");
            assert_eq!(Some(seen), site.max_hp_of(kind, full), "{kind:?}");
        }
        for &kind in ObjectKind::ALL {
            let built = site_def(kind).is_some() || expansion_def(kind).is_some();
            assert!(
                site_def(kind).is_none() || expansion_def(kind).is_none(),
                "{kind:?}: built both ways"
            );
            assert_eq!(max_hp_seen(kind, &halfway(100), 100.0).is_some(), built, "{kind:?}");
        }
    }

    /// The Agent builds the Tunnel, alone; the Recruit the Recruitment Hall, the Storage and the Armory, the Gunworks,
    /// the Grease Pit and the Scrap Hangar, the Garrison, the Altar, the Temple, the Cathedral, the Shrine, the
    /// Airstrip and the Junkyard, every Cults building, a group sharing the build, and assists them; nothing else
    /// builds anything (the Drone deploys).
    #[test]
    fn the_agent_and_the_recruit_build_their_own() {
        let cults = [
            ObjectKind::RecruitmentHall,
            ObjectKind::Storage,
            ObjectKind::Armory,
            ObjectKind::Altar,
            ObjectKind::Temple,
            ObjectKind::Cathedral,
            ObjectKind::Shrine,
            ObjectKind::Garrison,
            ObjectKind::Gunworks,
            ObjectKind::GreasePit,
            ObjectKind::ScrapHangar,
            ObjectKind::Airstrip,
            ObjectKind::Junkyard,
        ];
        for &builder in ObjectKind::ALL {
            for &kind in ObjectKind::ALL {
                let expected = match builder {
                    ObjectKind::Agent => kind == ObjectKind::Tunnel,
                    ObjectKind::Recruit => cults.contains(&kind),
                    ObjectKind::FieldEngineer => [ObjectKind::Bunker, ObjectKind::FirstAidTent].contains(&kind),
                    _ => false,
                };
                assert_eq!(builds(builder, kind), expected, "{builder:?} {kind:?}");
                let assisted = builder == ObjectKind::Recruit && expected;
                assert_eq!(assists(builder, kind), assisted, "{builder:?} {kind:?}");
            }
            let builders = [ObjectKind::Agent, ObjectKind::Recruit, ObjectKind::FieldEngineer];
            assert_eq!(builds_any(builder), builders.contains(&builder), "{builder:?}");
            assert_eq!(shares_builds(builder), builder == ObjectKind::Recruit, "{builder:?}");
        }
    }

    /// A price in its def's resource (`SiteDef::price`): a Tunnel's one Supply for each owned, a Storage's 100 Space
    /// Crystals however many stand. A cancelled site gives back a Tunnel's whole price, a Cults building's 75%, rounded
    /// down (`factions/cults/economy.md > Cancel Construction`).
    #[test]
    fn a_cancelled_crystals_site_gives_back_three_quarters() {
        let (supplies, crystals) = (BuildPrice::supplies, BuildPrice::crystals);
        let (tunnel, storage) = (SitePrice::SuppliesPerOwned, SitePrice::Crystals(100));
        assert_eq!(
            (BuildPrice::of(tunnel, 3), BuildPrice::of(storage, 3)),
            (supplies(3), crystals(100))
        );
        assert_eq!(supplies(3).cancelled(tunnel), supplies(3));
        assert_eq!(crystals(100).cancelled(storage), crystals(75));
        assert_eq!(crystals(1).cancelled(storage), crystals(0));
    }
}
