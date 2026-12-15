//! The map ([`MapDef`]) and its versioned file form (see the `scenario` module docs).

use std::collections::BTreeMap;

use glam::Vec2;
use serde::de::{Error as _, IgnoredAny};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::settings::SpawnSettings;
use crate::defs::ObjectKind;
use crate::ids::SlotId;
use crate::map::Map;
use crate::object::Rotation;
use crate::player::Faction;
use crate::symmetry::Symmetry;
use crate::units::TilePos;
use crate::units::{TICKS_PER_SECOND, Tick};

/// Version of the map file format. Bump it on any incompatible change.
///
/// - 1: the first format, with one elevation per tile.
/// - 2: corner heights (`core/map.md > Elevation`) and per-object spawn settings.
/// - 3: the map alone, without players or seed (they are the game setup): map type, description, symmetry, slots
///   with Starting Layouts, spawns owned by slots, and a look per custom preset.
/// - 4: a Supply Delivery Station's interval is stored in seconds (`delivery_interval_seconds`, a whole number of
///   ticks at the simulation rate) instead of ticks (`delivery_interval`, ticks at 16 a second), so a map holds at
///   any rate (`core/scale.md > SimulationFrame`). Version 3 is still read; in memory the interval stays in ticks.
pub const MAP_FORMAT_VERSION: u32 = 4;

/// The last version whose Supply Delivery Station interval is in ticks, counted at [`V3_TICKS_PER_SECOND`].
const TICKS_VERSION: u32 = 3;
/// The simulation rate of the ticks in a version-3 file's interval.
const V3_TICKS_PER_SECOND: u64 = 16;

/// `core/map_editor.md > Map Types`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MapType {
    /// The standard competitive type: symmetric by construction, any faction in any slot, and no player-owned
    /// objects outside the Starting Layouts.
    SkirmishDefault,
    /// No restrictions, symmetry optional. Its slot restrictions and triggers are not designed yet.
    Custom,
}

impl MapType {
    pub const ALL: [MapType; 2] = [MapType::SkirmishDefault, MapType::Custom];

    pub fn label(self) -> &'static str {
        match self {
            MapType::SkirmishDefault => "Skirmish Default",
            MapType::Custom => "Custom",
        }
    }
}

/// A map: everything a map file holds (see the `scenario` module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct MapDef {
    /// Fixed when the map is created.
    pub map_type: MapType,
    pub name: String,
    pub description: String,
    pub terrain: Map,
    /// `core/map_editor.md > Symmetry`: fixed when the map is created. The editable part is edited, the rest is
    /// generated from it ([`MapDef::regenerate`]).
    pub symmetry: Symmetry,
    /// The player slots, slot `n` at index `n - 1`. On a symmetric map they come in whole sets of images: slot
    /// `k·n + 1` is edited and slots `k·n + 2 ..= k·n + n` are its images, `n` being the number of images.
    pub slots: Vec<Slot>,
    /// The pre-placed objects, created in order at tick 0 before the Starting Layouts, so their ids ascend in list
    /// order.
    pub spawns: Vec<Spawn>,
}

impl MapDef {
    /// The slot with this id.
    pub fn slot(&self, id: SlotId) -> Option<&Slot> {
        self.slots.get(id.index()?)
    }

    pub fn slot_mut(&mut self, id: SlotId) -> Option<&mut Slot> {
        self.slots.get_mut(id.index()?)
    }

    /// The ids of the slots, in order.
    pub fn slot_ids(&self) -> impl Iterator<Item = SlotId> + '_ {
        (0..self.slots.len()).filter_map(SlotId::from_index)
    }
}

/// `core/map_editor.md > Map Creation`: a player slot, which is a start position.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    /// The start position.
    pub start: TilePos,
    /// `core/camera.md > Starting Position`: where the camera centers at game start, if the map sets it.
    #[serde(default)]
    pub camera_start: Option<Vec2>,
    /// `core/map_editor.md > Starting Layouts`: one per faction. They stay empty until the factions' Starting
    /// Conditions exist.
    #[serde(default)]
    pub layouts: StartingLayouts,
}

impl Slot {
    /// A slot starting at `start`, without a camera start, with empty layouts.
    pub fn new(start: TilePos) -> Self {
        Self {
            start,
            camera_start: None,
            layouts: StartingLayouts::default(),
        }
    }
}

/// `core/map_editor.md > Starting Layouts`: the starting objects of each faction at one start position. Only the layout
/// of the slot's faction is used. Serialized as an object with a list per faction, named like [`Faction`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "PascalCase")]
pub struct StartingLayouts {
    #[serde(default)]
    gdo: Vec<LayoutObject>,
    #[serde(default)]
    syndicate: Vec<LayoutObject>,
    #[serde(default)]
    cults: Vec<LayoutObject>,
    #[serde(default)]
    colonists: Vec<LayoutObject>,
}

impl StartingLayouts {
    pub fn get(&self, faction: Faction) -> &[LayoutObject] {
        match faction {
            Faction::Gdo => &self.gdo,
            Faction::Syndicate => &self.syndicate,
            Faction::Cults => &self.cults,
            Faction::Colonists => &self.colonists,
        }
    }

    pub fn get_mut(&mut self, faction: Faction) -> &mut Vec<LayoutObject> {
        match faction {
            Faction::Gdo => &mut self.gdo,
            Faction::Syndicate => &mut self.syndicate,
            Faction::Cults => &mut self.cults,
            Faction::Colonists => &mut self.colonists,
        }
    }

    /// Every faction's layout, in [`Faction::ALL`] order.
    pub fn iter(&self) -> impl Iterator<Item = (Faction, &[LayoutObject])> + '_ {
        Faction::ALL.iter().map(|&f| (f, self.get(f)))
    }

    /// Whether every layout is empty.
    pub fn is_empty(&self) -> bool {
        self.iter().all(|(_, objects)| objects.is_empty())
    }
}

/// One object of a Starting Layout: what it is, where, and how a building is turned. The player who takes the slot
/// owns it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayoutObject {
    pub kind: ObjectKind,
    pub at: SpawnAt,
    #[serde(default, skip_serializing_if = "BuildingOrientation::is_default")]
    pub orientation: BuildingOrientation,
}

/// `core/entities.md > Structure Type`: how a building is placed, flipped first in its own frame, then rotated
/// clockwise ([`crate::Orientation::of_building`]). Only structures have one; other objects keep the default.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildingOrientation {
    #[serde(default)]
    pub rotation: Rotation,
    #[serde(default)]
    pub flip_h: bool,
    #[serde(default)]
    pub flip_v: bool,
}

impl BuildingOrientation {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Whether it turns a footprint on its side (90° or 270°), so that a `w × h` footprint covers `h × w` tiles.
    pub fn swaps_axes(&self) -> bool {
        matches!(self.rotation, Rotation::R90 | Rotation::R270)
    }
}

/// A pre-placed object of a map.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spawn {
    pub kind: ObjectKind,
    /// Neutral, or owned by a slot: the player who takes the slot owns it, and nobody does when no player takes it.
    /// Skirmish Default maps have no owned objects outside the Starting Layouts (`core/map_editor.md > Map Types`).
    pub owner: Option<SlotId>,
    pub at: SpawnAt,
    #[serde(default, skip_serializing_if = "BuildingOrientation::is_default")]
    pub orientation: BuildingOrientation,
    /// The object's per-object values (`core/map_editor.md > Per-object Resource Values`): required for the
    /// kinds that have them, `None` for the others ([`SpawnSettings::defaults`]).
    pub settings: Option<SpawnSettings>,
}

impl Spawn {
    /// A spawn with the default values of its kind and the default orientation, as the map editor places it.
    pub fn new(kind: ObjectKind, owner: Option<SlotId>, at: SpawnAt) -> Self {
        Self {
            kind,
            owner,
            at,
            orientation: BuildingOrientation::default(),
            settings: SpawnSettings::defaults(kind),
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SpawnAt {
    /// Tile-based objects: the top-left tile of the footprint as placed (turned by its orientation).
    Tile(TilePos),
    /// Units: center position in space units.
    Point(Vec2),
}

/// A [`Spawn`] as a file holds it: the same fields, with the station's interval in the file's unit.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpawnFile {
    kind: ObjectKind,
    owner: Option<SlotId>,
    at: SpawnAt,
    #[serde(default, skip_serializing_if = "BuildingOrientation::is_default")]
    orientation: BuildingOrientation,
    settings: Option<SettingsFile>,
}

/// [`SpawnSettings`] as a file holds it. A station has exactly one of `delivery_interval` (version 3: ticks at 16 a
/// second) and `delivery_interval_seconds` (version 4); a file is written with the second.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum SettingsFile {
    CrystalPatch {
        starting_amount: u32,
    },
    SupplyDeliveryStation {
        starting_supplies: u32,
        delivery_size: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        delivery_interval: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        delivery_interval_seconds: Option<f64>,
    },
}

impl From<&Spawn> for SpawnFile {
    fn from(spawn: &Spawn) -> Self {
        SpawnFile {
            kind: spawn.kind,
            owner: spawn.owner,
            at: spawn.at,
            orientation: spawn.orientation,
            settings: spawn.settings.map(|settings| match settings {
                SpawnSettings::CrystalPatch { starting_amount } => SettingsFile::CrystalPatch { starting_amount },
                SpawnSettings::SupplyDeliveryStation {
                    starting_supplies,
                    delivery_size,
                    delivery_interval,
                } => SettingsFile::SupplyDeliveryStation {
                    starting_supplies,
                    delivery_size,
                    delivery_interval: None,
                    delivery_interval_seconds: Some(f64::from(delivery_interval) / f64::from(TICKS_PER_SECOND)),
                },
            }),
        }
    }
}

impl SpawnFile {
    /// The spawn, its interval in ticks at the simulation rate; an error names a value that is no whole tick.
    fn into_spawn(self, version: u32) -> Result<Spawn, String> {
        let settings = match self.settings {
            None => None,
            Some(SettingsFile::CrystalPatch { starting_amount }) => {
                Some(SpawnSettings::CrystalPatch { starting_amount })
            }
            Some(SettingsFile::SupplyDeliveryStation {
                starting_supplies,
                delivery_size,
                delivery_interval,
                delivery_interval_seconds,
            }) => {
                let delivery_interval = if version <= TICKS_VERSION {
                    let ticks = delivery_interval
                        .filter(|_| delivery_interval_seconds.is_none())
                        .ok_or("a version 3 station has `delivery_interval` in ticks and no other interval")?;
                    ticks_at_rate(ticks).ok_or_else(|| {
                        format!(
                            "a delivery interval of {ticks} ticks at 16 a second is no whole tick at {TICKS_PER_SECOND}"
                        )
                    })?
                } else {
                    let seconds = delivery_interval_seconds
                        .filter(|_| delivery_interval.is_none())
                        .ok_or("a station has `delivery_interval_seconds` and no other interval")?;
                    whole_ticks(seconds).ok_or_else(|| {
                        format!(
                            "a delivery interval of {seconds} seconds is no whole tick at {TICKS_PER_SECOND} a second"
                        )
                    })?
                };
                Some(SpawnSettings::SupplyDeliveryStation {
                    starting_supplies,
                    delivery_size,
                    delivery_interval,
                })
            }
        };
        Ok(Spawn {
            kind: self.kind,
            owner: self.owner,
            at: self.at,
            orientation: self.orientation,
            settings,
        })
    }
}

/// Ticks counted at 16 a second → ticks at the simulation rate, if whole.
fn ticks_at_rate(ticks_at_16: u64) -> Option<Tick> {
    let scaled = ticks_at_16 * u64::from(TICKS_PER_SECOND);
    scaled
        .is_multiple_of(V3_TICKS_PER_SECOND)
        .then(|| Tick::try_from(scaled / V3_TICKS_PER_SECOND).ok())
        .flatten()
}

/// Seconds → ticks at the simulation rate, if whole.
fn whole_ticks(seconds: f64) -> Option<Tick> {
    let ticks = seconds * f64::from(TICKS_PER_SECOND);
    (ticks.is_finite() && ticks >= 0.0 && ticks.fract() == 0.0 && ticks <= f64::from(Tick::MAX))
        .then_some(ticks as Tick)
}

/// The serialized form of [`MapDef`], borrowed for writing.
#[derive(Serialize)]
struct MapFileRef<'a> {
    version: u32,
    map_type: MapType,
    name: &'a str,
    description: &'a str,
    symmetry: Symmetry,
    terrain: &'a Map,
    slots: &'a [Slot],
    spawns: Vec<SpawnFile>,
}

/// The serialized form of [`MapDef`], owned for reading. Every field but the version is optional here, and unknown
/// fields are collected, so that a file of another version gets a version error rather than a field error.
#[derive(Deserialize)]
struct MapFile {
    version: u32,
    map_type: Option<MapType>,
    name: Option<String>,
    #[serde(default)]
    description: String,
    symmetry: Option<Symmetry>,
    terrain: Option<Map>,
    slots: Option<Vec<Slot>>,
    spawns: Option<Vec<SpawnFile>>,
    #[serde(flatten)]
    unknown: BTreeMap<String, IgnoredAny>,
}

impl Serialize for MapDef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let MapDef {
            map_type,
            name,
            description,
            terrain,
            symmetry,
            slots,
            spawns,
        } = self;
        MapFileRef {
            version: MAP_FORMAT_VERSION,
            map_type: *map_type,
            name,
            description,
            symmetry: *symmetry,
            terrain,
            slots,
            spawns: spawns.iter().map(SpawnFile::from).collect(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for MapDef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let file = MapFile::deserialize(deserializer)?;
        if file.version != MAP_FORMAT_VERSION && file.version != TICKS_VERSION {
            return Err(D::Error::custom(format!(
                "unsupported map format version {} (this build reads versions {TICKS_VERSION} and {MAP_FORMAT_VERSION})",
                file.version
            )));
        }
        if let Some(field) = file.unknown.keys().next() {
            return Err(D::Error::custom(format!("unknown field `{field}` in a map file")));
        }
        fn required<T, E: serde::de::Error>(value: Option<T>, field: &'static str) -> Result<T, E> {
            value.ok_or_else(|| E::missing_field(field))
        }
        Ok(MapDef {
            map_type: required(file.map_type, "map_type")?,
            name: required(file.name, "name")?,
            description: file.description,
            terrain: required(file.terrain, "terrain")?,
            symmetry: required(file.symmetry, "symmetry")?,
            slots: required(file.slots, "slots")?,
            spawns: required(file.spawns, "spawns")?
                .into_iter()
                .map(|spawn| spawn.into_spawn(file.version))
                .collect::<Result<_, _>>()
                .map_err(D::Error::custom)?,
        })
    }
}
