//! The Arena part of a scenario (`core/arena.md > Setup`): what each side of a test fight starts with, placed by hand
//! on a ground of its own ([`ground`]) rather than on a map. A fight is an ordinary game started from a [`Scenario`]
//! whose `arena` holds an [`ArenaStart`]: the start places no Starting Layout and gives each side its research, its
//! objects (facing, energy, Augmentations and occupants as set) and an empty bank (`Sim::try_new`); validation checks
//! each object and tech against its side (`Scenario::validate`, `ScenarioProblem::ArenaObject` and its siblings).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::Scenario;
use super::mapdef::{BuildingOrientation, MapDef, MapType, Slot, SpawnAt};
use super::setup::{DEFAULT_SEED, GameSetup, PlayerSetup};
use crate::augmentation::Augmentation;
use crate::defs::{Category, ObjectKind, Tech};
use crate::economy::price::{Price, augmentation_price, price, tech_price, tunnel_price};
use crate::map::Map;
use crate::object::Rotation;
use crate::player::Faction;
use crate::sim::SimConfig;
use crate::symmetry::Symmetry;
use crate::units::TilePos;

/// The side of the ground [`ground`] makes, in tiles: a size the design leaves to the implementation
/// (`core/arena.md > Setup`, No map).
pub const GROUND_SIDE: u32 = 64;

/// What each side of a fight starts with (`core/arena.md > Setup`). Side `n` is player `n`'s, entry `n - 1` of the
/// setup's players, who takes the map slot the setup gives it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArenaStart {
    pub sides: Vec<ArenaSide>,
}

/// One side of a fight: its faction, its research and the objects placed for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArenaSide {
    /// The faction of its player (`Scenario::arena` gives the player this one).
    pub faction: Faction,
    /// `core/arena.md > Setup`, Research per side: the technologies it has completed from the start, each with the
    /// technology it requires (`TechDef::requires`: a level line's lower levels).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub techs: BTreeSet<Tech>,
    /// `core/arena.md > Setup`, Placement by hand: its units and structures, created in this order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub objects: Vec<ArenaObject>,
}

impl ArenaSide {
    /// A side of `faction` with no research and nothing placed.
    pub fn new(faction: Faction) -> Self {
        Self {
            faction,
            techs: BTreeSet::new(),
            objects: Vec::new(),
        }
    }

    /// The running cost totals of the side (`core/arena.md > Setup > Running cost totals`). Its Tunnels are priced as
    /// building them in a game would, in the setup's order ([`tunnel_price`], each with the Tunnels of its kind before
    /// it owned), the construction scale and each tier's upgrade up to the placed one
    /// (`core/arena.md > Setup > Running cost totals`; `factions/syndicate/tunnels.md > Cost Scaling`).
    pub fn totals(&self) -> ArenaTotals {
        let priced = |kind: ObjectKind, augmentation: Augmentation| {
            price(kind).unwrap_or_default().plus(augmentation_price(augmentation))
        };
        let army = (self.objects.iter().enumerate()).fold(Price::default(), |sum, (n, object)| {
            let own = match object.tunnel_tier() {
                Some(tier) => {
                    let earlier = (self.objects[..n].iter()).filter(|o| o.kind == object.kind);
                    let earlier: Vec<u8> = earlier.filter_map(ArenaObject::tunnel_tier).collect();
                    let tunnel = tunnel_price(object.kind, tier, &earlier).unwrap_or_default();
                    tunnel.plus(augmentation_price(object.augmentation))
                }
                None => priced(object.kind, object.augmentation),
            };
            let held = (object.occupants.iter()).fold(Price::default(), |held, occupant| {
                held.plus(priced(occupant.kind, occupant.augmentation))
            });
            sum.plus(own).plus(held)
        });
        let research = (self.techs.iter()).fold(Price::default(), |sum, tech| sum.plus(tech_price(*tech)));
        ArenaTotals { army, research }
    }

    /// The tiers of the Tunnels placed for the side ([`ArenaObject::tunnel_tier`]), in their order.
    pub fn tunnel_tiers(&self) -> impl Iterator<Item = u8> + '_ {
        self.objects.iter().filter_map(ArenaObject::tunnel_tier)
    }

    /// Whether a unit of `kind` may start in the side's Network (`core/arena.md > Setup`, What can be placed): a Tunnel
    /// placed for the side lets it through at its tier (`factions/syndicate/tunnels.md > Transit Tier Requirements`),
    /// as the sim checks it (`network::admits`). Not a kind that isn't a unit.
    pub fn network_admits(&self, kind: ObjectKind) -> bool {
        let Some(unit) = kind.def().unit.as_ref() else {
            return false;
        };
        self.objects.iter().any(|o| {
            let row = o
                .tunnel_tier()
                .and_then(|tier| crate::tunnel::def_of(o.kind)?.tier(tier));
            row.is_some_and(|row| row.admits(unit.base))
        })
    }
}

/// What a side's army and its research cost, each in its own figures (`ArenaSide::totals`): the research is never
/// added into the army.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct ArenaTotals {
    /// The objects placed, their occupants, and each unit's Augmentations.
    pub army: Price,
    /// The technologies selected, the Temple's augmentation levels among them.
    pub research: Price,
}

/// An object placed for a side: a unit or a structure, created complete and in operation, as a map's pre-placed
/// objects are.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArenaObject {
    pub kind: ObjectKind,
    /// A unit's point, a structure's top-left tile as placed ([`SpawnAt`], as a map's spawns have it).
    pub at: SpawnAt,
    /// A unit's facing (`core/arena.md > Setup`, Facing): east turned clockwise by this many quarter turns, so
    /// [`Rotation::R270`] faces north. A structure keeps the default.
    #[serde(default, skip_serializing_if = "is_east")]
    pub facing: Rotation,
    /// A structure's orientation, as a map's spawns have it. A unit keeps the default.
    #[serde(default, skip_serializing_if = "BuildingOrientation::is_default")]
    pub orientation: BuildingOrientation,
    /// The units a structure holds from the start, in the order they enter it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub occupants: Vec<ArenaOccupant>,
    /// A caster's energy in points (`core/arena.md > Vision and energy`, Casters' starting energy); `None` for its
    /// kind's start ([`crate::energy::start`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy: Option<u32>,
    /// A Cults unit's Augmentations (`core/arena.md > Setup`, Research per side), at its side's levels.
    #[serde(default, skip_serializing_if = "Augmentation::is_none")]
    pub augmentation: Augmentation,
    /// A Tunnel's tier (`core/arena.md > Setup`, What can be placed; `crate::tunnel::TunnelState`); `None` for the
    /// base tier, and for every other kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<u8>,
}

impl ArenaObject {
    /// An object of `kind` at `at` with its defaults: facing east, unturned, empty, at its kind's starting energy,
    /// without Augmentations and, a Tunnel, at the base tier.
    pub fn new(kind: ObjectKind, at: SpawnAt) -> Self {
        Self {
            kind,
            at,
            facing: Rotation::R0,
            orientation: BuildingOrientation::default(),
            occupants: Vec::new(),
            energy: None,
            augmentation: Augmentation::NONE,
            tier: None,
        }
    }

    /// The tier its Tunnel starts at ([`ArenaObject::tier`]), `None` for a kind without a tier table.
    pub fn tunnel_tier(&self) -> Option<u8> {
        crate::tunnel::def_of(self.kind).map(|_| self.tier.unwrap_or(crate::tunnel::BASE_TIER))
    }
}

/// A unit inside a structure from the start (`core/arena.md > Setup`, What can be placed): its kind, and its energy and
/// Augmentations as an [`ArenaObject`] has them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArenaOccupant {
    pub kind: ObjectKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy: Option<u32>,
    #[serde(default, skip_serializing_if = "Augmentation::is_none")]
    pub augmentation: Augmentation,
}

impl ArenaOccupant {
    /// An occupant of `kind` at its kind's starting energy and without Augmentations.
    pub fn new(kind: ObjectKind) -> Self {
        Self {
            kind,
            energy: None,
            augmentation: Augmentation::NONE,
        }
    }
}

fn is_east(r: &Rotation) -> bool {
    *r == Rotation::R0
}

/// The radians of a unit facing `facing` ([`ArenaObject::facing`], `Object::facing`): 0 east, clockwise on screen.
pub(crate) fn radians(facing: Rotation) -> f32 {
    use std::f32::consts::{FRAC_PI_2, PI};
    match facing {
        Rotation::R0 => 0.0,
        Rotation::R90 => FRAC_PI_2,
        Rotation::R180 => PI,
        Rotation::R270 => -FRAC_PI_2,
    }
}

/// `core/arena.md > Setup`, What can be placed: a unit, except a drone on its operator's leash (`UnitDef::tether`),
/// which comes only with its operator; a mine, which may be placed on its own; or a defensive structure, one that
/// fights: with a weapon of its own (`StructureDef::attack`), whose occupants fire from inside
/// (`ObjectDef::occupants_fire`), with a healing area that heals units (`StructureDef::heals`, not the docked
/// variant, which serves aircraft), or an energy structure that acts on units (an energy pool and
/// `StructureDef::abilities`); or the Tunnel (`StructureDef::tunnel`) and the expansions that serve its Network, the
/// Null Chamber (`StructureDef::chamber`) and the Vault (`StructureDef::vault`), not its other expansions
/// (`crate::tunnel::is_expansion`). Not a resource.
pub fn placeable(kind: ObjectKind) -> bool {
    let def = kind.def();
    match (def.category, &def.structure) {
        (Category::Unit, _) => def.unit.as_ref().is_none_or(|unit| unit.tether.is_none()),
        (Category::Mine, _) => true,
        (Category::Structure, Some(structure)) => {
            structure.attack.is_some()
                || def.occupants_fire().is_some()
                || structure.heals.is_some_and(|heal| !heal.docked)
                || (def.energy.is_some() && structure.abilities.is_some())
                || structure.tunnel.is_some()
                || structure.chamber.is_some()
                || structure.vault.is_some()
        }
        _ => false,
    }
}

/// The tier a Tunnel placed for its side must have for a structure of `kind` to be placed: an expansion that serves the
/// Network, the Null Chamber (`StructureDef::chamber`) or the Vault (`StructureDef::vault`), stands in the Tunnel Area
/// of a Tunnel of its side at its Tier Requirement (`ExpansionDef::tier`; `core/arena.md > Setup`, What can be
/// placed). `None` for every other kind: a Laser Turret is not refused, it fires only inside such an area
/// (`SimConfig::power_free`).
pub fn tunnel_needed(kind: ObjectKind) -> Option<u8> {
    let structure = kind.def().structure.as_ref()?;
    let serves = structure.chamber.is_some() || structure.vault.is_some();
    structure.expansion.filter(|_| serves).map(|expansion| expansion.tier)
}

/// `core/arena.md > Setup`, No map: the ground a fight starts on before the player shapes it, [`GROUND_SIDE`] tiles
/// square, every tile open ground at height 0, with nothing on it and no symmetry. Its two slots start a third of the
/// way in from the west and east edges, the camera at the middle. It has no Starting Layouts: a fight places none.
pub fn ground() -> MapDef {
    let side = GROUND_SIDE as i32;
    let (west, row) = (side / 3, side / 2);
    let middle = TilePos::new(side / 2, side / 2).corner();
    let slot = |x| Slot {
        camera_start: Some(middle),
        ..Slot::new(TilePos::new(x, row))
    };
    MapDef {
        map_type: MapType::Custom,
        name: "Arena".into(),
        description: String::new(),
        terrain: Map::new(GROUND_SIDE, GROUND_SIDE),
        symmetry: Symmetry::None,
        slots: vec![slot(west), slot(side - 1 - west)],
        spawns: Vec::new(),
    }
}

impl Scenario {
    /// A fight on `ground` (`core/arena.md`): side `n` of `start` is player `n` at slot `n`, of the side's faction,
    /// with the default seed, and the fight's own rules among the game options: everyone sees everything
    /// (`SimConfig::full_vision`), the structures work without Power (`SimConfig::power_free`), a
    /// side is defeated once it has nothing left (`SimConfig::defeat_when_nothing_left`), and the purchases are free
    /// and build only what may be placed (`SimConfig::purchases_free`). A ground with fewer slots than `start` has
    /// sides leaves the others without a player, which validation reports.
    pub fn arena(ground: MapDef, start: ArenaStart) -> Scenario {
        let players = (ground.slot_ids().zip(&start.sides).enumerate())
            .map(|(i, (slot, side))| PlayerSetup {
                name: format!("Player {}", i + 1),
                faction: side.faction,
                slot,
            })
            .collect();
        let setup = GameSetup {
            players,
            seed: DEFAULT_SEED,
            config: SimConfig {
                full_vision: true,
                power_free: true,
                defeat_when_nothing_left: true,
                purchases_free: true,
                ..SimConfig::default()
            },
        };
        Scenario {
            map: ground,
            setup,
            arena: Some(start),
        }
    }
}
