//! The Recruitment Halls (`factions/cults/structures/recruitment_hall.md`): the
//! tiles each Hall claims, its effectiveness and its capacity, and the Unit Control the units of its lineage use.
//! Everything here is derived from the objects and the map each time it is read, never stored, as power and the
//! other caps are: the claims from the completed Halls and the terrain, the usage from the units'
//! lineages (`Object::lineage`). A Hall stores only the tick it was completed (`Production::completed_at`); its
//! production is `crate::production`'s, in an automatic mode (`sim/recruitment.rs`).
//!
//! - **The Recruitment Area** ([`area`], `factions/cults/structures/recruitment_hall.md > RecruitmentArea`): the
//!   square of `RecruitmentDef::area` tiles a side centred on the
//!   footprint. The area may extend past the map edge: a Hall stands wherever its footprint fits
//!   (`crate::placement` has no rule of its area), and the part of its area that lies off the map yields no
//!   Recruitable tiles ([`recruitable`]), while those tiles count among the area's all the same
//!   (`factions/cults/structures/recruitment_hall.md > Effectiveness`): a Hall flush against the edge, 3 of its 10
//!   rows off the map, has 70% at most, one in a corner 49%.
//! - **The claims** ([`Claims`], `factions/cults/structures/recruitment_hall.md > TileClaiming`): each Recruitable
//!   tile of an area goes to the first of the Halls whose area has it, in
//!   the order they were completed; of Halls completed in the
//!   same tick, the one whose centre is nearer the tile, and at exactly equal distance the lower object id. Only a
//!   completed Hall claims (`Object::is_operational`). Every Hall competes, whoever owns it. The terrain alone says
//!   which tiles are Recruitable (`TilePreset::recruitable`): buildings don't affect it. Being derived, the tiles a
//!   destroyed Hall claimed go to the next Halls in the order in the tick it is gone, and their capacity rises with
//!   them. One rule claims for the game and for the placement preview
//!   ([`winners`], [`preview`]): each competitor ranked, a tile to the least by (rank, distance, id).
//! - **Effectiveness and capacity** ([`Capacity`], `factions/cults/structures/recruitment_hall.md > Effectiveness`,
//!   `factions/cults/structures/recruitment_hall.md > BaseUnitControlCapacity - 20`): the claimed tiles over the
//!   area's, and BaseUnitControlCapacity times that, rounded down everywhere (33 claimed tiles of 100 gives 6.6, so
//!   6): a Hall produces while its usage is below the rounded figure.
//! - **Usage** ([`Lineages`], `factions/cults/structures/recruitment_hall.md > Unit Control Tracking`): each entry of a
//!   unit's lineage is a point of Unit Control at the Hall it names, a Hall's LocalUnitControlUsage being the entries
//!   that name it over every unit, those held off the map included, and its Recruit in production. An entry whose Hall
//!   is gone is an orphaned point (`factions/cults/structures/recruitment_hall.md > On Destruction`), and so is every
//!   point of the cost of a Cults unit without a lineage, a map's or a debug spawn's. A player's used Unit Control is
//!   their Halls' usage plus their orphaned points (`factions/cults/structures/recruitment_hall.md > Cults Unit Control
//!   HUD Display`, `economy::army`).
//! - **The placement preview** ([`preview`]; `factions/cults/structures/recruitment_hall.md > Recruitment
//!   Area display`): the tiles of a Hall being placed as the Halls its player knows of would leave them, and the
//!   Effectiveness it would have.

pub mod preview;

use crate::sim::capabilities as cap;
use std::collections::{BTreeMap, BTreeSet};

use crate::defs::{ObjectKind, RecruitmentDef};
use crate::economy::ArmyResource;
use crate::ids::{ObjectId, PlayerId};
use crate::map::Map;
use crate::object::{Object, Placement};
use crate::units::{Tick, TilePos};

/// How a `kind` Hall recruits (its `ProductionDef::recruitment`); `None` for every kind but the Recruitment Hall's.
pub fn def_of(kind: ObjectKind) -> Option<&'static RecruitmentDef> {
    kind.def().structure.as_ref()?.production.as_ref()?.recruitment.as_ref()
}

/// The tiles of the Recruitment Area of a Hall of `def` at `placement`, row by row, those off the map included (module
/// docs): the square of `def.area` tiles a side centred on the footprint. Where the two can't be centred exactly, the
/// odd tile is on the far side (east or south); the Hall's 10 and 4 centre exactly, 3 tiles on every side.
pub fn area(placement: &Placement, def: &RecruitmentDef) -> impl Iterator<Item = TilePos> + use<> {
    let (TilePos { x: x0, y: y0 }, side) = area_square(placement, def);
    (0..side).flat_map(move |dy| (0..side).map(move |dx| TilePos::new(x0 + dx, y0 + dy)))
}

/// The north-west tile of the Recruitment Area of a Hall of `def` at `placement` ([`area`]), and its side in tiles.
pub(crate) fn area_square(placement: &Placement, def: &RecruitmentDef) -> (TilePos, i32) {
    let side = i32::try_from(def.area).unwrap_or(i32::MAX);
    let start = |origin: i32, size: u32| origin - (side - i32::try_from(size).unwrap_or(side)).div_euclid(2);
    let origin = TilePos::new(
        start(placement.origin.x, placement.w),
        start(placement.origin.y, placement.h),
    );
    (origin, side)
}

/// Whether `tile` is Recruitable on `map` (`TilePreset::recruitable`): buildings don't affect it
/// (`factions/cults/structures/recruitment_hall.md > Effectiveness`), and a tile off the map is none
/// (`factions/cults/structures/recruitment_hall.md > RecruitmentArea`).
pub fn recruitable(map: &Map, tile: TilePos) -> bool {
    map.tile_preset(tile).is_some_and(|preset| preset.recruitable)
}

/// A Hall competing for the tiles of its area ([`winners`]): its rank, the least claiming first, the identity that
/// ends a tie, where it stands, and its def.
#[derive(Copy, Clone, Debug)]
pub(crate) struct Contender<R, I> {
    pub rank: R,
    pub id: I,
    pub placement: Placement,
    pub def: &'static RecruitmentDef,
}

/// Which of `contenders` claims each tile of their areas that is `recruitable`, in tile order (`TilePos`'s): the one of
/// the least (rank, distance from its centre, id) whose area has it (module docs). The
/// one rule of claiming: the game's ranks the completed Halls by the tick they were completed ([`Claims::of`]), the
/// placement preview the Halls its player knows of ([`preview::Preview::of`]).
pub(crate) fn winners<R: Ord + Copy, I: Ord + Copy>(
    contenders: impl IntoIterator<Item = Contender<R, I>>,
    recruitable: impl Fn(TilePos) -> bool,
) -> impl Iterator<Item = (TilePos, I)> {
    let mut first: BTreeMap<TilePos, (R, u64, I)> = BTreeMap::new();
    for c in contenders {
        for tile in area(&c.placement, c.def).filter(|&tile| recruitable(tile)) {
            let key = (c.rank, distance_squared(&c.placement, tile), c.id);
            first.entry(tile).and_modify(|k| *k = (*k).min(key)).or_insert(key);
        }
    }
    first.into_iter().map(|(tile, (_, _, id))| (tile, id))
}

/// The completed Halls among `objects` as they compete for tiles (module docs): each ranked by the tick it was
/// completed, its id ending a tie. A Hall under construction claims nothing (`Object::is_operational`).
fn completed<'a>(objects: impl IntoIterator<Item = &'a Object>) -> impl Iterator<Item = Contender<Tick, ObjectId>> {
    (objects.into_iter().filter(|o| o.is_operational())).filter_map(|o| {
        Some(Contender {
            rank: o.production.as_ref()?.completed_at,
            id: o.id,
            placement: o.placement?,
            def: def_of(o.kind)?,
        })
    })
}

/// The tiles `hall` claims among `objects` on `map` ([`Claims::of`]'s rule), in tile order: none for an object that
/// isn't a completed Hall. What a selected own Hall shows
/// (`factions/cults/structures/recruitment_hall.md > Recruitment Area display`).
pub fn claimed_tiles<'a>(objects: impl IntoIterator<Item = &'a Object>, map: &Map, hall: ObjectId) -> Vec<TilePos> {
    (winners(completed(objects), |tile| recruitable(map, tile)))
        .filter_map(|(tile, id)| (id == hall).then_some(tile))
        .collect()
}

/// The tiles each completed Hall claims (module docs, `factions/cults/structures/recruitment_hall.md > TileClaiming`):
/// how many, by the Hall's id. Derived ([`Claims::of`]), never stored.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Claims(BTreeMap<ObjectId, u32>);

impl Claims {
    /// The claims of the Halls among `objects` on `map`: each Recruitable tile of a completed Hall's area goes to the
    /// Hall of the least (completion tick, distance from its centre, id) whose area has it (module docs).
    pub fn of<'a>(objects: impl IntoIterator<Item = &'a Object>, map: &Map) -> Claims {
        let halls: Vec<_> = completed(objects).collect();
        let mut claims: BTreeMap<ObjectId, u32> = halls.iter().map(|hall| (hall.id, 0)).collect();
        for (_, hall) in winners(halls, |tile| recruitable(map, tile)) {
            *claims.entry(hall).or_default() += 1;
        }
        Claims(claims)
    }

    /// The Recruitable tiles `hall` claims: 0 for an object that isn't a completed Hall.
    pub fn tiles(&self, hall: ObjectId) -> u32 {
        self.0.get(&hall).copied().unwrap_or(0)
    }

    /// The completed Halls and the tiles each claims, in id order.
    pub fn iter(&self) -> impl Iterator<Item = (ObjectId, u32)> + '_ {
        self.0.iter().map(|(&id, &tiles)| (id, tiles))
    }
}

/// The squared distance from the centre of the footprint `placement` to the centre of `tile`, in half tiles, so exact:
/// the rule that splits the tiles of Halls completed in the same tick.
fn distance_squared(placement: &Placement, tile: TilePos) -> u64 {
    let (w, h) = (i64::from(placement.w), i64::from(placement.h));
    let dx = 2 * i64::from(tile.x) + 1 - (2 * i64::from(placement.origin.x) + w);
    let dy = 2 * i64::from(tile.y) + 1 - (2 * i64::from(placement.origin.y) + h);
    (dx * dx + dy * dy).unsigned_abs()
}

/// A Hall's LocalUnitControlCapacity, as an exact fraction of Unit Control (module docs;
/// `factions/cults/structures/recruitment_hall.md > RecruitmentHallInstanceState`):
/// BaseUnitControlCapacity × the claimed tiles, over the area's tiles.
/// It counts rounded down everywhere ([`Capacity::floor`]): a Hall produces while its usage is below that
/// ([`Capacity::has_room`]), and a player's Halls provide the sum of theirs (`economy::army`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Capacity {
    /// The fraction's numerator and its denominator, in lowest terms: the denominator is never 0.
    num: u64,
    den: u64,
}

impl Capacity {
    /// The capacity of a Hall of `def` that claims `claimed` tiles (`factions/cults/structures/recruitment_hall.md >
    /// BaseUnitControlCapacity - 20`): at reduced effectiveness, capacity and production time scale linearly, so at 50%
    /// effectiveness the capacity is 10.
    pub fn of(def: &RecruitmentDef, claimed: u32) -> Capacity {
        Capacity::reduced(
            u64::from(def.capacity) * u64::from(claimed),
            u64::from(def.tiles()).max(1),
        )
    }

    /// `num / den` in lowest terms, `den` not 0.
    fn reduced(num: u64, den: u64) -> Capacity {
        let common = gcd(num, den);
        Capacity {
            num: num / common,
            den: den / common,
        }
    }

    /// Whether a usage of `usage` is below it, rounded down: the Hall produces until LocalUnitControlUsage reaches
    /// LocalUnitControlCapacity (`factions/cults/structures/recruitment_hall.md > Production Behavior`), and a Hall
    /// with 33 claimed tiles, 6.6, stops at 6.
    pub fn has_room(self, usage: u32) -> bool {
        usage < self.floor()
    }

    /// Rounded down, as it counts everywhere: 6.6 becomes 6, in production and on the HUD.
    pub fn floor(self) -> u32 {
        u32::try_from(self.num / self.den).unwrap_or(u32::MAX)
    }
}

/// The greatest common divisor of two numbers, `b` not 0.
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// What a Hall's state shows (`factions/cults/structures/recruitment_hall.md > RecruitmentHallInstanceState`;
/// `Sim::hall_state`), at the end of the latest tick: its Effectiveness as the tiles it claims over its area's, its
/// LocalUnitControlUsage and its LocalUnitControlCapacity. Its ProductionProgress and its RallyPoint are its
/// production's (`Sim::production_status`, `Object::production`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HallState {
    /// The Recruitable tiles it claims.
    pub claimed: u32,
    /// Its area's tiles: the total number of tiles in the Recruitment Area.
    pub tiles: u32,
    /// LocalUnitControlUsage: the entries of the units' lineages that name it, and its Recruit in production
    /// ([`Lineages`]).
    pub usage: u32,
    /// LocalUnitControlCapacity, exactly; it counts rounded down ([`Capacity::floor`]).
    pub capacity: Capacity,
}

impl HallState {
    /// Its Effectiveness in whole percent, rounded down: 100% only with every tile of its area claimed.
    pub fn effectiveness_percent(&self) -> u32 {
        effectiveness_percent(self.claimed, self.tiles)
    }
}

/// The Effectiveness of a Hall that claims `claimed` of its area's `tiles`, in whole percent, rounded down
/// (`factions/cults/structures/recruitment_hall.md > Effectiveness`): the claimed Recruitable tiles over the
/// tiles of the area; rounded down as its capacity is.
pub fn effectiveness_percent(claimed: u32, tiles: u32) -> u32 {
    let percent = u64::from(claimed) * 100 / u64::from(tiles.max(1));
    u32::try_from(percent).unwrap_or(u32::MAX)
}

/// The Unit Control the units' lineages use (module docs; `factions/cults/structures/recruitment_hall.md > Unit Control
/// Tracking`): each Hall's usage, its Recruit in production included, and each player's orphaned points.
/// Derived ([`Lineages::of`]), never stored.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lineages {
    /// LocalUnitControlUsage, by the Hall's id: the entries that name it, over every unit, and its Recruit in
    /// production.
    usage: BTreeMap<ObjectId, u32>,
    /// By the owner of the units: their entries whose Hall is gone, and the points of their Cults units' costs that no
    /// entry names: the whole cost of a unit without a lineage.
    orphaned: BTreeMap<PlayerId, u32>,
}

impl Lineages {
    /// The usage of every object among `objects`, which are all the game's: the map's and the units held off it. An
    /// entry names a Hall that is gone if no Hall among `objects` has its id. A unit without an owner (a defeated
    /// player's) counts at the Halls its entries name, and as no one's orphan.
    pub fn of<'a>(objects: impl IntoIterator<Item = &'a Object>) -> Lineages {
        let mut halls = BTreeSet::new();
        let mut entries = Vec::new();
        let mut orphaned: BTreeMap<PlayerId, u32> = BTreeMap::new();
        let mut usage: BTreeMap<ObjectId, u32> = BTreeMap::new();
        for o in objects {
            if def_of(o.kind).is_some() {
                halls.insert(o.id);
                // The Recruit in production counts toward LocalUnitControlUsage from the start of
                // its production: a Hall's queue is its one Recruit, which starts as it is queued.
                let producing = (o.production.iter().flat_map(|p| &p.queue))
                    .filter_map(|entry| entry.unit())
                    .map(|kind| ArmyResource::CultsUnitControl.cost_of(kind))
                    .fold(0u32, u32::saturating_add);
                if producing > 0 {
                    *usage.entry(o.id).or_default() += producing;
                }
            }
            // Recruits no Hall produced are orphans from the start: the whole cost of a unit
            // without a lineage, and of a unit trained of several Recruits (`Sim::train`: one entry for
            // each Hall's Recruit) the point of each that no Hall produced. An illusion costs nothing, and has no
            // lineage (`factions/cults/units/disciple.md > Spells > Mirage`).
            let cost = match crate::mirage::is_illusion(o) {
                true => 0,
                false => ArmyResource::CultsUnitControl.cost_of(o.kind),
            };
            let unnamed = cost.saturating_sub(u32::try_from(o.lineage.len()).unwrap_or(u32::MAX));
            if let Some(owner) = o.owner.filter(|_| unnamed > 0) {
                *orphaned.entry(owner).or_default() += unnamed;
            }
            entries.extend(o.lineage.iter().map(|&hall| (o.owner, hall)));
        }
        for (owner, hall) in entries {
            if halls.contains(&hall) {
                *usage.entry(hall).or_default() += 1;
            } else if let Some(owner) = owner {
                *orphaned.entry(owner).or_default() += 1;
            }
        }
        Lineages { usage, orphaned }
    }

    /// `hall`'s LocalUnitControlUsage: the entries that name it, and its Recruit in production.
    pub fn usage(&self, hall: ObjectId) -> u32 {
        self.usage.get(&hall).copied().unwrap_or(0)
    }

    /// `player`'s orphaned points: the entries of their units whose Hall is gone, and the points of their Cults units'
    /// costs that no entry names.
    pub fn orphaned(&self, player: PlayerId) -> u32 {
        self.orphaned.get(&player).copied().unwrap_or(0)
    }
}

/// `Object::lineage` as a capability (`crate::sim::capabilities`): a Cults unit's lineage, kept through a change of
/// kind.
pub(crate) struct LineageCapability;

impl cap::Capability for LineageCapability {
    fn tags(&self) -> &'static [u8] {
        &[5]
    }

    /// Only while it has an entry.
    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        if !o.lineage.is_empty() {
            h.tag(5);
            cap::StateHash::hash(&o.lineage, h);
        }
    }
}

#[cfg(test)]
mod tests;
