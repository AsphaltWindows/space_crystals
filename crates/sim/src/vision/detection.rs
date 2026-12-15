//! Detection (`systems/mechanics/stealth_and_detection.md > Detection`): a detector reveals to its owner the objects
//! that their own rule hides from them ([`super::Hiding::own`]) while each one's edge is within the detector's
//! DetectionRadius of its centre (`ObjectDef::detection_radius`, measured as sight: `core/vision.md > Visible`). A
//! type whose DetectionRadius is its SightRange (`ObjectDef::detects_to_sight`) detects as far as its eye sees, its
//! research and buffs included ([`radius`]; `factions/syndicate/units/prism.md > Detector`).
//!
//! - **When**: in phase 5f, after the sight ([`Vision::update`]), into each player's revealed objects
//!   (`PlayerVision::detects`), which every reader of the rule asks through [`super::Hiding::of`] until the next
//!   phase 5f. An object that leaves every radius is hidden again from that step on, with no fog delay (the design's
//!   "at once"): a unit attacking it loses it as a target lost from vision.
//! - **Which detectors**: the objects in the world, as sight sources are (the held aren't among the sim's objects),
//!   and complete: not one under construction; each of a type with a DetectionRadius, or holding the Null Chamber exit
//!   buff ([`radius`], `crate::network::services`). And each player's scans under way (`super::scans`), from the phase
//!   5f that stamps one to the one that takes it away (`factions/gdo/structures/radar_station.md`).
//! - **The records**: a player keeps no record of an object hidden from it (`super::memory`). A revealed structure the
//!   player sees is recorded as any; as it hides again its record goes, so that nothing shows it in the fog.
//! - **Derived**: neither hashed nor saved; a load and the vision's invariant build it again from the objects. With no
//!   detector in the game and none revealed, the pass is skipped.
//! - **Sight**: a reveal grants none: a revealed object is Visible to the player where its tiles are
//!   ([`super::PlayerVision::object_box_state`]).

use glam::Vec2;

use super::Vision;
use super::hidden::{Hiding, PlayerSet};
use super::scans::Scan;
use crate::ids::ObjectId;
use crate::map::Map;
use crate::network::services;
use crate::object::Object;
use crate::shape::Shape;
use crate::tech_effects::TechEffects;
use crate::units::gu;

/// A detector in the world, as phase 5f found it.
#[derive(Copy, Clone, Debug)]
pub(super) struct Detector {
    /// Its owner, as `Eye::player`.
    player: usize,
    /// Its centre, where it counts as being (`Object::map_pos`).
    at: Vec2,
    /// Its DetectionRadius, space units.
    radius: f32,
}

impl Detector {
    /// `o`'s detector, if it is one in the world: a complete object with a DetectionRadius ([`radius`]), whose owner is
    /// player `player` of the vision and whose centre is `at` and SightRange `sight` (its eye's).
    pub(super) fn of(o: &Object, player: usize, at: Vec2, sight: f32) -> Option<Self> {
        let radius = radius(o, sight);
        (radius > 0.0 && o.construction.is_none()).then(|| Self {
            player,
            at,
            radius: gu(radius),
        })
    }

    /// Player `player`'s `scan`, a detector at its point of its radius (`super::scans`).
    pub(super) fn scan(player: usize, scan: &Scan) -> Self {
        Self {
            player,
            at: scan.at,
            radius: gu(scan.radius),
        }
    }
}

/// `o`'s DetectionRadius, grid units, 0 if it detects nothing: its type's, or `sight` (its SightRange as its eye has
/// it, `super::sight::range`) for a type whose DetectionRadius is its SightRange (`ObjectDef::detects_to_sight`); or
/// its Null Chamber exit buff's while it holds one and that is larger (`crate::network::services`). Complete or not.
pub(crate) fn radius(o: &Object, sight: f32) -> f32 {
    let def = o.def();
    let own = if def.detects_to_sight {
        sight
    } else {
        def.detection_radius
    };
    own.max(services::detection_radius(o))
}

/// `o`'s DetectionRadius ([`radius`]) with its SightRange as its owner's research `effects` and its buffs make it.
pub(crate) fn radius_with(o: &Object, effects: &TechEffects) -> f32 {
    radius(o, super::sight::range(o, effects))
}

impl Vision {
    /// The players a detector of theirs reveals the object `id` to, as of the last phase 5f.
    pub(crate) fn revealed_to(&self, id: ObjectId) -> PlayerSet {
        (self.players.iter())
            .filter(|p| p.detects(id))
            .fold(PlayerSet::EMPTY, |set, p| set.with(p.id))
    }

    /// Phase 5f, after the sight: each player's revealed objects (module docs) among `objects`, in ascending id order,
    /// from the detectors the sight found ([`Vision::update`]). An object a player's detectors revealed and reveal no
    /// more, while its own rule still hides it from them, takes its record with it.
    pub(super) fn detect<'a>(&mut self, map: &Map, objects: impl Iterator<Item = &'a Object>) {
        if self.detectors.is_empty() && self.players.iter().all(|p| p.detected.is_empty()) {
            return;
        }
        let before: Vec<Vec<ObjectId>> = (self.players.iter_mut())
            .map(|p| std::mem::take(&mut p.detected))
            .collect();
        for o in objects {
            let Some(owner) = Hiding::own(o).hidden_by() else {
                continue;
            };
            let shape = Shape::on_map(o, map);
            for d in &self.detectors {
                let player = &mut self.players[d.player];
                if player.id != owner && player.detected.last() != Some(&o.id) && shape.distance_to(d.at) <= d.radius {
                    player.detected.push(o.id);
                }
            }
            for (player, before) in self.players.iter_mut().zip(&before) {
                let hides = player.id != owner && player.detected.last() != Some(&o.id);
                if hides && before.binary_search(&o.id).is_ok() {
                    player.forget_hidden(o.id);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
