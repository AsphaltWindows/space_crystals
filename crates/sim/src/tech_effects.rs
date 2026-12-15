//! The one-off effects of research (`core/tech_and_research.md > Research > Shared Rules` 1): what the technologies'
//! [`Effect`]s do to their players' units, gathered from every player's completed technologies ([`TechEffects::of`])
//! where each stat is read, so that work under way, units already on the map and drones in flight follow a technology
//! from the tick it completes. Nothing is stored on the units but their thrust charges (below).
//!
//! - **Work** ([`Effect::Work`]): a worker's job of F frames takes F' = F × the effect's ratio, rounded to the nearest
//!   frame, at least one ([`Ratio::frames`]). Its progress, in fixed point
//!   (`crate::progress`), steps ceil(`RATIO_ONE` × F / F') a tick ([`Ratio::step`]), so that a job begun with the
//!   effect ends in exactly F' ticks, and one under way keeps what it has done and goes on at the new step. The
//!   readers: a site's builders (`Sim::step_sites`: the worker held inside, or each worker of a site built from
//!   outside, so that n of them still build n times as fast), a stock's purchase (`stock::step`), and a repair
//!   (`Sim::step_repairs`), whose rate is a speed rather than a job's end: a repairer restores the MaxHP over its
//!   repair's frames × the ratio ([`Ratio::speed`]), and several add up.
//! - **Repair price** ([`Effect::RepairPrice`]): a repairer's price per HP × the effect's ratio. The payment follows
//!   from the HP alone (`hp_restoration::repair`), so a change mid-repair is safe. With the repair's time and its price
//!   per HP × the same ratio, the spend per second stays as it was and a whole repair costs that ratio of its price
//!   (`factions/gdo/structures/career_campus.md > Mechanical Expertise`).
//! - **Sight** ([`Effect::Sight`]; `factions/gdo/structures/career_campus.md > Improved Communications`): a unit's
//!   SightRange as its eye has it, longer by the effect's grid units ([`TechEffects::sight`], `vision::sight::range`),
//!   read by every vision update and by a load's. A type without a SightRange still sees nothing. Vision only:
//!   the target scans read the type's base SightRange (`systems/controls/behaviors.md > Acquisition reach`). A type
//!   whose DetectionRadius is its SightRange detects as far (`vision::detection::radius`;
//!   `factions/syndicate/structures/orbital_command.md > Wide-Field Optics`).
//! - **Leash** ([`Effect::Leash`]; `factions/gdo/units/drone_operator.md > Research upgrades`): a drone's leash, longer
//!   by the effect's grid units ([`TechEffects::leash`], `tether::leash`): the tether's step, its invariant and the
//!   client's ring read it.
//! - **Range** ([`Effect::Range`]; `factions/gdo/structures/advanced_mechanics.md > Reinforced Barrels`): the Range of
//!   the weapons a unit holds, longer by the effect's grid units for its form (`toggle::form`; [`range`]), applied by
//!   `combat::weapons`, the one source of a unit's attack attributes: firing, the behaviours' acquisition reach and
//!   approach, and an occupant's fire all read it. MinRange stays as it was. The others' threat scans read the type's
//!   weapons (`combat::weapons_in_hand`), for their domains only.
//! - **Armour** ([`Effect::Armor`]; `factions/gdo/structures/advanced_mechanics.md > Advanced Minelaying`): an
//!   object's PointArmor and FullArmor, raised by the effect's ([`armor`], `Object::armor_with`), so a mine laid before
//!   the research meets the next hit with it.
//! - **Rearming** ([`Effect::Work`] with `Job::Rearm`; `factions/gdo/structures/propulsion_labs.md > Automated
//!   Rearming`): an aircraft's round of ammo at its Airfield is a job as above (`landing::rearm`), at its Airfield's
//!   Power speed besides, so that a round under way goes on at the new step.
//! - **Places** ([`Effect::Places`]; `factions/gdo/structures/propulsion_labs.md > Expanded Cargo Bay`): a carrier's
//!   hold, larger by the effect's places ([`TechEffects::places`], `carry::capacity`); a unit that took the whole hold
//!   takes the whole larger one (`carry::places_in`). Read by the room left (`Sim::room`) and by each check of a unit's
//!   places against it, so a loaded carrier takes more at once.
//! - **Capacity** ([`Effect::Capacity`]; `factions/syndicate/structures/chemical_plant.md > Pressurized Tanks`): a
//!   pool's maximum, larger by the effect's points ([`capacity`]). Unlike the others it is stored where the pool's fill
//!   is, as the room the pool has gained: a tank's (`patches::Tank::raised`), whose readers and the client's gauge take
//!   it from there. At the completion (`Sim::give_tech`) each object of its player's that has the pool, on the map or
//!   held, gains the room empty (`patches::Tank::raise`); a new one (`Sim::new_object`) starts as its pool's def says
//!   at the larger maximum, full for a tank that starts full. A unit keeps its room whoever owns it.
//! - **Radius** ([`Effect::Radius`]; `factions/syndicate/structures/chemical_plant.md > Concussive Charges`): a thrown
//!   ability's circle, wider by the effect's grid units ([`radius`]), at the thrower's owner's technologies as its
//!   grenade bursts (`grenades::burst`, `Sim::disable_round`), so one thrown before the completion and bursting after
//!   takes it.
//! - **Thrusts** ([`Effect::Thrusts`]; `factions/syndicate/structures/orbital_command.md > Reserve Boosters`): the
//!   one effect read once, as a unit is made: its thrust charges, more by the effect's ([`TechEffects::thrusts`],
//!   `crate::thrust`), fixed then and stored on the unit, so that those made before keep theirs.
//! - **Link** ([`Effect::Link`]; `factions/syndicate/structures/optics_lab.md > Research`, Precision Collimators): a
//!   Prism's link range to another Prism, longer by the effect's grid units ([`link`]), read by the relay at its
//!   owner's technologies wherever it measures a link (`crate::relay`), so at once on completion.
//! - **MaxHP** ([`Effect::MaxHp`]; `factions/cults/structures/scrap_hangar.md > Reliable Frames`): an object's MaxHP,
//!   larger by the effect's HP ([`max_hp`], `Object::max_hp_with`), which every reader of a unit's MaxHP takes (its
//!   HP's bound, healing, repair, its HP bar). At the completion (`Sim::give_tech`) each object of its player's of
//!   those kinds, on the map or held, gains as much HP as MaxHP ([`max_hp_gain`]; `factions/cults/augmentation.md >
//!   Increments`): a full one stays full. A new one (`Sim::new_object`) is made full at the larger maximum.
//! - **Bail-out** ([`Effect::BailOut`]; `factions/cults/structures/scrap_hangar.md > Second Chance`): whether a
//!   destroyed carrier's passengers survive it ([`bails_out`]), read at its destruction (`sim/holding/drops.rs`).
//! - **Acceleration** ([`Effect::Acceleration`]; `factions/colonists/structures/relay_array.md > Research >
//!   Low-Latency Control`): a drag model's ForwardAcceleration and OmniDirectionalAcceleration × the effect's factor,
//!   its DragRatio and TurnRate as they were, so that its top speed rises by as much ([`accelerated`]), read by
//!   `Object::movement_ref`, every reader's source of a unit's movement, so at once on completion. Its fast path, the
//!   kind's own numbers by reference, takes one check more: whether the owner's technologies have such an effect at
//!   all (`Research::may_accelerate`, a bit per player found as the `Research` is made).
//! - **Charging and repair aboard** ([`Effect::Work`] with `Job::Charge` and `Job::Repair`;
//!   `factions/colonists/structures/navigation_spire.md > Research`): a Hangar carrier's charge is a job as above, its
//!   repair aboard a speed as a repairer's (`crate::service_aboard`, `Sim::step_service_aboard`).
//! - **Whose**: the unit's owner's completed technologies. A neutral unit gets none: its ratios are 1 and it gains no
//!   grid units. Range and armour, read through `Research` beside the line levels, follow
//!   `Research::lines_of`'s whose: a defeated player's unit that they change keeps them, frozen at the defeat, as it
//!   turns neutral ([`changes`], `economy::defeat`). Two effects
//!   on one kind's work multiply; two on its sight, its leash, its Range, its armour or its places add up.
//! - **Cheap**: a player without technologies brings none, and with no effect among the players' technologies a
//!   lookup is one check.

#[cfg(test)]
mod tests;

use crate::augmentation::Research;
use crate::defs::{AreaAbility, Armor, Effect, Job, MovementAttrs, ObjectKind, PoolUse, Ratio};
use crate::ids::PlayerId;
use crate::object::Object;
use crate::player::Player;

/// The effects of the players' completed technologies (module docs), as a tick's steps read them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TechEffects {
    /// Each effect, beside the player whose technology it is; empty while none of the players' technologies has one.
    effects: Vec<(PlayerId, Effect)>,
}

impl TechEffects {
    /// No one's: every ratio 1, no grid units added. For an object outside any game.
    pub const NONE: TechEffects = TechEffects { effects: Vec::new() };

    /// The effects of `players`' completed technologies (`Player::techs`, `TechDef::effects`).
    pub fn of(players: &[Player]) -> Self {
        let effects = (players.iter())
            .flat_map(|p| (p.techs.iter()).flat_map(move |tech| tech.def().effects.iter().map(move |&e| (p.id, e))))
            .collect();
        Self { effects }
    }

    /// These effects, each with its player's id: for tests, with test values.
    pub fn from_effects(effects: impl IntoIterator<Item = (PlayerId, Effect)>) -> Self {
        Self {
            effects: effects.into_iter().collect(),
        }
    }

    /// The ratio of the time a unit of `kind` owned by `owner` takes for its `job` ([`Effect::Work`]); 1 for a
    /// neutral unit.
    pub fn time(&self, owner: Option<PlayerId>, kind: ObjectKind, job: Job) -> Ratio {
        self.product(owner, |effect| match *effect {
            Effect::Work { kinds, job: of, time } if of == job && kinds.contains(&kind) => Some(time),
            _ => None,
        })
    }

    /// The ratio of the price per HP of a repair by a unit of `kind` owned by `owner` ([`Effect::RepairPrice`]); 1 for
    /// a neutral unit.
    pub fn repair_price(&self, owner: Option<PlayerId>, kind: ObjectKind) -> Ratio {
        self.product(owner, |effect| match *effect {
            Effect::RepairPrice { kinds, price } if kinds.contains(&kind) => Some(price),
            _ => None,
        })
    }

    /// The grid units research adds to the SightRange of a unit of `kind` owned by `owner` ([`Effect::Sight`]); 0 for
    /// a neutral unit.
    pub fn sight(&self, owner: Option<PlayerId>, kind: ObjectKind) -> f32 {
        self.sum(owner, |effect| match *effect {
            Effect::Sight { kinds, gu } if kinds.contains(&kind) => Some(gu),
            _ => None,
        })
    }

    /// The grid units research adds to the leash of a drone of `kind` owned by `owner` ([`Effect::Leash`]); 0 for a
    /// neutral one.
    pub fn leash(&self, owner: Option<PlayerId>, kind: ObjectKind) -> f32 {
        self.sum(owner, |effect| match *effect {
            Effect::Leash { kinds, gu } if kinds.contains(&kind) => Some(gu),
            _ => None,
        })
    }

    /// The places research adds to the hold of a carrier of `kind` owned by `owner` ([`Effect::Places`]); 0 for a
    /// neutral one.
    pub fn places(&self, owner: Option<PlayerId>, kind: ObjectKind) -> u32 {
        if self.effects.is_empty() {
            return 0;
        }
        (self.effects.iter())
            .filter(|(player, _)| owner == Some(*player))
            .filter_map(|(_, effect)| match *effect {
                Effect::Places { kinds, places } if kinds.contains(&kind) => Some(places),
                _ => None,
            })
            .fold(0, u32::saturating_add)
    }

    /// The thrust charges research adds to a unit of `kind` made now for `owner` ([`Effect::Thrusts`]); 0 for a
    /// neutral one.
    pub fn thrusts(&self, owner: Option<PlayerId>, kind: ObjectKind) -> u32 {
        (self.effects.iter())
            .filter(|(player, _)| owner == Some(*player))
            .filter_map(|(_, effect)| match *effect {
                Effect::Thrusts { kinds, charges } if kinds.contains(&kind) => Some(charges),
                _ => None,
            })
            .fold(0, u32::saturating_add)
    }

    /// What research adds to the CarryCapacity of a worker of `kind` owned by `owner` ([`Effect::Carry`]); 0 for a
    /// neutral one.
    pub fn carry(&self, owner: Option<PlayerId>, kind: ObjectKind) -> u32 {
        (self.effects.iter())
            .filter(|(player, _)| owner == Some(*player))
            .filter_map(|(_, effect)| match *effect {
                Effect::Carry { kinds, extra } if kinds.contains(&kind) => Some(extra),
                _ => None,
            })
            .fold(0, u32::saturating_add)
    }

    /// The sum of `owner`'s effects' grid units that `gu` picks: 0 for none, and for no owner.
    fn sum(&self, owner: Option<PlayerId>, gu: impl Fn(&Effect) -> Option<f32>) -> f32 {
        if self.effects.is_empty() {
            return 0.0;
        }
        let Some(owner) = owner else {
            return 0.0;
        };
        (self.effects.iter())
            .filter(|(player, _)| *player == owner)
            .filter_map(|(_, effect)| gu(effect))
            .fold(0.0, |sum, gu| sum + gu)
    }

    /// The product of `owner`'s effects' ratios that `ratio` picks: 1 for none, and for no owner.
    fn product(&self, owner: Option<PlayerId>, ratio: impl Fn(&Effect) -> Option<Ratio>) -> Ratio {
        if self.effects.is_empty() {
            return Ratio::ONE;
        }
        let Some(owner) = owner else {
            return Ratio::ONE;
        };
        (self.effects.iter())
            .filter(|(player, _)| *player == owner)
            .filter_map(|(_, effect)| ratio(effect))
            .fold(Ratio::ONE, Ratio::then)
    }
}

/// The grid units research adds to the Range of the weapons `o` holds ([`Effect::Range`], by its form,
/// `toggle::form`), at the research that applies to it (`Research::lines_of`'s whose): 0 for none.
#[inline]
pub fn range(o: &Object, research: Research) -> f32 {
    let mut effects = research.effects(o.owner.or(o.kept_research)).peekable();
    if effects.peek().is_none() {
        return 0.0;
    }
    let form = crate::toggle::form(o);
    (effects.filter_map(|effect| match *effect {
        Effect::Range { kinds, gu } if kinds.contains(&form) => Some(gu),
        _ => None,
    }))
    .fold(0.0, |sum, gu| sum + gu)
}

/// The grid units `owner`'s technologies add to the link range of a Prism of `kind` ([`Effect::Link`]): 0 for none,
/// and for no owner.
pub fn link(research: Research, owner: Option<PlayerId>, kind: ObjectKind) -> f32 {
    (research.effects(owner))
        .filter_map(|effect| match *effect {
            Effect::Link { kinds, gu } if kinds.contains(&kind) => Some(gu),
            _ => None,
        })
        .fold(0.0, |sum, gu| sum + gu)
}

/// The points `effects` add to the maximum of the `pool` of an object of `kind` ([`Effect::Capacity`]): 0 for none.
pub fn capacity<'a>(effects: impl IntoIterator<Item = &'a Effect>, kind: ObjectKind, pool: PoolUse) -> f32 {
    (effects.into_iter())
        .filter_map(|effect| match *effect {
            Effect::Capacity {
                kinds,
                pool: of,
                points,
            } if of == pool && kinds.contains(&kind) => Some(points),
            _ => None,
        })
        .fold(0.0, |sum, points| sum + points)
}

/// The grid units `owner`'s technologies add to the radius of `ability` ([`Effect::Radius`]): 0 for none, and for no
/// owner.
pub fn radius(research: Research, owner: Option<PlayerId>, ability: AreaAbility) -> f32 {
    (research.effects(owner))
        .filter_map(|effect| match *effect {
            Effect::Radius { abilities, gu } if abilities.contains(&ability) => Some(gu),
            _ => None,
        })
        .fold(0.0, |sum, gu| sum + gu)
}

/// The armour research adds to `o`'s type's ([`Effect::Armor`]), at the research that applies to it
/// (`Research::lines_of`'s whose): none for none.
#[inline]
pub fn armor(o: &Object, research: Research) -> Armor {
    (research.effects(o.owner.or(o.kept_research)))
        .filter_map(|effect| match *effect {
            Effect::Armor { kinds, armor } if kinds.contains(&o.kind) => Some(armor),
            _ => None,
        })
        .fold(Armor::NONE, |sum, armor| Armor {
            point: sum.point + armor.point,
            full: sum.full + armor.full,
        })
}

/// The HP research adds to `o`'s type's MaxHP ([`Effect::MaxHp`]), at the research that applies to it
/// (`Research::lines_of`'s whose): 0 for none.
#[inline]
pub fn max_hp(o: &Object, research: Research) -> f32 {
    max_hp_gain(research.effects(o.owner.or(o.kept_research)), o.kind)
}

/// The HP `effects` add to the MaxHP of an object of `kind` ([`Effect::MaxHp`]): 0 for none.
pub fn max_hp_gain<'a>(effects: impl IntoIterator<Item = &'a Effect>, kind: ObjectKind) -> f32 {
    (effects.into_iter())
        .filter_map(|effect| match *effect {
            Effect::MaxHp { kinds, hp } if kinds.contains(&kind) => Some(hp),
            _ => None,
        })
        .fold(0.0, |sum, hp| sum + hp)
}

/// Whether the passengers of carrier `o` survive its destruction now ([`Effect::BailOut`]), at its owner's completed
/// technologies as it is destroyed: none for a neutral one.
pub fn bails_out(o: &Object, research: Research) -> bool {
    (research.effects(o.owner)).any(|effect| matches!(*effect, Effect::BailOut { kinds } if kinds.contains(&o.kind)))
}

/// Whether `player`'s completed technologies change `o`'s stats as [`range`], [`armor`], [`max_hp`] and [`accelerated`]
/// read them: its weapons' Range for its form, its type's armour, MaxHP or accelerations. A unit they change keeps them
/// as it turns neutral (`economy::defeat::keeps`; `core/game_rules.md > On Defeat`). Work doesn't count: a neutral unit
/// does none.
pub fn changes(o: &Object, research: Research, player: Option<PlayerId>) -> bool {
    let mut effects = research.effects(player).peekable();
    if effects.peek().is_none() {
        return false;
    }
    let form = crate::toggle::form(o);
    effects.any(|effect| match *effect {
        Effect::Range { kinds, gu } => gu != 0.0 && kinds.contains(&form),
        Effect::Armor { kinds, armor } => armor != Armor::NONE && kinds.contains(&o.kind),
        Effect::MaxHp { kinds, hp } => hp != 0.0 && kinds.contains(&o.kind),
        Effect::Acceleration { kinds, factor } => !factor.is_one() && kinds.contains(&o.kind),
        _ => false,
    })
}

/// `movement`, a unit of `kind`'s owned by `owner`, with its accelerations × `owner`'s technologies' factors for `kind`
/// ([`Effect::Acceleration`]): a drag model's ForwardAcceleration and OmniDirectionalAcceleration, its DragRatio and
/// TurnRate as they were, so that its top speed rises by as much. Another model's, and that of a neutral unit that kept
/// no research, as it was.
pub fn accelerated(
    movement: MovementAttrs,
    research: Research,
    owner: Option<PlayerId>,
    kind: ObjectKind,
) -> MovementAttrs {
    if !research.may_accelerate(owner) {
        return movement;
    }
    let factor = (research.effects(owner))
        .filter_map(|effect| match *effect {
            Effect::Acceleration { kinds, factor } if kinds.contains(&kind) => Some(factor),
            _ => None,
        })
        .fold(Ratio::ONE, Ratio::then);
    match movement {
        MovementAttrs::Drag {
            forward_acceleration,
            omni_directional_acceleration,
            drag_ratio,
            turn_rate,
        } if !factor.is_one() => MovementAttrs::Drag {
            forward_acceleration: factor.of(forward_acceleration),
            omni_directional_acceleration: factor.of(omni_directional_acceleration),
            drag_ratio,
            turn_rate,
        },
        _ => movement,
    }
}

/// The ratio of the time a unit of `kind` owned by `owner` takes for its `job` ([`Effect::Work`]), as
/// [`TechEffects::time`] has it, for a reader that holds the players' research: the Lay Mine order's stop
/// (`orders::lay_mine`). 1 for a neutral unit.
pub fn time(research: Research, owner: Option<PlayerId>, kind: ObjectKind, job: Job) -> Ratio {
    let Some(owner) = owner else {
        return Ratio::ONE;
    };
    (research.effects(Some(owner)))
        .filter_map(|effect| match *effect {
            Effect::Work { kinds, job: of, time } if of == job && kinds.contains(&kind) => Some(time),
            _ => None,
        })
        .fold(Ratio::ONE, Ratio::then)
}
