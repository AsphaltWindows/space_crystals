//! Unit production — `factions/gdo/structures/barracks.md`, and the Colonists' portals
//! (`factions/colonists/structures/robo_portal.md`, `factions/colonists/structures/bio_portal.md`): a producing
//! structure trains units from a queue, one at a time, and releases each through an exit doorway with the order its
//! rally point gives.
//!
//! - **State** ([`Production`], `Object::production`): the BuildQueue, whose head is CurrentBuild (the limit of
//!   `Production::queue_limit` includes it), CurrentBuildProgress in the economy's fixed point
//!   (`economy::RATIO_ONE` a frame at full power) and the RallyPoint ([`Rally`], `rally.rs`), which
//!   an unfinished building of a type that has one keeps alone until it completes ([`takes_rally`]).
//!   What a type produces, at what cost and through which sides, is its `ProductionDef`
//!   (`StructureDef::production`).
//! - **Commands** ([`ProductionCommand`], sent as `Command::Production`; the gate and their application are in
//!   `sim/producers.rs`): `Train`, `CancelProduction`, `SetRally`; a pool building's `TrainFrom` and `Release`, an
//!   Altar's `Augment` and `ReleaseOf`, and a Temple's `Research`.
//! - **Research** (`sim/producers/research.rs`): a Temple researches on its
//!   queue ([`QueueEntry::Research`]), paid at queue and refunded as any entry is, its progress gaining a
//!   [`RATIO_ONE`] a frame for each Recruit staffing it, none without one.
//! - **Costs**: a unit's Space Crystals are paid when it is queued, and only they and room in the queue are checked
//!   then. Its army cost (the GDO's Unit Control, the Colonists' Beacon Capacity: `economy::army`) is taken when
//!   production starts: the unit at the front starts only while its owner's army cap has room for it, and counts from
//!   then on ([`Production::in_production`]); without room the producer waits with it at 0% ([`Production::blocked`])
//!   and starts by itself once there is. A cancelled unit is refunded in full (`economy::Refund::Full`), and so is
//!   everything a producer holds when it leaves the game (`Sim::remove_objects`).
//! - **Recruiting** (`crate::recruitment`, `sim/recruitment.rs`): a Recruitment Hall
//!   trains nothing on command. It queues its Recruit by itself, for free, while its lineage uses less Unit Control
//!   than its capacity, and its progress gains the tiles it claims each frame instead of the power ratio
//!   ([`total_of`]).
//! - **Pool producers** (`sim/producers/pool.rs`): a producer that also holds
//!   units (`StructureDef::holds`), the Armory first, makes its units of the units inside. Each entry of its
//!   TrainingQueue reserves units of the pool as it is queued ([`Production::reserved`]): as many as the product's
//!   Unit Control cost (`factions/cults/structures/README.md > Cults Vehicles`), or one for a Release
//!   ([`QueueEntry::Release`]) or an Altar's augmentation order ([`QueueEntry::Augment`]). Its queue is bounded by
//!   its capacity alone, the reserved units being inside, so `Production::queue_limit` isn't its.
//! - **The step** (`Sim::step_production`, in the economy phase): a unit at 0% starts if there is room for it, or
//!   waits; then the unit in production advances by its owner's power ratio. When it is
//!   complete it is released into the building's doorway (`exit.rs`): half inside the middle of an exit side
//!   ([`Doorway`]: the Barracks), or at the centre of a portal's energy doorway, heading out
//!   through an open side ([`EnergyDoorway`]); or it is held at 100% while a unit the building
//!   released is still in its doorway.

pub mod exit;
pub mod queue;
pub mod rally;

use crate::sim::capabilities as cap;
use serde::{Deserialize, Serialize};

use crate::augmentation::{AugmentOrder, RecruitKind};
use crate::defs::{ObjectKind, ProductionDef, Tech};
use crate::economy::{ArmyResource, RATIO_ONE};
use crate::hash::{StateHash, StateHasher};
use crate::ids::ObjectId;
use crate::orders::Target;
use crate::ruleset::rules;
use crate::units::Tick;

pub use exit::{Door, Doorway, EnergyDoorway, ExitDoor, Runway};
pub use queue::QueueEntry;
pub use rally::{Rally, default_rally, takes_rally, takes_rally_unfinished};

/// What the player tells producing structures (`factions/gdo/structures/barracks.md >
/// ObjectInterfaceState[Barracks]`), sent as `Command::Production` to every producer of the selection
/// (`systems/controls/selection.md > SelectionGroup > No smart-casting`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ProductionCommand {
    /// Train: pay for a unit of this kind and add it to the BuildQueue. With several producers,
    /// those with the least work queued pay first, as many as the player can afford.
    Train(ObjectKind),
    /// Cancel Production: removes the last entry from the BuildQueue and refunds its full cost to the player.
    CancelProduction,
    /// Set Rally Point, and the right-click of a producing structure: the rally point becomes this ground
    /// point or object. The producer itself as the target clears it.
    SetRally(Target),
    /// A pool producer's Train, from KindMenu\[`from`\] (`factions/cults/structures/README.md > Choosing Recruits,
    /// Release and Eject All`): pay for a unit of `kind` and
    /// add it to the TrainingQueue, reserving the units of kind `from` inside that it is made of, those that entered
    /// first. A producer without a pool takes `Train` instead.
    TrainFrom { kind: ObjectKind, from: RecruitKind },
    /// "**A: Release**" in KindMenu\[kind\]: queue a Release, free, which reserves the
    /// unit of this kind inside that entered first, and lets it out unchanged once it completes.
    Release(RecruitKind),
    /// An Altar's order, from AugmentMenu\[UnitType, State\] (`factions/cults/augmentation.md > Altar >
    /// ObjectInterfaceState[Altar]`): each click queues one order: pay for `order` and add it to the
    /// AugmentationQueue, reserving the unit of type `kind` and kind `from` inside that entered first, which must be
    /// missing every Augmentation the order applies.
    Augment {
        kind: ObjectKind,
        from: RecruitKind,
        order: AugmentOrder,
    },
    /// An Altar's Release in its AugmentMenu\[UnitType, State\] (a placeholder no-op): a Release, as
    /// [`ProductionCommand::Release`]'s, of the unit of type `kind` and kind `from` inside that entered first. The
    /// Armory's names the kind alone: it holds Recruits only.
    ReleaseOf { kind: ObjectKind, from: RecruitKind },
    /// A Temple's Q and W (`factions/cults/structures/temple.md > Placeholder stats`): pay for `tech` and add it to
    /// the research queue (`core/tech_and_research.md > Research > Shared Rules` 2 and 3). With several Temples, one
    /// takes it, the one with the least work queued.
    Research(Tech),
}

/// Why a producer that received a `Train` didn't queue the unit, while others of the same command did
/// (`SimEvent::ProductionRefused`): the others don't queue, and the player gets insufficient-resources feedback.
/// The army cap is no reason: queuing doesn't check it
/// (`systems/controls/selection.md > Group production with limited resources`); a unit without room waits at the
/// front of its queue instead ([`Production::blocked`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    /// Its BuildQueue holds `Production::queue_limit` units.
    QueueFull,
    /// The player's Space Crystals don't cover the unit, after what the producers before it took.
    Crystals,
    /// A pool producer has fewer free units of the kind inside than the order needs: the Unit Control cost of the unit
    /// to train, one for a Release.
    NoRecruit,
    /// The player's Supplies don't cover the unit (`Recipe::supplies`), after what the producers before it took
    /// (`systems/controls/selection.md > Group production with limited resources`).
    Supplies,
    /// An Airfield has no room for another aircraft (`crate::aircraft::room`;
    /// `factions/gdo/structures/airfield.md > Aircraft Support`): its assignments plus the aircraft already in its
    /// production queue would exceed 4. Passed over whatever the bank, as a full queue.
    AirfieldFull,
    /// The player's Flux doesn't cover the unit (`Recipe::flux`), after what the producers before it took, as
    /// [`Refusal::Supplies`].
    Flux,
    /// The player's Alloys don't cover the unit (`Recipe::alloys`), after what the producers before it took, as
    /// [`Refusal::Supplies`].
    Alloys,
    /// The player's Essence doesn't cover the unit (`Recipe::essence`), after what the producers before it took, as
    /// [`Refusal::Supplies`].
    Essence,
}

/// `factions/gdo/structures/barracks.md > BarracksInstanceState`: a producing structure's state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Production {
    /// BuildQueue, at most `Production::queue_limit` long (a pool producer's TrainingQueue, by its capacity: module
    /// docs). Its first entry is CurrentBuild, the unit in production.
    pub queue: Vec<QueueEntry>,
    /// CurrentBuildProgress of the first entry, in [`RATIO_ONE`]s: a frame at full power adds one `RATIO_ONE`, a
    /// frame at negative power the power ratio. A Recruitment Hall's in tiles: a frame adds the tiles it claims.
    /// 0 without a queue. At the recipe's frames in those units ([`total_of`]) the unit is finished; it
    /// stays there while the unit waits inside for the doorway (its production shows 100%).
    pub progress: u32,
    /// RallyPoint.
    pub rally: Option<Rally>,
    /// Whether the unit at the front waits at 0% for room under its owner's army cap
    /// (`factions/gdo/overview.md > GDOResources > Unit Control > Reserved when production starts`,
    /// `factions/colonists/overview.md > Beacon Capacity > Reserved when production starts`).
    /// The producers' step sets it in the tick the unit's start check first fails, with a
    /// `SimEvent::ProductionWaiting`, and clears it when the unit starts or leaves the queue; the interface shows
    /// the wait by it. Optional in files and left out of them while false; hashed only while true.
    #[serde(default, skip_serializing_if = "is_false")]
    pub blocked: bool,
    /// The tick its building was completed, by which a Recruitment Hall claims the tiles it contests with another
    /// before it or after it (`factions/cults/structures/recruitment_hall.md > TileClaiming`; `crate::recruitment`): 0
    /// for a Hall in the game from the start, and for every producer that recruits nothing, which has no use for it. A
    /// Hall that comes into the game later has the tick it comes in, complete (a debug spawn's), or the tick its
    /// functions start, held back until its completion (`Sim::start_functions`). Optional in files and left out of them
    /// while 0; hashed only while set.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub completed_at: Tick,
    /// A pool producer's reservations, one list per entry of its queue, in the same order: the units inside
    /// each entry is made of, or lets out (`factions/cults/structures/armory.md > Training`),
    /// longest inside first. Empty for a producer without a pool. Optional in files and left out of them
    /// while empty, and hashed only while it has an entry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reserved: Vec<Vec<ObjectId>>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn is_zero(tick: &Tick) -> bool {
    *tick == 0
}

/// What a producer is working on, for the interface ([`Production::status`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ProductionStatus {
    /// CurrentBuild: the unit in production, or a pool producer's Release.
    pub entry: QueueEntry,
    /// CurrentBuildProgress, in [`RATIO_ONE`]s (a Recruitment Hall's in tiles: `total_of`).
    pub progress: u32,
    /// The progress at which the unit is finished: its recipe's frames, in [`RATIO_ONE`]s (a Recruitment Hall's in
    /// tiles, `total_of`).
    pub total: u32,
    /// The unit is finished and waits inside, because the exit doorway is occupied
    /// (`core/entities.md > Structure Type > Exit Doorway`, point 3), or, at a pool producer, behind the units ready
    /// before it.
    pub waiting: bool,
    /// The army cap whose room the unit waits for at 0% ([`Production::blocked`]): its owner's
    /// Unit Control or Beacon Capacity. `None` while it is in production or about to start.
    pub blocked: Option<ArmyResource>,
}

/// The progress at which a unit of `frames` frames of a `def` producer is finished: a frame at full power adds one
/// [`RATIO_ONE`], so `frames × RATIO_ONE`. A Recruitment Hall's frame adds the tiles it claims, so `frames ×` its
/// area's tiles: its Recruit takes BaseRecruitProductionTime / Effectiveness frames, rounded up,
/// exactly at every effectiveness (`factions/cults/structures/recruitment_hall.md > RecruitmentHallInstanceState`).
pub(crate) fn total_of(def: &ProductionDef, frames: u32) -> u32 {
    let per_frame = def.recruitment.map_or(RATIO_ONE, |recruitment| recruitment.tiles());
    frames.saturating_mul(per_frame)
}

impl Production {
    /// CurrentBuild: the entry at the front.
    pub fn current(&self) -> Option<QueueEntry> {
        self.queue.first().copied()
    }

    /// The units the entry at the front reserved, the first of which it trains or lets out: none at a
    /// producer without a pool.
    pub fn reserved_by_current(&self) -> &[ObjectId] {
        self.reserved.first().map_or(&[], Vec::as_slice)
    }

    /// Whether unit `id` is reserved by one of the entries.
    pub fn reserves(&self, id: ObjectId) -> bool {
        self.reserved.iter().any(|units| units.contains(&id))
    }

    /// Whether the BuildQueue is full (20 with the unit in production).
    pub fn is_full(&self) -> bool {
        self.queue.len() >= rules().tuning.production.queue_limit
    }

    /// The unit in production: the one at the front once the building has begun progress on it,
    /// a finished one waiting inside for the doorway included. It counts against its owner's army cap
    /// (`economy::army`) from then on, through production and for as long as it lives. `None` while the queue is
    /// empty or the unit at the front is at 0%: about to start in the producers' step, waiting for room
    /// ([`Production::blocked`]), or not getting on (a consumer at a power ratio of 0 begins no progress). A Release
    /// produces nothing.
    pub fn in_production(&self) -> Option<ObjectKind> {
        self.current().and_then(QueueEntry::unit).filter(|_| self.progress > 0)
    }

    /// What the producer, of a type with these recipes, is working on; `None` with an empty queue. `cap` is its
    /// owner's army cap, which a unit at the front that is [`Production::blocked`] waits for.
    pub fn status(&self, def: &ProductionDef, cap: Option<ArmyResource>) -> Option<ProductionStatus> {
        let entry = self.current()?;
        let total = total_of(def, entry.frames(def));
        Some(ProductionStatus {
            entry,
            progress: self.progress.min(total),
            total,
            waiting: self.progress >= total,
            blocked: cap.filter(|_| self.blocked),
        })
    }

    /// The least-work-queued measure: the production time still ahead of the producer at full power, the
    /// unit in production included, in [`RATIO_ONE`]s of a frame. **Placeholder interpretation**: remaining time, not
    /// queue length.
    pub fn remaining_work(&self, def: &ProductionDef) -> u64 {
        let queued: u64 = self
            .queue
            .iter()
            .map(|entry| u64::from(total_of(def, entry.frames(def))))
            .sum();
        queued.saturating_sub(u64::from(self.progress))
    }

    /// Advances the unit in production by `speed` (`PowerSummary::speed`), up to finished. Returns whether it is
    /// finished: ready to leave, or waiting for the doorway.
    pub(crate) fn advance(&mut self, def: &ProductionDef, speed: u32) -> bool {
        let Some(entry) = self.current() else {
            self.progress = 0;
            return false;
        };
        let total = total_of(def, entry.frames(def));
        self.progress = self.progress.saturating_add(speed).min(total);
        self.progress >= total
    }

    /// Adds `entry` at the end of the queue, with the units it reserves at a pool producer (none elsewhere).
    pub(crate) fn push(&mut self, entry: QueueEntry, reserved: Vec<ObjectId>) {
        debug_assert_eq!(
            self.reserved.len(),
            self.queue.len() * usize::from(!self.reserved.is_empty())
        );
        if !reserved.is_empty() {
            debug_assert_eq!(
                self.reserved.len(),
                self.queue.len(),
                "a pool producer reserves for every entry"
            );
            self.reserved.push(reserved);
        }
        self.queue.push(entry);
    }

    /// The finished unit left: the next entry starts from nothing, its start check coming in
    /// the producers' step of the next tick. Returns the entry, and the units it had reserved.
    pub(crate) fn release(&mut self) -> Option<(QueueEntry, Vec<ObjectId>)> {
        if self.queue.is_empty() {
            return None;
        }
        self.progress = 0;
        self.blocked = false;
        let reserved = if self.reserved.is_empty() {
            Vec::new()
        } else {
            self.reserved.remove(0)
        };
        Some((self.queue.remove(0), reserved))
    }

    /// Cancel Production: takes the last entry off the queue, with the units it reserved, which go back to the
    /// pool (`factions/cults/structures/armory.md > ObjectInterfaceState[Armory]`). If that was the unit at the front
    /// (in production, finished and waiting inside, or waiting for room: it can still be cancelled for a full
    /// refund), its progress and its wait go with it.
    pub(crate) fn cancel_last(&mut self) -> Option<(QueueEntry, Vec<ObjectId>)> {
        let entry = self.queue.pop()?;
        let reserved = if self.reserved.len() > self.queue.len() {
            self.reserved.pop().unwrap_or_default()
        } else {
            Vec::new()
        };
        if self.queue.is_empty() {
            self.progress = 0;
            self.blocked = false;
        }
        Some((entry, reserved))
    }

    /// The producer leaves the game, or changes into a kind without its queue: the whole BuildQueue goes, to be
    /// refunded, with its progress and its wait, each entry with the units it
    /// reserved.
    pub(crate) fn take_queue(&mut self) -> Vec<(QueueEntry, Vec<ObjectId>)> {
        self.progress = 0;
        self.blocked = false;
        let mut reserved = std::mem::take(&mut self.reserved).into_iter();
        (std::mem::take(&mut self.queue).into_iter())
            .map(|entry| (entry, reserved.next().unwrap_or_default()))
            .collect()
    }

    /// Drops a rally point on an object that is gone (`factions/gdo/structures/barracks.md > RallyPoint behavior`).
    pub(crate) fn forget(&mut self, is_gone: impl Fn(ObjectId) -> bool) {
        rally::forget(&mut self.rally, is_gone);
    }
}

impl StateHash for Production {
    fn hash(&self, h: &mut StateHasher) {
        let Production {
            queue,
            progress,
            rally,
            blocked,
            completed_at,
            reserved,
        } = self;
        queue.hash(h);
        progress.hash(h);
        rally.hash(h);
        // Only while the producer waits: the states of games in which none waits hash as they did before the
        // field existed (the goldens stand). A waiting producer differs from the same one not waiting by the tag.
        if *blocked {
            h.tag(1);
        }
        // The same for a Recruitment Hall's completion tick, only while it isn't 0, under a tag of its own.
        if *completed_at != 0 {
            h.tag(2);
            completed_at.hash(h);
        }
        // The same for a pool producer's reservations, only while it has an entry.
        if !reserved.is_empty() {
            h.tag(3);
            reserved.hash(h);
        }
    }
}

/// Whether a change of kind from `from` to `to` keeps the production queue: both kinds produce the same, or neither.
pub(crate) fn kept_through_change(from: crate::defs::ObjectKind, to: crate::defs::ObjectKind) -> bool {
    let production_of = |kind: crate::defs::ObjectKind| kind.def().structure.as_ref().and_then(|s| s.production);
    production_of(from) == production_of(to)
}

/// `Object::production` as a capability (`crate::sim::capabilities`): `factions/gdo/structures/barracks.md`, a
/// structure that produces units starts with an empty queue; a Recruitment Hall with the tick it is complete in, which
/// orders its claims (`Production::completed_at`).
pub(crate) struct ProductionCapability;

impl cap::Capability for ProductionCapability {
    fn tags(&self) -> &'static [u8] {
        &[]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::StateHash::hash(&o.production, h);
    }

    fn fresh(&self, o: &mut cap::Object, at: &cap::Fresh) {
        o.production = (o.def().structure.as_ref())
            .and_then(|structure| structure.production.as_ref())
            .map(|production| Production {
                completed_at: if production.recruitment.is_some() { at.tick } else { 0 },
                ..Production::default()
            });
    }

    fn on_change_kind(&self, o: &mut cap::Object, fresh: &mut cap::Object, change: &cap::KindChange) {
        let keep = kept_through_change(change.from, change.to);
        o.production = cap::rebuilt(o.production.take(), fresh.production.take(), keep);
    }

    /// A rally point on an object that is gone resets to None (`factions/gdo/structures/barracks.md > RallyPoint
    /// behavior`; for an enemy unit only while its owner saw it, `production::rally::follow`), but for one on a
    /// remembered object (a rally point on an enemy structure stays on it after it leaves sight).
    fn forget(&self, o: &mut cap::Object, gone: &cap::Gone) {
        if let Some(production) = &mut o.production {
            production.forget(|id| gone.is(id) && !(gone.remembered)(id));
        }
    }

    fn invariant(&self, sim: &cap::Sim, _checks: &cap::Checks) -> Result<(), cap::Violation> {
        crate::testing::invariants::reservations::reservations(sim)
    }
}

#[cfg(test)]
mod tests;
