//! The InfoPanel's activity area (`core/entities.md > Object Type > InfoPanel > Default InfoPanel for structures`): for
//! one of the local player's own structures, under its HP, in a text of its own (`InfoText::Activity`, hidden
//! while it has no line). Another player's structure has no activity area: name, owner and HP only.
//!
//! **The extension point** for the structures' activities: [`lines`] gives the area's lines, one capability of the
//! structure after another, in this order, and the panel shows them as they come:
//! - transformation (`Object::transform`, [`transformation`]): the building being warped in and its
//!   progress, the one thing a transforming structure does;
//! - construction (the constructor capability, [`construction`]): the building under construction
//!   and its progress, or the building ready to place;
//! - recruitment (a Recruitment Hall's, [`recruitment`]): its Effectiveness, by the tiles it claims, and
//!   its LocalUnitControlUsage over its LocalUnitControlCapacity;
//! - holding (a building that holds units, [`holding`]): how many are inside of its capacity, and a pool
//!   building's free ones of each kind, another's occupants by kind (the Garrison's), a Temple's staff and
//!   their kinds;
//! - production (the production capability, [`production`]): the unit in production and its
//!   progress, the wait for room under the army cap, the queue length (not a Hall's, which has
//!   no queue to fill; a pool building's entries by name, of its capacity; a Temple's research, of its research
//!   queue), and the rally point;
//! - a Tunnel's operation ([`operation`]): the expansion it builds and its progress, or the tier it
//!   upgrades to and its progress; then its rally point ([`tunnel_rally`]).
//!
//! Lines read only the sim, the structure and what the player knows of the objects it names (its sight), so a test
//! can check them without the UI. Their wording is a placeholder until the panel's layout exists.

use sc_sim::construction::recipe;
use sc_sim::tunnel::Operation;
use sc_sim::{Category, Constructor, Object, PlayerId, QueueEntry, Rally, RecruitKind, Sim, TargetView};
use sc_sim::{holding, recruitment};

use crate::fog::Sight;
use crate::selection::Relation;

/// What `structure` is doing, one line per item, for the activity area (module docs): empty while it has nothing to
/// show. It is one of the local player's own, the player whose `sight` this is.
pub fn lines(sim: &Sim, sight: &Sight, structure: &Object) -> Vec<String> {
    let mut lines = transformation(structure);
    lines.extend(construction(structure));
    lines.extend(recruitment(sim, structure));
    lines.extend(holding(sim, structure));
    lines.extend(production(sim, sight, structure));
    lines.extend(operation(sim, structure));
    lines.extend(tunnel_rally(sim, sight, structure));
    lines
}

/// A transforming structure's line (`Object::transform`): the building it becomes and its progress, frames elapsed over
/// WarpInTime (`factions/colonists/economy.md > Warp In > HP/Shields Interpolation`), in whole percent rounded down,
/// 100% only once complete. `Warping in` from a structure, a Beacon; `Deploying` from a unit, a Drone becoming a
/// Beacon. Nothing for a structure that isn't transforming.
pub fn transformation(structure: &Object) -> Vec<String> {
    let Some(t) = &structure.transform else {
        return Vec::new();
    };
    let doing = match t.from.def().category {
        Category::Unit => "Deploying",
        _ => "Warping in",
    };
    vec![format!("{doing}: {} {}%", structure.def().name, t.percent())]
}

/// A constructor's line (`factions/gdo/structures/deployment_center.md > DeploymentCenterInstanceState`,
/// `factions/gdo/economy.md > ExtractionFacility`): the building under construction (CurrentConstruction)
/// with its progress (ConstructionProgress, "frames elapsed", of its recipe's frames), or the building
/// ready to place (ReadyToPlace). Nothing for an idle constructor, nor for a structure that constructs
/// nothing.
pub fn construction(structure: &Object) -> Vec<String> {
    match structure.constructor {
        Some(Constructor::Constructing { kind, .. }) => {
            let done = structure.constructor.and_then(|c| c.frames_done()).unwrap_or(0);
            // Whole percent, rounded down: 100% only once it is ready.
            let percent = match recipe(structure.kind, kind).map_or(0, |r| r.frames) {
                0 => 100,
                frames => u64::from(done.min(frames)) * 100 / u64::from(frames),
            };
            vec![format!("Constructing {}: {percent}%", kind.def().name)]
        }
        Some(Constructor::Ready { kind }) => vec![format!("{} ready to place", kind.def().name)],
        Some(Constructor::Idle) | None => Vec::new(),
    }
}

/// A Recruitment Hall's lines (`factions/cults/structures/recruitment_hall.md > RecruitmentHallInstanceState`;
/// `Sim::hall_state`): its Effectiveness in whole percent rounded down, with the Recruitable tiles it claims of
/// its area's, and its Unit Control, LocalUnitControlUsage, its Recruit in production included,
/// over LocalUnitControlCapacity rounded down. A Hall under
/// construction claims nothing until it is complete.
/// Nothing for another structure. Its ProductionProgress is [`production`]'s line.
pub fn recruitment(sim: &Sim, structure: &Object) -> Vec<String> {
    let Some(hall) = sim.hall_state(structure.id) else {
        return Vec::new();
    };
    vec![
        format!(
            "Effectiveness: {}% ({}/{} tiles)",
            hall.effectiveness_percent(),
            hall.claimed,
            hall.tiles
        ),
        format!("Unit Control: {} / {}", hall.usage, hall.capacity.floor()),
    ]
}

/// A building's lines while it holds units (`factions/cults/structures/armory.md > ArmoryInstanceState`): how many are
/// inside, the reserved ones included, of its capacity, and a pool building's free ones of each kind
/// (`Sim::pool_counts`), every kind's; one that takes in several types, the Altar, its free ones of each type, every
/// type's, as its type tiles count them (`Sim::pool_counts_of`: **Placeholder**, `factions/cults/augmentation.md >
/// Altar > AltarInstanceState` lists its StoredUnits, not how they show). Another's occupants, the Garrison's, each
/// kind it takes in that is inside, in the order it lists them (`sc_sim::defs::HoldsDef::accepts`), with how many:
/// **Placeholder (not in the design: the Garrison has no InstanceState)**. A tech building's staff (`holding::staffed`,
/// the Temple's), those inside that aren't on their way out (`Sim::staff`), of its capacity, in place of everyone
/// inside, and of each kind, as its A/S/D/F count them: **Placeholder (not in the design: the Temple has no
/// InstanceState)**. A Shrine's, which casts, are its participants (`factions/cults/structures/shrine.md >
/// ShrineInstanceState`), counted alike. Nothing for a structure that holds none.
pub fn holding(sim: &Sim, structure: &Object) -> Vec<String> {
    let Some(holds) = holding::holds(structure) else {
        return Vec::new();
    };
    let inside = sim.held_in(structure.id);
    let staffed = holding::staffed(structure.kind);
    let casts = (structure.def().structure.as_ref()).is_some_and(|s| s.abilities.is_some());
    let mut lines = vec![match (staffed, casts) {
        (true, true) => format!("Participants: {} / {}", sim.staff(structure.id), holds.capacity),
        (true, false) => format!("Staff: {} / {}", sim.staff(structure.id), holds.capacity),
        (false, _) => format!("Inside: {} / {}", inside.len(), holds.capacity),
    }];
    if holding::trains(structure.kind) || staffed {
        let free: Vec<String> = match holds.accepts {
            [_] => {
                let counts = sim.pool_counts(structure.id);
                (RecruitKind::ALL.iter())
                    .map(|&kind| format!("{} {}", kind.name(), counts[kind as usize]))
                    .collect()
            }
            types => (types.iter())
                .map(|&unit| {
                    let free: u32 = sim.pool_counts_of(structure.id, unit).iter().sum();
                    format!("{} {free}", unit.def().name)
                })
                .collect(),
        };
        lines.push(format!("Free: {}", free.join(", ")));
    } else if !inside.is_empty() {
        let count = |kind| inside.iter().filter(|held| held.object.kind == kind).count();
        let kinds: Vec<String> = (holds.accepts.iter())
            .filter(|&&kind| count(kind) > 0)
            .map(|&kind| format!("{} {}", kind.def().name, count(kind)))
            .collect();
        lines.push(format!("Occupants: {}", kinds.join(", ")));
    }
    lines
}

/// A producer's lines (`factions/gdo/structures/barracks.md > BarracksInstanceState`): while it has a BuildQueue,
/// the unit in production (CurrentBuild) with its progress, and how many units are queued, that one included, of
/// the most a queue holds; then its RallyPoint, while it has one. A unit that is finished but
/// held inside because the exit doorway is occupied shows at 100%. A unit at the front that
/// waits at 0% for room under its owner's army cap has a line saying so under its own, `Waiting for Unit Control` or
/// `Waiting for Beacon Capacity`: placeholder, with the feedback band's message as the wait begins
/// (`crate::command_ui::feedback::army_cap_text`), the notification being still to design. Nothing for an
/// idle producer without a rally point, nor for a structure that doesn't produce. A Recruitment Hall's Recruit is
/// `Recruiting`, and the Hall shows no queue: it makes one Recruit at a time, by itself. A pool building's
/// TrainingQueue (`factions/cults/structures/armory.md > ArmoryInstanceState`) shows its entries by name, a Release as
/// `Release`, and the units they reserve of its capacity, which bounds them (the capacity counts the reserved units, so
/// the Junkyard's two Seekers are `4 / 10`); a Release under way is `Releasing` its unit.
/// An Altar's AugmentationQueue (`factions/cults/augmentation.md > Altar > AltarInstanceState`) shows its
/// orders by name, `Enhanced Constitution`, `Improved Metabolism` and `Both`, and the one under way is `Augmenting` its
/// unit, with the order: `Augmenting Militant (Enhanced Constitution): 45%` (placeholder wording). A
/// Temple's research queue (`core/tech_and_research.md > Research > Shared Rules` 3) shows its
/// technologies by name, of the most it queues (`ResearchDef::queue`), and the one in progress is
/// `Researching` it: `Researching Enhanced Constitution Level 1: 45%` (placeholder wording); it has no rally point.
pub fn production(sim: &Sim, sight: &Sight, structure: &Object) -> Vec<String> {
    let Some(production) = &structure.production else {
        return Vec::new();
    };
    let recruits = recruitment::def_of(structure.kind).is_some();
    let mut lines = Vec::new();
    if let Some(status) = sim.production_status(structure.id) {
        // Whole percent, rounded down: 100% only once the unit is finished.
        let percent = match status.total {
            0 => 100,
            total => u64::from(status.progress) * 100 / u64::from(total),
        };
        let doing = if recruits { "Recruiting" } else { "Training" };
        let unit = (production.reserved_by_current().first()).and_then(|&unit| sim.held_unit(unit));
        let unit = unit.map_or("", |held| held.object.def().name);
        let name = match status.entry {
            QueueEntry::Unit(kind) => format!("{doing} {}", kind.def().name),
            QueueEntry::Release => format!("Releasing {unit}"),
            QueueEntry::Augment { order } => format!("Augmenting {unit} ({})", order.name()),
            QueueEntry::Research { tech } => format!("Researching {}", tech.def().name),
        };
        lines.push(format!("{}: {percent}%", name.trim_end()));
        if let Some(cap) = status.blocked {
            lines.push(format!("Waiting for {}", cap.name()));
        }
        let entries = || {
            let names: Vec<&str> = (production.queue.iter())
                .map(|entry| match *entry {
                    QueueEntry::Unit(kind) => kind.def().name,
                    QueueEntry::Release => "Release",
                    QueueEntry::Augment { order } => order.name(),
                    QueueEntry::Research { tech } => tech.def().name,
                })
                .collect();
            names.join(", ")
        };
        let queued = production.queue.len();
        let reserved: usize = production.reserved.iter().map(Vec::len).sum();
        let research = structure.def().structure.as_ref().and_then(|s| s.research.as_ref());
        match holding::holds(structure).filter(|_| holding::trains(structure.kind)) {
            Some(holds) => lines.push(format!("Queue: {} ({reserved} / {})", entries(), holds.capacity)),
            None => match research {
                Some(research) => lines.push(format!("Queue: {} ({queued} / {})", entries(), research.queue)),
                None if !recruits => {
                    let limit = sc_sim::rules().tuning.production.queue_limit;
                    lines.push(format!("Queue: {queued} / {limit}"));
                }
                None => {}
            },
        }
    }
    if let Some(rally) = production.rally {
        lines.push(rally_line(sim, sight, structure.owner, rally));
    }
    lines
}

/// A Tunnel's line while it performs an operation (`factions/syndicate/tunnel_menus.md > Expansions under
/// construction`; `Sim::operation_progress`): the expansion it builds, or the tier it upgrades to (`Upgrading to Tier
/// 2`, placeholder wording), and the progress in whole percent rounded down, 100% only once complete. Nothing for a
/// Tunnel that performs none, nor for another structure.
pub fn operation(sim: &Sim, structure: &Object) -> Vec<String> {
    let Some((operation, progress)) = sim.operation_progress(structure.id) else {
        return Vec::new();
    };
    let doing = match operation {
        Operation::Building(site) => match sim.object(site) {
            Some(site) => format!("Building {}", site.def().name),
            None => return Vec::new(),
        },
        Operation::Upgrading { to, .. } => format!("Upgrading to Tier {to}"),
    };
    vec![format!("{doing}: {}%", progress.percent())]
}

/// A Tunnel's RallyPoint, while it has one
/// (`factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState > Rally point`), as a producer's ([`production`])
/// under its other lines. Nothing for another structure.
pub fn tunnel_rally(sim: &Sim, sight: &Sight, structure: &Object) -> Vec<String> {
    let rally = structure.tunnel.as_ref().and_then(|tunnel| tunnel.rally);
    rally
        .map(|rally| rally_line(sim, sight, structure.owner, rally))
        .into_iter()
        .collect()
}

/// The RallyPoint of a producer of `owner`: the ground, or the object it is on by its type's name, marked
/// when it is an enemy's (the colours of its indicator: `crate::command_ui::indicators::rally`), as the
/// player whose `sight` this is knows the object (`Sight::target_view`): the object while the player sees
/// it; out of sight, the record it remembers (a structure or a resource), whatever became of the object.
/// An enemy unit's rally point turns to the ground when the unit leaves its owner's sight.
fn rally_line(sim: &Sim, sight: &Sight, owner: Option<PlayerId>, rally: Rally) -> String {
    let target = match rally {
        Rally::Point(_) => None,
        Rally::Object { id, .. } => match sight.target_view(sim, id) {
            TargetView::Visible => sim.object(id).map(|o| (o.kind, o.owner)),
            TargetView::Remembered { .. } => sight.remembered_record(id).map(|r| (r.kind, r.owner)),
            TargetView::Gone => None,
        },
    };
    match target {
        None => "Rally point: ground".to_string(),
        Some((kind, target_owner)) => {
            let name = kind.def().name;
            match owner.map(|owner| Relation::of(owner, target_owner)) {
                Some(Relation::Enemy) => format!("Rally point: {name} (enemy)"),
                _ => format!("Rally point: {name}"),
            }
        }
    }
}

#[cfg(test)]
mod tests;
