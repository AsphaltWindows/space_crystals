//! What a hit does — `systems/combat.md > SingleTargetDamage`, `> DamageModifierOrder`, `> DirectionalArmor`,
//! `> MinimumDamage`, `> Shields > Shield Damage Resolution` — and the tick's list of hits, applied together.
//!
//! **Shields** are resolved when a hit is applied, not when it is fired: the shot puts the attack's Damage on the list
//! with what the target's armour and position make of it ([`Hit`]), and [`apply`] takes the target's Shields as the
//! hits before it in the list left them ([`resolve`]). So the second of two hits in a tick meets the Shields the first
//! one left.
//!
//! **Shroud** (`crate::shroud`): before the list is applied, the hits on objects under a cloud from outside it go
//! into the cloud's buffer instead ([`absorb`]), single hits and area shares alike, and the buffers due are released as
//! area hits over their clouds ([`release`]), on the list after the tick's own. Where each attack leaves from, which
//! says whether it comes from under the cloud, its hits' [`Origins`] tell. With no cloud, nothing of this runs.

use std::collections::BTreeMap;

use glam::Vec2;

use super::area::{self, hits_domain};
use super::targeting::Targets;
use crate::augmentation::Research;
use crate::defs::{AttackAttrs, Falloff, TargetDomain};
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::map::Map;
use crate::math::{self, PI};
use crate::mirage;
use crate::network::services;
use crate::object::Object;
use crate::ruleset::rules;
use crate::shroud::Clouds;
use crate::shroud::lattice::Union;
use crate::toggle;
use crate::units::{Tick, TilePos, gu};
use crate::vision::{Hiding, Vision};

/// One attack's effect on its target, waiting on the tick's list until every unit has acted: the attack's Damage, and
/// the target's modifiers as the shot found them (`systems/combat.md > DamageModifierOrder`), for [`resolve`]. A
/// single-target hit ([`Hit::single`]), or one object's share of an area attack (`super::area::strike`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Hit {
    pub attacker: ObjectId,
    pub target: ObjectId,
    /// The attack's Damage, before any modifier: what the target's Shields take; of an area attack, the target's damage
    /// share.
    pub damage: f32,
    /// The product of the pre-armor multipliers on hits against the target (step 1, [`pre_armor_multiplier`]).
    pub pre_armor: f32,
    /// The armour step 2 subtracts: the target's PointArmor, or its effective FullArmor for an area attack's share
    /// (`systems/combat.md > AoEDamage`).
    pub armor: f32,
    /// The DirectionalArmor multiplier, from where the attacker stands, or from an area attack's centre (step 3,
    /// [`directional_multiplier`]); 1 for a target without directional armour.
    pub directional: f32,
    /// Step 4's floor: MinimumDamage, or MinimumDamage × the overlap fraction for an area attack's share
    /// (`systems/combat.md > MinimumDamage > AoE`).
    pub minimum: f32,
}

impl Hit {
    /// A single-target hit (`systems/combat.md > SingleTargetDamage`): the whole Damage, against the target's
    /// PointArmor, with the MinimumDamage.
    pub fn single(
        attacker: ObjectId,
        target: ObjectId,
        damage: f32,
        pre_armor: f32,
        point_armor: f32,
        directional: f32,
    ) -> Self {
        Self {
            attacker,
            target,
            damage,
            pre_armor,
            armor: point_armor,
            directional,
            minimum: rules().tuning.combat.minimum_damage,
        }
    }
}

/// What a hit takes from its target ([`resolve`]).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Taken {
    /// Shields lost.
    pub shields: f32,
    /// HP lost.
    pub hp: f32,
}

/// Damage by distance (`systems/mechanics/damage_by_distance.md > Parameters, Smooth falloff, Point-blank`): the damage
/// before armour of a hit of `attrs`, whose falloff is `falloff`, across `distance` space units, from the attacker's
/// centre to the target's shape as its Range is measured (`systems/combat.md > Range Measurement`). It is the attack's
/// Damage (its MaxDamage) at any distance up to `point_blank`, the attacker's own extent toward the target
/// ([`crate::shape::Shape::extent_toward`]); from there on, linear, down to MinDamage at the base Range, the def's
/// without the ElevationModifier, rounded down; beyond that Range it is MinDamage. A distance computed in `f32` that
/// misses by a hair still counts as reached: a target touching the attacker takes its MaxDamage, and 5.9999 rounds down
/// to 6, not 5.
pub fn falloff_damage(attrs: &AttackAttrs, falloff: Falloff, point_blank: f32, distance: f32) -> f32 {
    /// A technical slack, far above the error of a distance in `f32` and far below a space unit or a point of damage.
    const SLACK: f32 = 1e-3;
    let range = gu(attrs.range);
    if distance >= range {
        return falloff.min_damage;
    }
    if distance <= point_blank + SLACK {
        return attrs.damage;
    }
    let near = 1.0 - (distance - point_blank) / (range - point_blank);
    (falloff.min_damage + (attrs.damage - falloff.min_damage) * near + SLACK).floor()
}

/// `systems/combat.md > SingleTargetDamage`: `max((Damage × pre-armor multipliers − PointArmor) × directional
/// multiplier, MinimumDamage)`, in the order of `> DamageModifierOrder`. HP is fractional (`> MinimumDamage`), so
/// nothing is rounded. The HP a hit takes from a target without Shields ([`resolve`]).
pub fn hit_damage(damage: f32, pre_armor: f32, point_armor: f32, directional: f32) -> f32 {
    hp_damage(
        damage,
        pre_armor,
        point_armor,
        directional,
        rules().tuning.combat.minimum_damage,
    )
}

/// Steps 1 to 4 of `> DamageModifierOrder` on `damage`, with `armor` as step 2's and `minimum` as step 4's floor.
fn hp_damage(damage: f32, pre_armor: f32, armor: f32, directional: f32, minimum: f32) -> f32 {
    ((damage * pre_armor - armor) * directional).max(minimum)
}

/// What `hit` takes from a target with `shields` (its current Shields; `None` for an object without them, which takes
/// [`hit_damage`]). `> Shields > Shield Damage Resolution`: the Shields take it first; when it exceeds the Shields, the
/// overflow goes through the steps of `> DamageModifierOrder`, with the minimum `min(MinimumDamage, overflow)`. The
/// pre-armor multipliers and the directional one touch the overflow only, never the Shields.
///
/// An area attack's share goes the same way, its share in place of the Damage, its effective FullArmor in place of the
/// PointArmor and its own minimum (`systems/combat.md > AoEDamage`, `super::area`).
pub fn resolve(hit: &Hit, shields: Option<f32>) -> Taken {
    let Some(shields) = shields else {
        return Taken {
            shields: 0.0,
            hp: hp_damage(hit.damage, hit.pre_armor, hit.armor, hit.directional, hit.minimum),
        };
    };
    let absorbed = hit.damage.min(shields).max(0.0);
    let overflow = hit.damage - absorbed;
    let hp = if overflow > 0.0 {
        let minimum = hit.minimum.min(overflow);
        hp_damage(overflow, hit.pre_armor, hit.armor, hit.directional, minimum)
    } else {
        0.0
    };
    Taken { shields: absorbed, hp }
}

/// `systems/combat.md > DamageModifierOrder` 1: the product of the pre-armor multipliers on hits against `o` where
/// it stands, from every direction. Built so far:
/// - the RuggedTerrainDefenseBonus (`systems/units.md > LightInfantry`): the bonus's fraction of the damage is taken
///   off while the unit's centre is on a Rugged tile (a placeholder reading: the design doesn't say which tile counts
///   for a unit standing on several);
/// - the Peacekeeper's raised Riot Shield (`factions/gdo/units/peacekeeper.md > Riot Shield`)
///   (`toggle::damage_factor`);
/// - the Null Chamber exit buff (`factions/syndicate/structures/null_chamber.md > Insight (the Null Chamber exit
///   buff)`; `network::services::damage_factor`), 0.8 while the unit holds it and its owner has the technology that
///   unlocks it, at `research`.
pub fn pre_armor_multiplier(map: &Map, o: &Object, research: Research) -> f32 {
    let bonus = o
        .def()
        .unit
        .as_ref()
        .and_then(|unit| unit.rugged_terrain_defense_bonus)
        .filter(|_| {
            map.tile_preset(TilePos::containing(o.pos))
                .is_some_and(|preset| preset.rugged)
        });
    bonus.map_or(1.0, |bonus| 1.0 - bonus) * toggle::damage_factor(o) * services::damage_factor(o, research)
}

/// `systems/combat.md > DirectionalArmor`: the multiplier on a hit against a unit facing `facing`, from an attack
/// source in direction `to_source` from it. Front within ±45° of the facing, rear within ±45° of directly behind,
/// sides between; a source exactly on a boundary counts as front or rear (a placeholder reading: the design doesn't
/// say), and one right on top of the unit as side-on (`systems/combat.md > DirectionalArmor`).
pub fn directional_multiplier(facing: f32, to_source: Vec2) -> f32 {
    if to_source == Vec2::ZERO {
        return rules().tuning.combat.directional_side;
    }
    let off = math::wrap_angle(math::vector_angle(to_source) - facing).abs();
    if off <= rules().tuning.combat.directional_half_arc {
        rules().tuning.combat.directional_front
    } else if off >= PI - rules().tuning.combat.directional_half_arc {
        rules().tuning.combat.directional_rear
    } else {
        rules().tuning.combat.directional_side
    }
}

/// Applies the tick's `hits`, in their order (attacker id order), each to the Shields and the HP its target has
/// then ([`resolve`]), then finds the dead: every object a hit brought to 0 HP or less. All hits count, including
/// those on a target an earlier hit in the list has already killed. Returns the dead in id order, for the removal
/// path. An illusion loses twice the HP ([`mirage::damage_taken`]), which its `SimEvent::Hit` says.
pub(super) fn apply(
    objects: &mut BTreeMap<ObjectId, Object>,
    hits: &[Hit],
    vision: &Vision,
    events: &mut Vec<SimEvent>,
) -> Vec<ObjectId> {
    let mut struck = Vec::new();
    for hit in hits {
        let Some(o) = objects.get_mut(&hit.target) else {
            continue;
        };
        // A unit in stasis takes nothing (`crate::stasis`): the hit lands and does nothing.
        if crate::stasis::holds(o) {
            continue;
        }
        // An illusion's double damage (`crate::mirage`): the HP the hit takes, after every step of `systems/combat.md >
        // DamageModifierOrder`, a release's share too.
        let factor = mirage::damage_taken(o);
        let Object {
            hp: Some(hp), shields, ..
        } = o
        else {
            continue;
        };
        let taken = resolve(hit, *shields);
        if let Some(shields) = shields {
            *shields -= taken.shields;
        }
        let lost = taken.hp * factor;
        *hp -= lost;
        struck.push(hit.target);
        events.push(SimEvent::Hit {
            attacker: hit.attacker,
            target: hit.target,
            damage: lost,
            shield_damage: taken.shields,
        });
    }
    struck.sort_unstable();
    struck.dedup();
    struck.retain(|id| objects.get(id).and_then(|o| o.hp).is_some_and(|hp| hp <= 0.0));
    for id in &struck {
        if let Some(o) = objects.get(id) {
            events.push(SimEvent::Died {
                id: o.id,
                kind: o.kind,
                owner: o.owner,
                pos: o.pos,
                hiding: Hiding::of(o, vision),
            });
        }
    }
    struck
}

/// Where each attack whose hits are on a tick's list leaves from (`super::phases::Shooter::muzzle`: a unit's centre, a
/// structure's, the footprint's edge for a unit firing from inside a building; a projectile's launch point,
/// `super::Projectile::from`), for the Shroud's absorption ([`absorb`]): one fired from under the cloud isn't absorbed
/// (`factions/cults/units/disciple.md > Spells > Shroud`), and a projectile is judged by its position at launch. Kept
/// only while there is a cloud: for each attack, the place on the list of its first hit and its point; its hits run up
/// to the next attack's first.
#[derive(Debug, Default)]
pub(super) struct Origins(Option<Vec<(usize, Vec2)>>);

impl Origins {
    /// Kept if `keep` (while there is a cloud), else nothing.
    pub(super) fn new(keep: bool) -> Self {
        Self(keep.then(Vec::new))
    }

    /// The attack whose hits go on the list from its place `first` on leaves from `at`.
    pub(super) fn mark(&mut self, first: usize, at: Vec2) {
        if let Some(list) = &mut self.0 {
            list.push((first, at));
        }
    }

    /// `other`'s attacks, whose hits now follow on the list from its place `offset` on.
    pub(super) fn append(&mut self, other: Origins, offset: usize) {
        if let (Some(list), Some(other)) = (&mut self.0, other.0) {
            list.extend(other.into_iter().map(|(first, at)| (first + offset, at)));
        }
    }

    /// Where the attack of the hit at `index` on the list leaves from, if kept.
    fn of(&self, index: usize) -> Option<Vec2> {
        let list = self.0.as_ref()?;
        let next = list.partition_point(|&(first, _)| first <= index);
        list.get(next.checked_sub(1)?).map(|&(_, at)| at)
    }
}

/// The Shroud's absorption (`crate::shroud`; `factions/cults/units/disciple.md > Spells > Shroud`): each hit of the
/// tick's list `hits` whose target is under a cloud of `clouds`, by its centre, goes into that cloud's buffer, its raw
/// damage (the attack's Damage, or an area attack's share, before any modifier), and leaves the list, unless its attack
/// leaves from under the same cloud (`origins`: from under the target's own cloud). Only a target that a
/// Ground area attack hits (`area::hits_domain`), whose hits only an anti-ground attack makes, a Ground or a Universal
/// one, is absorbed: hits on a Sparrow under a cloud land in full (`tests/air/shroud.rs`). `targets` is phase 5e's
/// snapshot, where the hits found them. Returns the hits absorbed, in their order, whose attackers their targets'
/// owners still learn of.
pub(super) fn absorb(
    clouds: &mut Clouds,
    hits: &mut Vec<Hit>,
    origins: &Origins,
    targets: &Targets,
    tick: Tick,
) -> Vec<Hit> {
    let mut absorbed = Vec::new();
    let mut index = 0;
    hits.retain(|hit| {
        let at = index;
        index += 1;
        let Some(t) = targets.get(hit.target) else {
            return true;
        };
        if !hits_domain(TargetDomain::Ground, t.domain) {
            return true;
        }
        let Some(cloud) = clouds.over(t.pos) else {
            return true;
        };
        if origins.of(at).is_some_and(|from| clouds.covers(cloud, from)) {
            return true;
        }
        clouds.absorb(cloud, hit.damage, tick);
        absorbed.push(*hit);
        false
    });
    absorbed
}

/// The Shroud's releases in phase 5e of `tick` (`crate::shroud::Clouds::take_releases`): each buffer due is released,
/// over its cloud's circles (as it was, for a cloud that ended). The hits go on `hits`, one for each object of
/// `targets` that a Ground area attack hits with a part of its shape under the cloud, under the AoE rules
/// (`area::share`: the share, the effective FullArmor and the minimum by the part under it). The areas are counted on
/// the lattice, an object's the points its shape covers (`Union::overlap_shape`). Each release is a
/// [`SimEvent::ShroudReleased`] ahead of its hits, whose attacker is the cloud's first member: none of the releases
/// reveals anyone.
pub(super) fn release(
    clouds: &mut Clouds,
    targets: &Targets,
    tick: Tick,
    hits: &mut Vec<Hit>,
    events: &mut Vec<SimEvent>,
) {
    for cloud in clouds.take_releases(tick) {
        let union = Union::of(&cloud.members);
        let (Some(first), points) = (cloud.members.first(), union.count()) else {
            continue;
        };
        if points == 0 || cloud.buffer <= 0.0 {
            continue;
        }
        events.push(SimEvent::ShroudReleased {
            circles: cloud.circles(),
            damage: cloud.buffer,
        });
        for t in targets.all() {
            if !hits_domain(TargetDomain::Ground, t.domain) {
                continue;
            }
            let (inside, total) = union.overlap_shape(&t.shape);
            if inside == 0 || total == 0 {
                continue;
            }
            let (inside, total, under) = (inside as f32, total as f32, points as f32);
            let mut hit = area::share(first.id, t, cloud.buffer, inside, total, under, 1.0);
            // The lattice counts points, not su²: the armour is its FullArmor, from its shape's area, by the fraction
            // of the shape under the cloud. A rectangle along the axes is its own box, its area by the box's sides.
            let whole = if t.shape.axis_aligned() {
                let (lo, hi) = t.shape.bounds();
                (hi.x - lo.x) * (hi.y - lo.y)
            } else {
                t.shape.area()
            };
            hit.armor = area::full_armor(t.point_armor, whole) * (inside / total);
            hits.push(hit);
        }
    }
}

#[cfg(test)]
mod tests;
