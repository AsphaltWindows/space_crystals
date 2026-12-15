//! What a unit's Augmentations do to its stats (`factions/cults/augmentation.md > Increments`, `> Augmentation
//! Effects`), read through the accessors here: MaxHP ([`Object::max_hp_with`]), top speed ([`Object::movement`],
//! [`Object::max_speed`]) and the weapon ([`augmented`] and [`attack_speed`], which `combat::weapons` applies). The numbers are data
//! (`defs::CultsRules::augmentation`); a unit's net increments are derived from them and its owner's levels whenever a
//! stat is read, never stored ([`Increments`]). A unit without an Augmentation reads its kind's stats unchanged, at the
//! cost of one branch. The same accessors multiply in an Inspire's top speed and faster attack
//! (`crate::buffs::movement_speed`, `crate::buffs::attack_speed`), and the sludge's slow lowers the top speeds
//! (`crate::patches::speed_factor`): a unit without an Augmentation nor a buff reads its kind's.

use super::{Augmentation, Levels, Research};
use crate::buffs;
use crate::combat::attack_speed::SpeedFactor;
use crate::defs::{AttackAttrs, Augmentable, MovementAttrs, ObjectKind};
use crate::object::Object;
use crate::patches;
use crate::ruleset::rules;
use crate::transform;

/// A unit's net increments of each kind (`factions/cults/augmentation.md > Increments`): Constitution and Metabolism,
/// either of which can be negative. Also a row of the effects table (`defs::AugmentationTable`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Increments {
    pub constitution: i32,
    pub metabolism: i32,
}

impl Increments {
    /// None of either: a unit without an Augmentation.
    pub const NONE: Increments = Increments::new(0, 0);

    pub const fn new(constitution: i32, metabolism: i32) -> Self {
        Self {
            constitution,
            metabolism,
        }
    }
}

impl Augmentation {
    /// Its net increments at `levels` (`factions/cults/augmentation.md > Augmentation Effects`): each Augmentation's
    /// row at its own line's level, and a unit with both sums their effects (both at no research: one increment of
    /// each).
    pub fn increments(self, levels: Levels) -> Increments {
        let table = &rules().factions.cults.augmentation;
        let rows = [
            (
                self.constitution,
                table.enhanced_constitution[levels.constitution.index()],
            ),
            (self.metabolism, table.improved_metabolism[levels.metabolism.index()]),
        ];
        let had = rows.into_iter().filter(|&(has, _)| has).map(|(_, row)| row);
        had.fold(Increments::NONE, |sum, row| {
            Increments::new(sum.constitution + row.constitution, sum.metabolism + row.metabolism)
        })
    }
}

/// How units of `kind` take Augmentations (`UnitDef::augmentable`); `None` for a kind that can't be augmented.
fn augmentable(kind: ObjectKind) -> Option<Augmentable> {
    kind.def().unit.as_ref()?.augmentable
}

/// Whether units of `kind` can be augmented (`factions/cults/augmentation.md > Eligibility`: the four Cults infantry
/// types): a unit keeps its Augmentations through a change to such a kind, and loses them through a change to any
/// other.
pub fn is_augmentable(kind: ObjectKind) -> bool {
    augmentable(kind).is_some()
}

// The loops of phases 5a, 5d and 5e read every unit's stats: a unit without an Augmentation costs them a branch, its
// kind's numbers read by reference ([`Object::movement_ref`], `combat::weapons`), and an augmented unit's amounts
// are worked out out of line ([`augmented_increments`]). The hints keep the release build's split into codegen units
// from leaving the calls out of line (`docs/architecture/object-model-state.md > Object model > Augmented stats`).
impl Object {
    /// Its net increments ([`Increments`]): its Augmentations' at its owner's current levels
    /// (`Research::levels`), none for a kind that can't be augmented.
    #[inline]
    pub fn increments(&self, research: Research) -> Increments {
        match self.augmentation.is_none() {
            true => Increments::NONE,
            false => augmented_increments(self, research),
        }
    }

    /// Its MaxHP: [`Object::max_hp`]'s with its Augmentations' ([`max_hp_of`]) and its owner's technologies'
    /// (`tech_effects::max_hp`). The MaxHP that a unit's HP stays within and that its HP bar and panel show. `None` for
    /// an indestructible object.
    #[inline]
    pub fn max_hp_with(&self, research: Research) -> Option<f32> {
        let max = max_hp_of(self.max_hp()?, self.increments(research));
        Some(max + crate::tech_effects::max_hp(self, research))
    }

    /// Its movement numbers: its kind's with its Augmentations' top speed ([`movement_of`]). `None` for an
    /// object that isn't a unit.
    #[inline]
    pub fn movement(&self, research: Research) -> Option<MovementAttrs> {
        self.movement_ref(research, &mut None).copied()
    }

    /// Its movement numbers ([`Object::movement`]) by reference: its kind's own without an Augmentation, a buff or an
    /// owner whose technologies change accelerations (`Research::may_accelerate`), else made in `slot`. What phase 5d
    /// moves it by, with nothing copied for a unit without one.
    #[inline]
    pub fn movement_ref<'a>(
        &self,
        research: Research,
        slot: &'a mut Option<MovementAttrs>,
    ) -> Option<&'a MovementAttrs> {
        let movement = &self.def().unit.as_ref()?.movement;
        match self.augmentation.is_none()
            && self.buffs.is_empty()
            && !research.may_accelerate(self.owner.or(self.kept_research))
        {
            true => Some(movement),
            false => Some(augmented_movement(self, movement, research, slot)),
        }
    }

    /// Its top speed, space units per tick, before its mode's `Mover::speed_factor` ([`Object::movement`]'s
    /// `MovementAttrs::max_speed`); 0 for an object that isn't a unit.
    #[inline]
    pub fn max_speed(&self, research: Research) -> f32 {
        (self.movement_ref(research, &mut None)).map_or(0.0, |movement| movement.max_speed())
    }
}

/// The movement numbers of `o`, which has an Augmentation, a buff or an owner whose technologies change accelerations,
/// from its kind's `movement`, made in `slot` ([`Object::movement_ref`]): its owner's research's accelerations
/// (`tech_effects::accelerated`), then its Augmentations' factor ([`metabolism_speed`]) and its Inspire's after it
/// (`crate::buffs::movement_speed`), one factor on its top speed (`systems/combat.md > AttackSpeed`), as [`faster`]
/// raises it; then the sludge's slow on the whole, as [`slower`] lowers it.
#[inline(never)]
fn augmented_movement<'a>(
    o: &Object,
    movement: &MovementAttrs,
    research: Research,
    slot: &'a mut Option<MovementAttrs>,
) -> &'a MovementAttrs {
    let movement = crate::tech_effects::accelerated(*movement, research, o.owner.or(o.kept_research), o.kind);
    let factor = metabolism_speed(o.increments(research)).times(buffs::movement_speed(o, research));
    let movement = match factor.is_one() {
        true => movement,
        false => faster(movement, factor),
    };
    let factor = patches::speed_factor(o);
    slot.insert(if factor == 1.0 {
        movement
    } else {
        slower(movement, factor)
    })
}

/// The net increments of `o`, which has an Augmentation ([`Object::increments`]): none for a kind that can't be
/// augmented.
#[inline(never)]
fn augmented_increments(o: &Object, research: Research) -> Increments {
    match is_augmentable(o.kind) {
        true => o.augmentation.increments(research.levels_of(o)),
        false => Increments::NONE,
    }
}

/// The MaxHP `max` of an augmentable unit with net `increments`: "+10 MaxHP" per Constitution increment
/// (`factions/cults/augmentation.md > Increments`, armed or not). `max` itself with none.
#[inline]
pub(crate) fn max_hp_of(max: f32, increments: Increments) -> f32 {
    match increments.constitution {
        0 => max,
        constitution => max + constitution as f32 * rules().factions.cults.augmentation.increments.max_hp,
    }
}

/// The speed factor of net `increments`' Metabolism (`factions/cults/augmentation.md > Increments`, `systems/combat.md
/// > AttackSpeed`): the increment's percent per net increment, added up. Every augmentable unit's movement speed, and an
/// unarmed one's attack speed ([`attack_speed`]).
#[inline]
pub(crate) fn metabolism_speed(increments: Increments) -> SpeedFactor {
    match increments.metabolism {
        0 => SpeedFactor::ONE,
        metabolism => {
            let percent = rules().factions.cults.augmentation.increments.speed_percent;
            SpeedFactor::percent(i64::from(metabolism) * i64::from(percent))
        }
    }
}

/// The movement numbers `movement` of an augmentable unit with net `increments`: its MaxSpeed times their Metabolism
/// factor ([`metabolism_speed`], armed or not), before its mode's `Mover::speed_factor`. `movement` itself with none.
#[cfg(test)]
pub(crate) fn movement_of(movement: MovementAttrs, increments: Increments) -> MovementAttrs {
    match metabolism_speed(increments) {
        factor if factor.is_one() => movement,
        factor => faster(movement, factor),
    }
}

/// `movement` with its top speed times `factor`, unrounded (`systems/combat.md > AttackSpeed`); a stride its cycle
/// shortened to match, its steps kept ([`quicker_stride`]). Every augmentable kind walks in strides
/// (`augmentation/tests.rs`). For the others, **Placeholder (not in the design: no such kind
/// can be augmented)**: the field that is their MaxSpeed, the forward one alone for a fixed turn radius, and for a
/// model with momentum the thrust that balances its drag at the new top speed.
#[inline(never)]
fn faster(movement: MovementAttrs, factor: SpeedFactor) -> MovementAttrs {
    let mut movement = movement;
    let extra = factor.of(movement.max_speed()) - movement.max_speed();
    match &mut movement {
        MovementAttrs::TurnRate { max_speed, .. }
        | MovementAttrs::SpeedTurnRadius { max_speed, .. }
        | MovementAttrs::Glider { max_speed, .. } => *max_speed = factor.of(*max_speed),
        MovementAttrs::FixedTurnRadius { forward_max_speed, .. } => *forward_max_speed = factor.of(*forward_max_speed),
        MovementAttrs::Drag {
            forward_acceleration,
            drag_ratio,
            ..
        } => *forward_acceleration += extra * *drag_ratio,
        MovementAttrs::Stride {
            max_speed,
            stride_cycle,
            ..
        } => quicker_stride(max_speed, stride_cycle, factor.of(*max_speed)),
    }
    movement
}

/// A StrideMovement unit's stride played faster or slower to `max_speed`: its cycle shortened or lengthened in
/// proportion, its steps the same length (`systems/units.md > StrideMovement > Rules`).
fn quicker_stride(max_speed: &mut f32, stride_cycle: &mut f32, to: f32) {
    if to > 0.0 {
        *stride_cycle *= *max_speed / to;
    }
    *max_speed = to;
}

/// `movement` with every top speed of its model times `factor` (`crate::patches::speed_factor`): forward and,
/// for the models that back up, in reverse; a Glider's least speed too, which stays below its top one; and for a model
/// with momentum its thrusts, whose balance with its drag is its top speed. Its accelerations and its turning are its
/// own, but where the model turns by its speed (a tracked unit's spin, from its treads' top speed).
#[inline(never)]
fn slower(movement: MovementAttrs, factor: f32) -> MovementAttrs {
    let mut movement = movement;
    match &mut movement {
        MovementAttrs::TurnRate { max_speed, .. } => *max_speed *= factor,
        MovementAttrs::Stride {
            max_speed,
            stride_cycle,
            ..
        } => quicker_stride(max_speed, stride_cycle, *max_speed * factor),
        MovementAttrs::FixedTurnRadius {
            forward_max_speed,
            reverse_max_speed,
            ..
        }
        | MovementAttrs::SpeedTurnRadius {
            max_speed: forward_max_speed,
            reverse_max_speed,
            ..
        } => {
            *forward_max_speed *= factor;
            *reverse_max_speed *= factor;
        }
        MovementAttrs::Drag {
            forward_acceleration,
            omni_directional_acceleration,
            ..
        } => {
            *forward_acceleration *= factor;
            *omni_directional_acceleration *= factor;
        }
        MovementAttrs::Glider {
            idle_speed, max_speed, ..
        } => {
            *idle_speed *= factor;
            *max_speed *= factor;
        }
    }
    movement
}

/// `attrs`, the weapon that `o` holds (`combat::weapons`), as its Augmentations make its Damage
/// (`factions/cults/augmentation.md > Increments`): an unarmed unit's (the Recruit's) melee Damage rises by one per net
/// Constitution increment; no floor, so an Improved Metabolism Level 2 Recruit's Damage is 0, and each hit does the
/// minimum. Its attack speed is [`attack_speed`]'s. An armed unit's is its kind's, as is that of every unit without an
/// Augmentation. So is a weapon borrowed from another kind (`factions/cults/structures/garrison.md`): only the unit's
/// own attack, its kind's, takes the effects.
pub(crate) fn augmented(o: &Object, attrs: &AttackAttrs, research: Research) -> AttackAttrs {
    match takes_effects(o, attrs) {
        true => unarmed_weapon(attrs, o.increments(research)),
        false => *attrs,
    }
}

/// The attack-speed factor of `o`'s Augmentations on `attrs`, the weapon it holds (`systems/combat.md >
/// AttackSpeed`): an unarmed unit's own attack takes its Metabolism's ([`metabolism_speed`]), as [`augmented`] says
/// which; 1 for every other.
pub(crate) fn attack_speed(o: &Object, attrs: &AttackAttrs, research: Research) -> SpeedFactor {
    match takes_effects(o, attrs) {
        true => metabolism_speed(o.increments(research)),
        false => SpeedFactor::ONE,
    }
}

/// Whether `attrs` is the own attack of `o`, an augmented unarmed unit ([`augmented`]).
fn takes_effects(o: &Object, attrs: &AttackAttrs) -> bool {
    if o.augmentation.is_none() || !augmentable(o.kind).is_some_and(|how| how.unarmed) {
        return false;
    }
    o.def().unit.is_some() && crate::combat::weapons_of(o.kind).iter().any(|own| own == attrs)
}

/// The weapon `attrs` of an unarmed unit with net `increments`, its Damage ([`augmented`]).
pub(super) fn unarmed_weapon(attrs: &AttackAttrs, increments: Increments) -> AttackAttrs {
    let effects = rules().factions.cults.augmentation.increments;
    AttackAttrs {
        damage: attrs.damage + increments.constitution as f32 * effects.melee_damage,
        ..*attrs
    }
}

/// A unit's HP `hp` when its Augmentations take its MaxHP from `before` to `after`
/// (`factions/cults/augmentation.md > Increments`). Every change of a unit's Augmentations or of its owner's levels
/// takes its HP this way: `DebugCommand::SetAugmentation` now ([`set`]), the Altar and the Temple's research later.
/// - Up follows `transform`'s rule (`transform::follow_max`); down, the two parts: a transformation's maximum takes the
///   HP down with it, the damage staying.
///
/// No floors apply to the results, and an augmentation never kills: a unit's MaxHP stays above 0
/// (`augmentation/tests.rs`).
pub fn follow_max(hp: f32, before: f32, after: f32) -> f32 {
    if after >= before {
        transform::follow_max(hp, before, after)
    } else {
        hp.min(after)
    }
}

/// `o`'s Augmentations become `augmentation` (`Object::augmentation`), its HP following its MaxHP by the rule
/// ([`follow_max`]); none for a kind that can't be augmented, which keeps none. The debug command can take one away,
/// which the game never does: **Placeholder (not in the design, and none is lost but with the unit or into a
/// vehicle)**, its MaxHP then going up or down by the same rule.
pub(crate) fn set(o: &mut Object, augmentation: Augmentation, research: Research) {
    if !is_augmentable(o.kind) {
        return;
    }
    let before = o.max_hp_with(research);
    o.augmentation = augmentation;
    if let (Some(hp), Some(before), Some(after)) = (o.hp, before, o.max_hp_with(research)) {
        o.hp = Some(follow_max(hp, before, after));
    }
}
