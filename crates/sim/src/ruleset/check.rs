//! The numbers of a ruleset within what the game is made for ([`Ruleset::check`]), so that a data file's tuning
//! (`DebugCommand::SetRules`) can't stop the game: a number may change, but not to one that a count, a division or a
//! timer of the sim isn't made for. The gate refuses the rules otherwise (`Reject::RulesInvalid`). Two rules, for rules
//! of the built-in rules' structure (`Ruleset::structural_diff`, which the gate checks first):
//!
//! - **Every number keeps its sign**, one rule for every number: one the built-in rules
//!   have positive stays positive (a speed, a cost, a time, a radius, a capacity, a MaxHP, a tunable's step or count),
//!   one they have at 0 may grow but not go negative (an immobile kind's speed of 0; an armour of 0), and one they have
//!   negative stays negative. So a zero speed of a unit that moves, a zero time or a zero lattice step is refused, as
//!   `defs/tests.rs` asserts of the built-in defs ("max speed", the recipes' frames, the projectiles' speed, the areas'
//!   radii), and so is a negative cost.
//! - **The bounds `defs/tests.rs` asserts** beyond the sign: a recipe or a technology takes at most [`LONGEST_RECIPE`]
//!   ticks, its progress counted in fixed point (`crate::construction`); a technology keeps its place in its line
//!   (`core/tech_and_research.md > Research Prerequisites`): its `line` the line that lists it, its `level` its place
//!   there (0 for a one-off), its `requires` the previous level, and a structure type offers it
//!   (`StructureDef::research`), so that no level is out of reach or out of order, and so is a toggle's Tech gate
//!   (`ModeToggleDef::gate`), so that the gated press is in reach; a technology's effects (`crate::tech_effects`) have
//!   ratios of nonzero terms and name kinds that do their job (`Job::done_by`: a repair price, a repairer), or add a
//!   finite count of grid units, 0 or more, to kinds that have the stat (a sight to kinds with a SightRange above 0, a
//!   leash to kinds on one, a Range to armed kinds, an armour to destructible ones), and an acceleration's factor names
//!   kinds that move by drag; a Recruitment Area covers its building and stays within [`WIDEST_RECRUITMENT_AREA`] tiles
//!   a side; an air unit's SeparationRadius is longer than its Silhouette's longer side; a default rally point lies out
//!   of its building (`ProductionDef::default_rally`, which isn't structure, so the signs don't take it); a stock's
//!   purchase takes at most [`LONGEST_RECIPE`] ticks, as a recipe, and a unit starts with at most its stock's max
//!   (`UnitDef::stock`); so does an aircraft's rise and descent at an air door (`UnitDef::air_door_ticks`), counted in
//!   fixed point as well (`Mover::rise`, `orders::state::Enter::descent`); a Null Chamber turn (`ChamberDef::turn`, in
//!   seconds, counted in ticks in fixed point: `network::Service::chamber`); and a vehicle deploy
//!   (`UnitDef::vehicle_deploy`, `crate::vehicle_deploy`); and an aircraft's landing and take-off at an Airfield
//!   (`AirfieldDef::landing_ticks`) and its rearm of a round (`AmmoDef::rearm_ticks_per_ammo`), counted in fixed point
//!   as well (`crate::landing`). An Airfield has a landing slot for each of its assignments, so its capacity is at most
//!   [`LANDING_SLOTS`], the slots of the placeholder layout (`landing::slots`), which lie inside its footprint
//!   (`AirfieldDef::slot_offset_su`). A tank holds at most [`LARGEST_TANK`] units of charge, counted in fixed point
//!   (`crate::patches`), refilled by a service alone (`Refill::Service`, the one refill of a tank:
//!   `network::services`), and a field's slow takes less than the whole of a unit's speed (`SlowDef::by`), so that a
//!   unit in sludge still moves out of it. An aircraft's own landing and take-off on a spot take at most
//!   [`LONGEST_RECIPE`] ticks (`LandingDef`), counted in fixed point as at an Airfield (`crate::landing`), and a Supply
//!   Tower's spot lies inside its footprint (`SupplyTowerDef::spot_offset_su`). A multi-hit attack's Firing holds its
//!   deliveries (`AttackAttrs::hit_count`). A falloff (`AttackAttrs::falloff`) is a single-target attack's delivered at
//!   once, without surges, and its MinDamage is at most the attack's Damage. A damage ramp (`AttackAttrs::ramp`) is one
//!   too, on an attack without a falloff, its RampTime positive and its RampCap at least 1. A research upgrade of an
//!   attack's Damage (`AttackAttrs::upgrade`) adds no less than 0 a level, and one of a type's armour
//!   (`ObjectDef::armor_upgrade`) no less than 0 to either armour.

use std::sync::LazyLock;

use super::structure::{Skeleton, variant_name};
use super::{RuleField, Ruleset};
use crate::combat::{Threat, can_target_ground};
use crate::defs::{
    AbilityArea, AreaAbility, Armor, AttackAttrs, AttackType, Effect, Job, ObjectDef, ObjectKind, PoolUse, Refill,
    ResearchLine, TargetType, Tech, TechDef,
};
use crate::economy::RATIO_ONE;
use crate::landing::LANDING_SLOTS;
use crate::units::{SU_PER_GU, TICKS_PER_SECOND, seconds};

/// The longest recipe or research, ticks: its progress, `frames × RATIO_ONE` (`crate::construction`), fits a `u32`.
const LONGEST_RECIPE: u32 = u32::MAX / RATIO_ONE;

/// Why a Null Chamber's turn longer than [`LONGEST_RECIPE`] ticks is refused, with the whole seconds that is at
/// [`TICKS_PER_SECOND`].
static LONGEST_TURN: LazyLock<String> = LazyLock::new(|| {
    format!(
        "must be at most {LONGEST_RECIPE} ticks ({} s)",
        LONGEST_RECIPE / TICKS_PER_SECOND
    )
});

/// The largest tank, units of charge (`TankDef::pool`'s `PoolDef::max`): its charge in fixed point,
/// `capacity × RATIO_ONE` (`crate::patches`), fits a `u32`.
const LARGEST_TANK: f32 = (u32::MAX / RATIO_ONE) as f32;

/// The widest Recruitment Area, tiles a side (`RecruitmentDef::area`; the design's is 10): a bound on the tiles a
/// Hall's claims look over (`crate::recruitment`). Placeholder (not in the design: a technical bound, the side of the
/// largest map).
const WIDEST_RECRUITMENT_AREA: u32 = 255;

/// A number of the rules that [`Ruleset::check`] refuses: where it is, and why (`Reject::RulesInvalid`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Invalid {
    pub field: RuleField,
    /// Why the number is refused: what it must be.
    pub why: &'static str,
}

impl Ruleset {
    /// The first number of these rules that the game isn't made for, if one is (module docs): one whose sign
    /// isn't the built-in rules', or one beyond a bound of the defs. `None` for the built-in rules. Rules of another
    /// structure than the built-in rules' are checked as far as the two have the same (`Ruleset::structural_diff`
    /// refuses them).
    pub fn check(&self) -> Option<Invalid> {
        let builtin = Skeleton::of(Ruleset::builtin_ref());
        signs(&builtin, &Skeleton::of(self)).or_else(|| bounds(self))
    }
}

/// The first number of `rules` whose sign isn't that of the same number in `builtin` (module docs).
fn signs(builtin: &Skeleton, rules: &Skeleton) -> Option<Invalid> {
    builtin.numbers_beside(rules).find_map(|(was, is, field)| {
        let why = if was > 0.0 && is <= 0.0 {
            "must be positive"
        } else if was == 0.0 && is < 0.0 {
            "must not be negative"
        } else if was < 0.0 && is >= 0.0 {
            "must be negative"
        } else {
            return None;
        };
        Some(Invalid { field, why })
    })
}

/// The first number of `rules` beyond a bound of `defs/tests.rs` (module docs).
fn bounds(rules: &Ruleset) -> Option<Invalid> {
    let defs = rules.defs.iter().find_map(|(kind, def)| def_bounds(kind, def));
    // A field's slow leaves a unit some speed, so that a unit in sludge still moves out of it (`crate::patches`).
    let fields = || {
        (rules.fields.iter()).find_map(|(kind, field)| {
            field.slow.is_some_and(|slow| slow.by >= 1.0).then(|| Invalid {
                field: RuleField {
                    entry: variant_name(&kind),
                    field: "by",
                },
                why: "must be less than 1",
            })
        })
    };
    defs.or_else(fields)
        .or_else(|| (rules.defs.iter()).find_map(|(kind, def)| gate_bounds(rules, kind, def)))
        .or_else(|| (rules.techs.iter()).find_map(|(tech, def)| tech_bounds(rules, tech, def)))
}

/// Whether the technology of `kind`'s Tech gate, if it has one (`ModeToggleDef::gate`), is offered by a structure
/// type, so that the gated press is in reach (module docs).
fn gate_bounds(rules: &Ruleset, kind: ObjectKind, def: &ObjectDef) -> Option<Invalid> {
    let tech = def.unit.as_ref()?.mode_toggle.as_ref()?.gate?;
    let offers =
        |def: &ObjectDef| (def.structure.as_ref()).is_some_and(|s| s.research.as_ref().is_some_and(|r| r.offers(tech)));
    (!(rules.defs.iter()).any(|(_, def)| offers(def))).then(|| Invalid {
        field: RuleField {
            entry: variant_name(&kind),
            field: "gate",
        },
        why: "must name a technology a structure type offers",
    })
}

/// What of `tech`'s def `rules` has beyond a bound (module docs): its time, its place in its line, what it requires,
/// and whether a structure type offers it.
fn tech_bounds(rules: &Ruleset, tech: Tech, def: &TechDef) -> Option<Invalid> {
    let invalid = |field, why| {
        Some(Invalid {
            field: RuleField {
                entry: variant_name(&tech),
                field,
            },
            why,
        })
    };
    if def.frames > LONGEST_RECIPE {
        return invalid("frames", "must be at most 65535 ticks");
    }
    let listing = ResearchLine::ALL.into_iter().find(|line| line.techs().contains(&tech));
    if def.line != listing {
        return invalid("line", "must be the line that lists it");
    }
    let place = listing.and_then(|line| Some((line, line.techs().iter().position(|&t| t == tech)?)));
    let (level, previous) = match place {
        Some((line, i)) => (i + 1, i.checked_sub(1).map(|before| line.techs()[before])),
        None => (0, None),
    };
    if usize::from(def.level) != level {
        return invalid("level", "must be its place in its line, 0 for a one-off");
    }
    if def.requires != previous {
        return invalid("requires", "must be the previous level of its line");
    }
    for effect in def.effects {
        let (kinds, job, ratio) = match *effect {
            Effect::Work { kinds, job, time } => (kinds, job, time),
            Effect::RepairPrice { kinds, price } => (kinds, Job::Repair, price),
            Effect::Sight { kinds, gu } => {
                let sees = |&kind: &ObjectKind| rules.def(kind).sight_range > 0.0;
                if let Some(why) = grid_units(kinds, gu, sees, "must name kinds that see") {
                    return invalid("effects", why);
                }
                continue;
            }
            Effect::Leash { kinds, gu } => {
                let leashed = |&kind: &ObjectKind| (rules.def(kind).unit.as_ref()).is_some_and(|u| u.tether.is_some());
                if let Some(why) = grid_units(kinds, gu, leashed, "must name kinds on a leash") {
                    return invalid("effects", why);
                }
                continue;
            }
            Effect::Range { kinds, gu } => {
                let armed = |&kind: &ObjectKind| {
                    let def = rules.def(kind);
                    (def.unit.as_ref()).is_some_and(|u| u.attack.is_some())
                        || (def.structure.as_ref()).is_some_and(|s| s.attack.is_some())
                };
                if let Some(why) = grid_units(kinds, gu, armed, "must name armed kinds") {
                    return invalid("effects", why);
                }
                continue;
            }
            Effect::Armor { kinds, armor } => {
                let destructible = |&kind: &ObjectKind| rules.def(kind).max_hp.is_some();
                let why = grid_units(kinds, armor.point, destructible, "must name destructible kinds")
                    .or_else(|| grid_units(kinds, armor.full, destructible, "must name destructible kinds"));
                if let Some(why) = why {
                    return invalid("effects", why);
                }
                continue;
            }
            Effect::Places { kinds, .. } => {
                let carries = |&kind: &ObjectKind| (rules.def(kind).unit.as_ref()).is_some_and(|u| u.carries.is_some());
                if !kinds.iter().all(carries) {
                    return invalid("effects", "must name carriers");
                }
                continue;
            }
            Effect::Capacity { kinds, pool, points } => {
                let has = |&kind: &ObjectKind| match pool {
                    PoolUse::Tank => (rules.def(kind).unit.as_ref()).is_some_and(|u| u.tank.is_some()),
                    PoolUse::Energy => rules.def(kind).energy.is_some(),
                };
                if let Some(why) = grid_units(kinds, points, has, "must name kinds with the pool") {
                    return invalid("effects", why);
                }
                continue;
            }
            Effect::Radius { abilities, gu } => {
                let thrown = |ability: &AreaAbility| matches!(ability.def().area, AbilityArea::Thrown);
                if let Some(why) = grid_units(&[], gu, |_| true, "") {
                    return invalid("effects", why);
                }
                if !abilities.iter().all(thrown) {
                    return invalid("effects", "must name thrown abilities");
                }
                continue;
            }
            Effect::Carry { kinds, .. } => {
                let works = |&kind: &ObjectKind| (rules.def(kind).unit.as_ref()).is_some_and(|u| u.worker.is_some());
                if !kinds.iter().all(works) {
                    return invalid("effects", "must name workers");
                }
                continue;
            }
            Effect::Thrusts { kinds, .. } => {
                let thrusts = |&kind: &ObjectKind| (rules.def(kind).unit.as_ref()).is_some_and(|u| u.thrust.is_some());
                if !kinds.iter().all(thrusts) {
                    return invalid("effects", "must name kinds that thrust");
                }
                continue;
            }
            Effect::Acceleration { kinds, factor } => {
                let drags = |&kind: &ObjectKind| {
                    (rules.def(kind).unit.as_ref())
                        .is_some_and(|u| matches!(u.movement, crate::defs::MovementAttrs::Drag { .. }))
                };
                if factor.num == 0 || factor.den == 0 {
                    return invalid("effects", "must have ratios of nonzero terms");
                }
                if !kinds.iter().all(drags) {
                    return invalid("effects", "must name kinds that move by drag");
                }
                continue;
            }
            Effect::Link { kinds, gu } => {
                let relays = |&kind: &ObjectKind| (rules.def(kind).unit.as_ref()).is_some_and(|u| u.relay.is_some());
                if let Some(why) = grid_units(kinds, gu, relays, "must name kinds with the relay part") {
                    return invalid("effects", why);
                }
                continue;
            }
            Effect::MaxHp { kinds, hp } => {
                let destructible = |&kind: &ObjectKind| rules.def(kind).max_hp.is_some();
                if !(hp >= 0.0 && hp.is_finite()) {
                    return invalid("effects", "must add a finite MaxHP, 0 or more");
                }
                if !kinds.iter().all(destructible) {
                    return invalid("effects", "must name destructible kinds");
                }
                continue;
            }
            Effect::Insight { .. } => continue,
            Effect::BailOut { kinds } => {
                let drops = |&kind: &ObjectKind| {
                    (rules.def(kind).unit.as_ref())
                        .is_some_and(|u| u.carries.as_ref().is_some_and(|c| c.paradrop.is_some()))
                };
                if !kinds.iter().all(drops) {
                    return invalid("effects", "must name carriers that drop");
                }
                continue;
            }
        };
        if ratio.num == 0 || ratio.den == 0 {
            return invalid("effects", "must have ratios of nonzero terms");
        }
        let does = |&kind: &ObjectKind| (rules.def(kind).unit.as_ref()).is_some_and(|unit| job.done_by(unit));
        if !kinds.iter().all(does) {
            return invalid("effects", "must name kinds that do their job");
        }
    }
    let offers =
        |def: &ObjectDef| (def.structure.as_ref()).is_some_and(|s| s.research.as_ref().is_some_and(|r| r.offers(tech)));
    if !(rules.defs.iter()).any(|(_, def)| offers(def)) {
        return invalid("research", "must be offered by a structure type");
    }
    None
}

/// Why an effect adding `gu` grid units to a stat of `kinds` is refused, if it is (module docs): `gu` below 0, NaN or
/// infinite, or a kind that hasn't the stat (`has`), with `lacking` as the reason.
fn grid_units(
    kinds: &[ObjectKind],
    gu: f32,
    has: impl Fn(&ObjectKind) -> bool,
    lacking: &'static str,
) -> Option<&'static str> {
    if !(gu >= 0.0 && gu.is_finite()) {
        return Some("must add a finite count of grid units, 0 or more");
    }
    (!kinds.iter().all(has)).then_some(lacking)
}

/// The first number of `kind`'s def beyond a bound (module docs).
fn def_bounds(kind: ObjectKind, def: &ObjectDef) -> Option<Invalid> {
    let invalid = |field, why| {
        Some(Invalid {
            field: RuleField {
                entry: variant_name(&kind),
                field,
            },
            why,
        })
    };
    if recipe_frames(def).any(|frames| frames > LONGEST_RECIPE) {
        return invalid("frames", "must be at most 65535 ticks");
    }
    if let Some(why) = second_weapon(def) {
        return invalid("second_attack", why);
    }
    if let Some(why) = def.unit.as_ref().and_then(|unit| stride_pattern(&unit.movement)) {
        return invalid("stride_pattern", why);
    }
    // A Transport's target arrives in a tick after its cast's (`crate::transport`).
    let spells = def.unit.as_ref().map_or(&[][..], |unit| unit.spells);
    let transport = |spell: &crate::defs::SpellDef| spell.on_unit(crate::defs::OnUnitEffect::Transport).cloned();
    if spells.iter().filter_map(transport).any(|cast| cast.time == 0) {
        return invalid("time", "must be positive for a Transport");
    }
    // An Overcharge raises its target's MaxShields for a time (`crate::overcharge`): by something, for some ticks.
    let overcharge = |spell: &crate::defs::SpellDef| spell.on_unit(crate::defs::OnUnitEffect::Overcharge).cloned();
    for cast in spells.iter().filter_map(overcharge) {
        if cast.time == 0 {
            return invalid("time", "must be positive for an Overcharge");
        }
        if cast.amount.is_nan() || cast.amount <= 0.0 {
            return invalid("amount", "must be positive for an Overcharge");
        }
    }
    // A Stasis holds its target for some ticks (`crate::stasis`).
    let stasis = |spell: &crate::defs::SpellDef| spell.on_unit(crate::defs::OnUnitEffect::Stasis).cloned();
    if spells.iter().filter_map(stasis).any(|cast| cast.time == 0) {
        return invalid("time", "must be positive for a Stasis");
    }
    // A Disable holds its target for some ticks, and its leash reaches beyond its cast range, edge to edge as both
    // are (`crate::disable`).
    let disable = |spell: &crate::defs::SpellDef| spell.on_unit(crate::defs::OnUnitEffect::Disable).cloned();
    for cast in spells.iter().filter_map(disable) {
        if cast.time == 0 {
            return invalid("time", "must be positive for a Disable");
        }
        let Some(leash) = cast.leash.filter(|leash| !leash.is_nan()) else {
            return invalid("leash", "a Disable must have one");
        };
        if cast.range.is_none_or(|range| leash <= range) {
            return invalid("leash", "must be longer than the cast range for a Disable");
        }
    }
    // A cast is named by its effect among its type's spells (`defs::SpellKey`): one of each.
    let mut keys: Vec<crate::defs::SpellKey> = spells.iter().filter_map(crate::defs::SpellDef::key).collect();
    keys.sort_unstable();
    if keys.windows(2).any(|pair| pair[0] == pair[1]) {
        return invalid("spells", "must have at most one cast of each effect");
    }
    // A stasis on itself holds its caster for some ticks (`sim/cast_self.rs`).
    let on_self = |spell: &crate::defs::SpellDef| spell.on_self(crate::defs::OnSelfEffect::Stasis).cloned();
    if spells.iter().filter_map(on_self).any(|cast| cast.time == 0) {
        return invalid("time", "must be positive for a Stasis");
    }
    // A Refract hides its caster for some ticks (`crate::refract`).
    if (spells.iter()).any(|spell| {
        spell
            .on_self(crate::defs::OnSelfEffect::Refract)
            .is_some_and(|cast| cast.time == 0)
    }) {
        return invalid("time", "must be positive for a Refract");
    }
    // An anchor flies at some speed, some way (`crate::anchor`): its flight's ticks are its reach over its speed.
    for anchor in spells.iter().filter_map(|spell| spell.anchor()) {
        if anchor.speed.is_nan() || anchor.speed <= 0.0 {
            return invalid("speed", "must be positive for an anchor");
        }
        if anchor.max_distance.is_nan() || anchor.max_distance <= 0.0 {
            return invalid("max_distance", "must be positive for an anchor");
        }
    }
    // A cast that costs no energy is limited by its Cooldown (`systems/mechanics/ability_cooldowns.md`).
    if spells
        .iter()
        .filter(|spell| spell.is_free())
        .any(|spell| spell.cooldown() == 0)
    {
        return invalid("cooldown", "must be positive for a cast that costs no energy");
    }
    // A Regeneration Field reaches and adds something (`crate::regeneration_aura`).
    if let Some(field) = def.unit.as_ref().and_then(|unit| unit.regeneration_aura) {
        let positive = |value: f32| value > 0.0;
        if !positive(field.radius) {
            return invalid("radius", "must be positive for a Regeneration Field");
        }
        if !positive(field.bonus) {
            return invalid("bonus", "must be positive for a Regeneration Field");
        }
    }
    // A multi-hit attack's Firing holds its deliveries, HitInterval ticks apart, after a tick of lead-in
    // (`crate::combat`'s phases).
    for attack in attacks(def).filter(|attack| attack.hit_count > 1) {
        if attack.hit_interval == 0 {
            return invalid("hit_interval", "must be positive for more than one hit");
        }
        let held = u64::from(attack.hit_count - 1) * u64::from(attack.hit_interval) + 1;
        if u64::from(attack.firing_ticks) < held {
            return invalid(
                "firing_ticks",
                "must hold the hits: (hit_count - 1) × hit_interval + 1 ticks",
            );
        }
    }
    // Damage by distance takes the gap to a single target as the hit is delivered (`combat::falloff_damage`): a
    // projectile's has none defined, nor has an area's, and a surge's hit deals its charge's damage.
    for attack in attacks(def) {
        let Some(falloff) = attack.falloff else { continue };
        let at_once = matches!(
            attack.attack_type,
            AttackType::FullyConnected(_) | AttackType::TailDisjointed
        );
        if !at_once || attack.target_type != TargetType::SingleTarget || attack.surge.is_some() {
            return invalid(
                "falloff",
                "must be a single-target attack's delivered at once (FullyConnected or TailDisjointed), without surges",
            );
        }
        if falloff.min_damage > attack.damage {
            return invalid("min_damage", "must be at most the attack's Damage (its MaxDamage)");
        }
    }
    // A damage ramp raises a single target's hit as it is delivered (`combat::ramp`), as a falloff lowers it; their
    // order isn't designed, so an attack has one or the other. Its hits never fall below its Damage, the first.
    for attack in attacks(def) {
        let Some(ramp) = attack.ramp else { continue };
        let at_once = matches!(
            attack.attack_type,
            AttackType::FullyConnected(_) | AttackType::TailDisjointed
        );
        if !at_once || attack.target_type != TargetType::SingleTarget || attack.surge.is_some() {
            return invalid(
                "ramp",
                "must be a single-target attack's delivered at once (FullyConnected or TailDisjointed), without surges",
            );
        }
        if attack.falloff.is_some() {
            return invalid("ramp", "must not share its attack with a falloff");
        }
        if ramp.step.is_nan() || ramp.step < 0.0 {
            return invalid("step", "must not be negative");
        }
        if ramp.cap.is_some_and(|cap| cap.is_nan() || cap < attack.damage) {
            return invalid("cap", "must be at least the attack's Damage (its starting damage)");
        }
    }
    // Research raises an attack's Damage (`combat::upgrades`; a surge's base damage, `crate::surge`), never lowers it.
    for attack in attacks(def) {
        let Some(upgrade) = attack.upgrade else { continue };
        if upgrade.per_level.is_nan() || upgrade.per_level < 0.0 {
            return invalid("per_level", "must not be negative");
        }
    }
    // Research raises a type's armour (`combat::upgrades`), never lowers it.
    if let Some(upgrade) = def.armor_upgrade {
        let Armor { point, full } = upgrade.per_level;
        if [point, full].iter().any(|amount| amount.is_nan() || *amount < 0.0) {
            return invalid("per_level", "must not be negative");
        }
    }
    let production = def
        .structure
        .as_ref()
        .and_then(|structure| structure.production.as_ref());
    if let Some(recruitment) = production.and_then(|production| production.recruitment) {
        let (w, h) = def.tile_size().unwrap_or((1, 1));
        if recruitment.area < w.max(h) {
            return invalid("area", "must cover the building");
        }
        if recruitment.area > WIDEST_RECRUITMENT_AREA {
            return invalid("area", "must be at most 255 tiles");
        }
    }
    if production.and_then(|production| production.default_rally) == Some(0) {
        return invalid("default_rally", "must be positive");
    }
    let radius = def.unit.as_ref().and_then(|unit| unit.separation_radius);
    if let (Some(radius), Some(silhouette)) = (radius, def.silhouette())
        && radius <= silhouette.max_element()
    {
        return invalid("separation_radius", "must be longer than the Silhouette");
    }
    // A stock's purchase counts its progress in fixed point as a recipe does (`crate::stock`), and a unit
    // starts with no more than its stock holds.
    if let Some(stock) = def.unit.as_ref().and_then(|unit| unit.stock) {
        if stock.frames > LONGEST_RECIPE {
            return invalid("frames", "must be at most 65535 ticks");
        }
        if stock.start > stock.max {
            return invalid("start", "must be at most the stock's max");
        }
    }
    // The rise out of an air door and the descent into one count their progress in fixed point too.
    if def
        .unit
        .as_ref()
        .is_some_and(|unit| unit.air_door_ticks > LONGEST_RECIPE)
    {
        return invalid("air_door_ticks", "must be at most 65535 ticks");
    }
    // And so does a unit's turn in a Null Chamber, of its seconds in ticks.
    let chamber = def.structure.as_ref().and_then(|structure| structure.chamber);
    if chamber.is_some_and(|chamber| seconds(chamber.turn) > LONGEST_RECIPE) {
        return invalid("turn", LONGEST_TURN.as_str());
    }
    // So does a vehicle deploy (`crate::vehicle_deploy`).
    let deploy = def.unit.as_ref().and_then(|unit| unit.vehicle_deploy);
    if deploy.is_some_and(|deploy| deploy.frames > LONGEST_RECIPE) {
        return invalid("frames", "must be at most 65535 ticks");
    }
    // So do an aircraft's rearm of a round and its landing and take-off at an Airfield (`crate::landing`); an
    // Airfield has a slot for each assignment, the placeholder layout's at most, inside its footprint.
    let ammo = def.unit.as_ref().and_then(|unit| unit.ammo);
    if ammo.is_some_and(|ammo| ammo.rearm_ticks_per_ammo > LONGEST_RECIPE) {
        return invalid("rearm_ticks_per_ammo", "must be at most 65535 ticks");
    }
    if let Some(airfield) = def.structure.as_ref().and_then(|structure| structure.airfield) {
        if airfield.landing_ticks > LONGEST_RECIPE {
            return invalid("landing_ticks", "must be at most 65535 ticks");
        }
        if airfield.capacity as usize > LANDING_SLOTS {
            return invalid("capacity", "must be at most 4, the Airfield's landing slots");
        }
        let (w, h) = def.tile_size().unwrap_or((1, 1));
        if airfield.slot_offset_su >= w.min(h) as f32 * SU_PER_GU / 2.0 {
            return invalid("slot_offset_su", "must keep the landing slots inside the footprint");
        }
    }
    // So do an aircraft's own landing and take-off on a spot (`crate::landing`), and a Supply Tower's spot
    // lies inside its footprint.
    let lands = def.unit.as_ref().and_then(|unit| unit.landing);
    if lands.is_some_and(|lands| lands.landing_ticks > LONGEST_RECIPE) {
        return invalid("landing_ticks", "must be at most 65535 ticks");
    }
    if lands.is_some_and(|lands| lands.takeoff_ticks > LONGEST_RECIPE) {
        return invalid("takeoff_ticks", "must be at most 65535 ticks");
    }
    if let Some(tower) = def.structure.as_ref().and_then(|structure| structure.supply_tower) {
        let (w, h) = def.tile_size().unwrap_or((1, 1));
        let [x, y] = tower.spot_offset_su;
        if x >= w as f32 * SU_PER_GU / 2.0 || y >= h as f32 * SU_PER_GU / 2.0 {
            return invalid("spot_offset_su", "must keep the landing spot inside the footprint");
        }
    }
    // A tank's charge, in fixed point (`crate::patches`).
    if let Some(tank) = def.unit.as_ref().and_then(|unit| unit.tank) {
        if tank.pool.max > LARGEST_TANK {
            return invalid("max", "must be at most 65535");
        }
        if tank.pool.min > tank.pool.max {
            return invalid("min", "must be at most the capacity");
        }
        // Only the Vault's service refills a tank (`network::services`): a tank of another refill would never fill.
        if !matches!(tank.pool.refill, Refill::Service(_)) {
            return invalid("refill", "must be a service's (Refill::Service)");
        }
    }
    None
}

/// Every attack of `def`: its unit's, its armed Prism's (`UnitDef::relay`) and its structure's.
fn attacks(def: &ObjectDef) -> impl Iterator<Item = &AttackAttrs> {
    let unit = def.unit.as_ref();
    let relay = unit.and_then(|unit| unit.relay.as_ref()).map(|relay| &relay.attack);
    let second = unit.and_then(|unit| unit.second_attack.as_ref());
    let unit = unit.and_then(|unit| unit.attack.as_ref());
    let structure = def.structure.as_ref().and_then(|structure| structure.attack.as_ref());
    unit.into_iter().chain(second).chain(relay).chain(structure)
}

/// What a StrideMovement unit's StridePattern must be, if it isn't (`systems/units.md > StrideMovement >
/// StridePattern`): some parts, each covering some of the cycle's distance, and together all of it.
fn stride_pattern(movement: &crate::defs::MovementAttrs) -> Option<&'static str> {
    let crate::defs::MovementAttrs::Stride { stride_pattern, .. } = movement else {
        return None;
    };
    let shares = stride_pattern.shares();
    if shares.is_empty() {
        Some("must have a part")
    } else if shares.iter().any(|share| share.is_nan() || *share <= 0.0) {
        Some("must have every share positive")
    } else if (shares.iter().sum::<f32>() - 1.0).abs() > 1e-4 {
        Some("must have shares adding up to 1")
    } else {
        None
    }
}

/// What a unit's second weapon (`UnitDef::second_attack`) must not be, if it is any
/// (`systems/mechanics/multiple_weapons.md > Rules`; `crate::combat::Weapons`): without a first, nor on a structure;
/// its TargetDomain may not overlap the first's (the target picks the one weapon that takes it), nor may both target
/// the ground (an Attack Ground fires the one that can). Nor does either have a damage ramp: none is designed for a
/// unit with two weapons, whose ramp would have to follow the weapon in hand.
fn second_weapon(def: &ObjectDef) -> Option<&'static str> {
    let unit = def.unit.as_ref()?;
    let second = unit.second_attack.as_ref()?;
    let Some(first) = &unit.attack else {
        return Some("needs a first weapon (attack)");
    };
    if def.structure.is_some() {
        return Some("must not be a structure's");
    }
    if Threat::of(first.target_domain).overlaps(Threat::of(second.target_domain)) {
        return Some("must not share a TargetDomain with the first weapon");
    }
    if can_target_ground(first.attack_type) && can_target_ground(second.attack_type) {
        return Some("must not target the ground as the first weapon does");
    }
    if first.ramp.is_some() || second.ramp.is_some() {
        return Some("must not go with a damage ramp");
    }
    None
}

/// The frames of every recipe of `def`: what it constructs, warps in, produces, and the augmentation orders it takes.
fn recipe_frames(def: &ObjectDef) -> impl Iterator<Item = u32> + '_ {
    let structure = def.structure.as_ref();
    let production = structure.and_then(|structure| structure.production.as_ref());
    let recipes = structure.into_iter().flat_map(move |structure| {
        let produced = production.map_or(&[][..], |production| production.recipes);
        [structure.constructs, structure.warp_in, produced]
            .into_iter()
            .flatten()
    });
    let augment = production.into_iter().flat_map(|production| production.augment);
    (recipes.map(|recipe| recipe.frames)).chain(augment.map(|order| order.frames))
}

const _: () = assert!(LONGEST_RECIPE == 65535, "the bound the messages give");
const _: () = assert!(LARGEST_TANK == 65535.0, "the bound the message gives");

#[cfg(test)]
mod tests;
