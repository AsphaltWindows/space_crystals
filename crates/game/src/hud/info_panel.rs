//! The InfoPanel (`systems/controls/hud.md > HUD Bar`, `core/entities.md > Object Type > InfoPanel`):
//! shown while at least one object is selected. Placeholder text until the panel's art and layout exist: the
//! selected object's name as the title, and under it what the panel shows of it ([`InfoContent`]):
//! - **a unit**: its owner and HP; one of the local player's own workers also what it carries and where it delivers
//!   it ([`worker_lines`], slice M3-J2); (M6-GA) one of the local player's own units that deploys its deploy's progress
//!   ([`deploy_line`]);
//! - **a structure** (`core/entities.md > Default InfoPanel for structures`, design change 0105): one of the local
//!   player's own shows its HP and, in the activity area under it, what it is doing ([`activity`]); another player's,
//!   or a neutral one, shows its owner ("Neutral") and HP only, never what it is doing. An object that has Shields (the
//!   Colonists', `systems/combat.md > Shields > Display`, slice M3-B, design change 0148: "Shields current/max" next to
//!   the HP line) shows them on the line after its HP, "Shields a / b"; (slice M5-N4a) one that has an energy pool (a
//!   Disciple, `factions/cults/units/disciple.md > Energy`) its energy on the line after those, "Energy a / b", rounded
//!   down, so that a spell's threshold is met when the line says it is ("Battery a / b" for a Laser Battery's charge).
//!   Placeholder (not in the design: shown as the
//!   Shields are, to every player who sees the object). (M6-CM) An illusion's line is its parent's energy, live
//!   (`sc_sim::Sim::energy_shown`; design change 0452), as a Disciple's would be, and its owner alone reads its name
//!   as "Disciple (illusion)" (`factions/cults/units/disciple.md > Spells > Mirage`; everyone else reads "Disciple": the
//!   multi-object panel's group title too, [`info_text`]). A type's own section adds to that: the
//!   Extraction Plate shows its owner the remaining Space Crystals of the patch under it (`factions/gdo/economy.md >
//!   ExtractionPlate > InfoPanel`, design change 0099), with the line the patch's own panel has, since a covered patch
//!   can't be selected on its own (`factions/gdo/economy.md > Selecting a covered patch`). Only its owner (design
//!   change 0155, slice M3-J2): anyone else gets the reduced panel, name, owner and HP, as for any other player's
//!   structure; an uncovered patch still shows its count to everyone (`core/map.md > SpaceCrystalsPatch > InfoPanel`);
//! - **a map resource**: "Neutral" and its state (`core/map.md > SpaceCrystalsPatch > InfoPanel`, `core/map.md >
//!   SupplyDeliveryStation > InfoPanel`).
//!
//! An object the local player selected through its record (`core/vision.md > Explored Selectability`: a GDO player's
//! SupplyDeliveryStation on Explored tiles) shows as last seen, without CurrentSupplies, and with a placeholder note of
//! how long ago that was; but a GDO player always knows a station's real delivery schedule, so its NextDeliveryTime
//! is the live station's (`core/map.md > SupplyDeliveryStation > InfoPanel > Explored`, design change 0057). A record
//! keeps no Shields (`sc_sim::vision::LastKnown`), so it shows none.
//!
//! The design doesn't say what the InfoPanel shows for two or more objects (the SelectionPanel shows them). Until it
//! does, a placeholder: the ActiveGroup's type, how many objects are in it and how many are selected. The group of a
//! type's unfinished buildings (design change 0185: "as if it were another type") is named "(unfinished)".
//!
//! At its foot, while the pointer is over a command button, the button's hotkey and full name ([`hint`], slice M3-S).

pub mod activity;
pub mod hint;

use bevy::prelude::*;
use sc_sim::defs::Resource;
use sc_sim::economy::Worker;
use sc_sim::vision::LastKnown;
use sc_sim::{Object, ObjectKind, PlayerId, Progress, ResourceState, Sim, TICKS_PER_SECOND, vehicle_deploy};

use super::{LABEL_VH, SectionLabel, TEXT_COLOR, set_text, show_node, text};
use crate::fog::{LocalSight, Sight};
use crate::selection::{ControlStates, Selection};
use crate::sim_driver::LocalPlayer;
use crate::{ClientMode, hud::HudSection};

/// Size of the InfoPanel's title (placeholder).
const TITLE_VH: f32 = 2.2;
/// The activity area's text colour, set apart from the lines above it (placeholder).
const ACTIVITY_COLOR: Color = Color::srgb(0.62, 0.86, 0.66);
/// A station's NextDeliveryTime while it isn't empty: no countdown runs (`core/map.md > SupplyDeliveryStation >
/// InfoPanel`, design change 0057).
pub const NO_DELIVERY: &str = "No delivery scheduled";

/// The InfoPanel's texts.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub enum InfoText {
    /// The object's name.
    Title,
    /// The lines under it.
    Body,
    /// The activity area, under the body: what an own structure is doing ([`activity`]); hidden while empty.
    Activity,
}

/// What the InfoPanel shows: a title, the lines under it, and the activity area's lines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InfoContent {
    pub title: String,
    pub body: Vec<String>,
    /// What the local player's own structure is doing ([`activity::lines`]); empty for anything else.
    pub activity: Vec<String>,
}

/// The InfoPanel's content, under its section label.
pub(super) fn spawn_content(panel: &mut EntityCommands) {
    let hidden = || Node {
        display: Display::None,
        ..default()
    };
    panel.with_children(|panel| {
        panel.spawn((InfoText::Title, text("", TITLE_VH, TEXT_COLOR), hidden()));
        panel.spawn((InfoText::Body, text("", LABEL_VH, TEXT_COLOR), hidden()));
        panel.spawn((InfoText::Activity, text("", LABEL_VH, ACTIVITY_COLOR), hidden()));
        hint::spawn(panel);
    });
}

/// What the InfoPanel shows for `selection`, as the player whose `sight` this is sees it. `None` while nothing is
/// selected, which hides the panel.
pub fn info_text(sim: &Sim, sight: &Sight, selection: &Selection) -> Option<InfoContent> {
    let mut ids = selection.ids();
    let first = ids.next()?;
    if ids.next().is_none() {
        if let Some(object) = sim.object(first).filter(|o| sight.sees(o)) {
            return Some(object_info(sim, sight, Shown::live(sim, object), None));
        }
        let record = sight.remembered_record(first)?;
        let shown = Shown::remembered(sim, sight, record);
        return Some(object_info(sim, sight, shown, Some(record)));
    }
    let group = selection.active_group()?;
    let name = group.kind().def().name;
    // (M6-CM) An Ungroupable type's group is one instance: an own illusion's, its owner reads as one.
    let illusions = !group.instances.is_empty()
        && (group.instances.iter()).all(|&id| sim.object(id).is_some_and(|o| own_illusion(o, sight.player())));
    Some(InfoContent {
        title: match (group.is_unfinished(), illusions) {
            (true, _) => format!("{name} (unfinished)"),
            (false, true) => illusion_name(name),
            (false, false) => name.to_string(),
        },
        body: vec![
            format!("{} in group", group.instances.len()),
            format!("{} selected", selection.len()),
        ],
        activity: Vec::new(),
    })
}

/// What one object's panel is made from: the live object, or the record shown in its place.
struct Shown<'a> {
    kind: ObjectKind,
    owner: Option<PlayerId>,
    hp: Option<f32>,
    /// Its MaxHP: its kind's, a Tunnel's its tier's (a record's the tier last seen, `LastKnown::max_hp`), or while it
    /// transforms the interpolated one (`Object::max_hp`); (slice M5-N1a) an augmented unit's with its Augmentations
    /// (`Object::max_hp_with`).
    max_hp: Option<f32>,
    /// Its Shields and MaxShields, the latter interpolated while it transforms (`Object::max_shields`).
    shields: Option<f32>,
    max_shields: Option<f32>,
    /// (M5-N4a) Its energy and its pool's maximum, in points (`sc_sim::energy::of`), if it has a pool.
    energy: Option<(f32, f32)>,
    resource: Option<ResourceState>,
    /// The live object, when the panel shows it as it is now.
    live: Option<&'a Object>,
}

impl<'a> Shown<'a> {
    fn live(sim: &Sim, object: &'a Object) -> Self {
        Self {
            kind: object.kind,
            owner: object.owner,
            hp: object.hp,
            max_hp: object.max_hp_with(sim.research()),
            shields: object.shields,
            max_shields: object.max_shields(),
            energy: sim.energy_shown(object),
            resource: object.resource.clone(),
            live: Some(object),
        }
    }

    /// `record` as the player whose `sight` this is knows it: as last seen, except a station's NextDeliveryTime for a
    /// GDO player, who always knows the real delivery schedule, whatever it sees (`core/map.md >
    /// SupplyDeliveryStation > InfoPanel > Explored`, design change 0057): the live station's, not frozen at the
    /// last sighting and not extrapolated from it. So the countdown of a station emptied in the fog starts on the
    /// panel when it starts (intended, design change 0058). Anyone else sees the last-known value (no one else can
    /// select a remembered station, `core/vision.md > Explored Selectability`). A station gone from the game (only a
    /// debug removal takes one away) keeps its last-known schedule: a placeholder, the design has no such case.
    fn remembered(sim: &Sim, sight: &Sight, record: &LastKnown) -> Self {
        let mut resource = record.resource.clone();
        if let Some(ResourceState::SupplyStation { next_delivery_in, .. }) = &mut resource
            && sight.is_gdo()
            && let Some(ResourceState::SupplyStation {
                next_delivery_in: live, ..
            }) = sim.object(record.id).and_then(|o| o.resource.as_ref())
        {
            *next_delivery_in = *live;
        }
        Self {
            kind: record.kind,
            owner: record.owner,
            hp: record.hp,
            max_hp: record.max_hp(),
            shields: None,
            max_shields: None,
            energy: None,
            resource,
            live: None,
        }
    }
}

/// `core/entities.md > Object Type > InfoPanel`: what one object's panel shows to the player whose `sight` this is
/// (module docs). From a
/// `record` (an Explored area: `core/map.md > SupplyDeliveryStation > InfoPanel > Explored`), the state last seen
/// without CurrentSupplies, and how long ago that was (placeholder note). A station that isn't empty runs no
/// countdown: no delivery is scheduled (`core/map.md > SupplyDeliveryStation`, the doc's wording).
fn object_info(sim: &Sim, sight: &Sight, shown: Shown, record: Option<&LastKnown>) -> InfoContent {
    let viewer = sight.player();
    let def = shown.kind.def();
    // `core/entities.md > Default InfoPanel for structures` (design change 0105): an own structure shows no owner.
    let own_structure = def.structure.is_some() && shown.owner == Some(viewer);
    let mut body = Vec::new();
    if !own_structure {
        body.push(match shown.owner {
            Some(owner) => sim
                .player(owner)
                .map_or_else(|| format!("Player {}", owner.0), |p| p.name.clone()),
            None => "Neutral".to_string(),
        });
    }
    if let (Some(hp), Some(max)) = (shown.hp, shown.max_hp) {
        // Fractional HP shows rounded up, so a living unit never shows 0.
        body.push(format!("HP {} / {}", hp.ceil(), max.ceil()));
    }
    if let (Some(shields), Some(max)) = (shown.shields, shown.max_shields) {
        // Rounded up as the HP are, so that Shields as full as their maximum show as full.
        body.push(format!("Shields {} / {}", shields.ceil(), max.ceil()));
    }
    if let Some((energy, max)) = shown.energy {
        // Rounded down, unlike the HP: a spell that needs 10 energy can start once the line says 10.
        // (M6-SL) A unit whose attack surges calls its pool its battery (`factions/syndicate/units/laser_battery.md >
        // Battery`: "battery charge").
        let name = if sc_sim::surge::of_kind(shown.kind).is_some() {
            "Battery"
        } else {
            "Energy"
        };
        body.push(format!("{name} {} / {}", energy.floor(), max.floor()));
    }
    match shown.resource {
        Some(ResourceState::CrystalPatch { remaining }) => body.push(format!("Space Crystals: {remaining}")),
        Some(ResourceState::SupplyStation {
            delivery_size,
            delivery_interval,
            current_supplies,
            next_delivery_in,
        }) => {
            if record.is_none() {
                body.push(format!("Supplies: {current_supplies}"));
            }
            body.push(format!("Delivery size: {delivery_size}"));
            body.push(format!("Delivery interval: {}", seconds(delivery_interval)));
            body.push(match next_delivery_in {
                Some(ticks) => format!("Next delivery in {}", seconds(ticks)),
                None => NO_DELIVERY.to_string(),
            });
        }
        None => {}
    }
    // `factions/gdo/economy.md > ExtractionPlate > InfoPanel`: the patch's line, as its own panel has it, for the
    // plate's owner only (design change 0155).
    let owned = shown.live.filter(|o| o.owner == Some(viewer));
    if let Some(remaining) = owned.and_then(|plate| crystals_under(sim, plate)) {
        body.push(format!("Space Crystals: {remaining}"));
    }
    if let Some(worker) = owned.and_then(|o| o.worker) {
        body.extend(worker_lines(sim, worker));
    }
    if let Some((into, progress)) = owned.and_then(vehicle_deploy::under_way) {
        body.push(deploy_line(into, progress));
    }
    if let Some(record) = record {
        body.push(format!(
            "Last seen {} ago",
            seconds(sim.tick().saturating_sub(record.seen))
        ));
    }
    let activity = match shown.live {
        Some(structure) if own_structure => activity::lines(sim, sight, structure),
        _ => Vec::new(),
    };
    InfoContent {
        title: match shown.live.is_some_and(|o| own_illusion(o, viewer)) {
            true => illusion_name(def.name),
            false => def.name.to_string(),
        },
        body,
        activity,
    }
}

/// (M6-CM) Whether `o` is an illusion of `viewer`'s (`sc_sim::mirage`), which only its owner can tell from a Disciple
/// (`factions/cults/units/disciple.md > Spells > Mirage`: "**Seen by enemies**: exactly like a Disciple, on the map and
/// when selected; enemies can't tell them apart").
fn own_illusion(o: &Object, viewer: PlayerId) -> bool {
    o.owner == Some(viewer) && sc_sim::mirage::is_illusion(o)
}

/// (M6-CM) An illusion's name as its owner reads it, from its type's `name` (`factions/cults/units/disciple.md >
/// Spells > Mirage`: "their name reads **"Disciple (illusion)"**").
fn illusion_name(name: &str) -> String {
    format!("{name} (illusion)")
}

/// What one of the local player's own workers carries, and where it delivers it (slice M3-J2): "Carrying 8 Space
/// Crystals", or "Carrying 1 Supply" (slice M4-I), while it carries a load (`factions/colonists/units/drone.md >
/// Gathering`, `factions/syndicate/units/agent.md > Gathering`), and its AssignedDropOff's name while it has one
/// (`factions/colonists/units/drone.md > Assigned Drop-off`). Placeholder lines, and only its owner sees them, as only
/// a structure's owner sees what it is doing (design change 0105; the design doesn't say what a worker's panel shows).
/// Its load shows on its body to everyone (`crate::object_render::LoadMarker`).
fn worker_lines(sim: &Sim, worker: Worker) -> Vec<String> {
    let mut lines = Vec::new();
    if worker.load > 0 {
        lines.push(match (worker.resource, worker.load) {
            (Resource::Crystals, load) => format!("Carrying {load} Space Crystals"),
            (Resource::Supplies, 1) => "Carrying 1 Supply".to_string(),
            (Resource::Supplies, load) => format!("Carrying {load} Supplies"),
        });
    }
    if let Some(node) = worker.drop_off.and_then(|id| sim.object(id)) {
        lines.push(format!("Drop-off: {}", node.def().name));
    }
    lines
}

/// (M6-GA) What one of the local player's own units that deploys into `into` shows (`sc_sim::vehicle_deploy::under_way`;
/// `factions/gdo/units/artillery_rig.md > Modes`: "switching modes takes time"): "Deploying: 50%" into a type that
/// can't move, "Undeploying: 50%" into one that can (`sc_sim::vehicle_deploy::immobile`), its progress in whole percent
/// rounded down, 100% only once complete. Placeholder (not in the design: what a deploying unit's panel shows), only
/// its owner seeing it, as a worker's load.
pub fn deploy_line(into: ObjectKind, progress: Progress) -> String {
    let doing = match vehicle_deploy::immobile(into) {
        true => "Deploying",
        false => "Undeploying",
    };
    format!("{doing}: {}%", progress.percent())
}

/// The Space Crystals left in the patch under `plate`, a structure that mines (`factions/gdo/economy.md >
/// ExtractionPlate > InfoPanel`: "displays remaining Space Crystals in the underlying patch"): in the patch it mines
/// (`Object::extractor`), else in the patch its footprint covers, for a plate that stands on one but mines nothing
/// (one without an owner has no bank to pay). `None` for any other object, and for a plate on bare ground.
fn crystals_under(sim: &Sim, plate: &Object) -> Option<u32> {
    plate.def().structure.as_ref()?.mining?;
    let remaining = |o: &Object| match o.resource {
        Some(ResourceState::CrystalPatch { remaining }) => Some(remaining),
        _ => None,
    };
    match plate.extractor {
        Some(extractor) => sim.object(extractor.patch).and_then(remaining),
        None => {
            let footprint = plate.placement?;
            sim.objects()
                .filter(|o| o.placement.is_some_and(|p| p.overlaps(&footprint)))
                .find_map(remaining)
        }
    }
}

/// A number of ticks as whole seconds, rounded up (placeholder format).
fn seconds(ticks: u32) -> String {
    format!("{} s", ticks.div_ceil(TICKS_PER_SECOND))
}

/// Shows the local player's selection in the InfoPanel, or the section's name while nothing is selected.
pub(super) fn update_info_panel(
    sight: LocalSight,
    mode: Res<ClientMode>,
    player: Res<LocalPlayer>,
    states: Res<ControlStates>,
    mut texts: Query<(&InfoText, &mut Text, &mut Node)>,
    mut labels: Query<(&SectionLabel, &mut Node), Without<InfoText>>,
) {
    if !sight.is_changed() && !states.is_changed() {
        return;
    }
    let info = mode
        .is_game()
        .then(|| info_text(sight.sim(), &sight.get(), states.selection(player.0)))
        .flatten();
    for (label, mut node) in &mut labels {
        if label.0 == HudSection::InfoPanel {
            show_node(&mut node, info.is_none());
        }
    }
    for (which, mut text, mut node) in &mut texts {
        let value = match (&info, which) {
            (None, _) => None,
            (Some(info), InfoText::Title) => Some(info.title.clone()),
            (Some(info), InfoText::Body) => Some(info.body.join("\n")),
            (Some(info), InfoText::Activity) => Some(info.activity.join("\n")).filter(|lines| !lines.is_empty()),
        };
        set_text(&mut text, value.as_deref().unwrap_or(""));
        show_node(&mut node, value.is_some());
    }
}

#[cfg(test)]
mod tests;
