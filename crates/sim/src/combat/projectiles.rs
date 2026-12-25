//! Projectiles — `systems/combat.md > DoublyDisjointed`
//!
//! - **The store**: `Sim::projectiles`, every projectile in flight in launch order. A projectile is not an object: it
//!   can't be seen, selected or targeted, and it is hashed and serialized only while the store holds any
//!   (`Sim::state_hash`), so that the states of games without one are as they were before it existed.
//! - **A launch** ([`Projectile::launch`]), at the end of a DoublyDisjointed attack's Firing (`super::phases`): from
//!   the shooter's centre to the locked point, with its attack's parameters copied, so that a projectile whose shooter
//!   has died lands with them all the same, and its arrival tick ([`flight_ticks`]). There is no path and no collision
//!   in flight: the design has none. The TargetDomain its blast hits is fixed then too: the attack's, or for the
//!   Rocketman's missiles the domain of what they were fired at.
//! - **A landing** ([`land`]), in phase 5e of its arrival tick, in launch order: an area attack's blast where it lands
//!   (`super::area`), whose hits go on the tick's list ahead of the tick's new hits: the Grenadier's grenade's, and the
//!   Rocketman's missiles' bursts, normal and locked. A single-target projectile (no type of the game fires one;
//!   the sim's tests' dart, `super::testing::DART`) hits the object at the spot where it lands
//!   (`Targets::at_the_spot`), or nothing. Placeholder (not in the design: which object, of those at the spot, a
//!   single-target projectile hits, and whether a structure counts): TailDisjointed's rule, whose words for the spot
//!   are DoublyDisjointed's.
//! - **HeadDisjointed projectiles** track their target, and land on it wherever it is ([`homing`]): the projectiles of
//!   the store with a flight of their own ([`Projectile::homing`]). A TailDisjointed attack has no projectile: it
//!   strikes the spot it locked at the end of its Firing (`super::phases`).

use glam::Vec2;
use serde::{Deserialize, Serialize};

use super::area::{self, Blast};
use super::damage::{Hit, Origins, directional_multiplier};
use super::targeting::{TargetView, Targets, domain_allows};
use crate::defs::{AreaAbility, AttackAttrs, AttackType, BlightDef, TargetDomain, TargetType};
use crate::events::SimEvent;
use crate::hash::{StateHash, StateHasher};
use crate::ids::{ObjectId, PlayerId};
use crate::units::{Tick, gu};

mod homing;

pub use homing::Homing;
pub(super) use homing::steer;

/// A projectile in flight (module docs).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Projectile {
    /// The object that launched it. It may have died since: the projectile lands all the same, and reveals it to no
    /// one ([`land`]).
    pub shooter: ObjectId,
    /// The shooter's owner as it launched.
    pub owner: Option<PlayerId>,
    /// The object the shot was aimed at, while it is in the game; none for a shot at the ground (Attack Ground). A
    /// DoublyDisjointed projectile lands where it was locked, whatever became of its target; a HeadDisjointed
    /// one tracks it ([`homing`]). Left out of files while unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<ObjectId>,
    /// Where it was launched from: the shooter's centre, space units.
    pub from: Vec2,
    /// Where it lands, space units: the location its Aiming locked; for a homing one, where
    /// its target stands as of its last step, or last stood.
    pub to: Vec2,
    /// The tick in whose phase 5e it lands; for a homing one, the tick it would land in if its target stood
    /// still from now on.
    pub lands_at: Tick,
    /// The attack's Damage.
    pub damage: f32,
    /// The attack's AoERadius, space units; 0 for a single-target attack (module docs).
    pub radius: f32,
    /// The attack's TargetDomain, which its blast hits, or its one hit is in; for the Rocketman's missiles, its
    /// target's domain, fixed at its launch (`area::blast_domain`).
    pub domain: TargetDomain,
    /// A HeadDisjointed projectile's flight ([`homing`]); none for a DoublyDisjointed one, which flies straight
    /// to `to`. Left out of files, and of the hash, while unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homing: Option<Homing>,
    /// For a thrown grenade, the ability its burst casts where it lands, in place of a blast
    /// (`crate::grenades::burst`); none for every attack's projectile. Left out of files, and of the hash, while
    /// unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub burst: Option<AreaAbility>,
    /// For a Blight missile, the blight patch it lays where it lands, in place of a blast (`crate::blight`), fixed at
    /// its launch; none for every other projectile. Left out of files, and of the hash, while unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blight: Option<BlightDef>,
}

/// `systems/combat.md > DoublyDisjointed`: the ticks a projectile flies from `from` to `to` at `speed` space units per
/// tick: the straight distance over the speed, rounded up to whole ticks. 0 for a point right at `from`, and for an
/// attack without a ProjectileSpeed (`systems/combat.md > DoublyDisjointed > RequiresProjectileSpeed - true`: the defs
/// give every one of them a speed).
pub fn flight_ticks(from: Vec2, to: Vec2, speed: Option<f32>) -> Tick {
    match speed {
        Some(speed) if speed > 0.0 => (from.distance(to) / speed).ceil() as Tick,
        _ => 0,
    }
}

/// The ticks the projectile of attack `attrs` takes from `from` to `to`: its fixed fall if it has one
/// (`AttackAttrs::fall_ticks`), whatever the distance, else its flight at its ProjectileSpeed ([`flight_ticks`]).
pub fn flight_of(attrs: &AttackAttrs, from: Vec2, to: Vec2) -> Tick {
    match attrs.fall_ticks {
        Some(fall) => fall,
        None => flight_ticks(from, to, attrs.projectile_speed),
    }
}

impl Projectile {
    /// The projectile `shooter` (of `owner`) launches in tick `tick` from `from` to `to` with its attack `attrs`, aimed
    /// at `target`, if at an object (module docs); a HeadDisjointed attack's homes in on `target` ([`homing`]), `to`
    /// its centre as it leaves. The TargetDomain its blast hits is fixed now, from the domain of what it is fired at
    /// for the Rocketman's missiles.
    pub(super) fn launch(
        shooter: ObjectId,
        owner: Option<PlayerId>,
        attrs: &AttackAttrs,
        from: Vec2,
        to: Vec2,
        target: Option<&TargetView>,
        tick: Tick,
    ) -> Self {
        let radius = match attrs.target_type {
            TargetType::AoE { radius, .. } => gu(radius),
            TargetType::SingleTarget => 0.0,
        };
        Self {
            shooter,
            owner,
            target: target.map(|t| t.id),
            from,
            to,
            lands_at: tick + flight_of(attrs, from, to),
            damage: attrs.damage,
            radius,
            domain: area::blast_domain(attrs, target.map(|t| t.domain)),
            homing: matches!(attrs.attack_type, AttackType::HeadDisjointed)
                .then(|| Homing::leaving(from, attrs.projectile_speed)),
            burst: None,
            blight: None,
        }
    }

    /// The grenade `ability` that `shooter` throws with its attack `attrs` from `from` to `to` in tick `tick`: it
    /// flies as that attack's projectile does but at its ability's speed (`AbilityDef::projectile_speed`), deals no
    /// damage, and bursts where it lands
    /// (`crate::grenades::burst`).
    pub(crate) fn thrown(
        shooter: ObjectId,
        owner: Option<PlayerId>,
        attrs: &AttackAttrs,
        from: Vec2,
        to: Vec2,
        ability: AreaAbility,
        tick: Tick,
    ) -> Self {
        let attrs = AttackAttrs {
            projectile_speed: Some(ability.def().projectile_speed),
            fall_ticks: None,
            ..*attrs
        };
        Self {
            damage: 0.0,
            radius: gu(ability.def().radius),
            homing: None,
            burst: Some(ability),
            blight: None,
            ..Self::launch(shooter, owner, &attrs, from, to, None, tick)
        }
    }

    /// The blast of `shooter`'s area attack `attrs`, dropped at `at` in tick `tick`, which lands there in that
    /// tick's phase 5e ([`land`]), whatever became of `shooter`: a drone that falls past its leash explodes where it
    /// falls (`crate::tether`). It flies nowhere, so no event of a launch comes with it, and it homes in on nothing; its
    /// blast hits its attack's TargetDomain (`area::blast_domain`, fired at nothing).
    pub(crate) fn dropped(
        shooter: ObjectId,
        owner: Option<PlayerId>,
        attrs: &AttackAttrs,
        at: Vec2,
        tick: Tick,
    ) -> Self {
        Self {
            lands_at: tick,
            homing: None,
            ..Self::launch(shooter, owner, attrs, at, at, None, tick)
        }
    }

    /// The event of its launch.
    pub(crate) fn launched(&self) -> SimEvent {
        SimEvent::ProjectileLaunched {
            shooter: self.shooter,
            target: self.target,
            from: self.from,
            to: self.to,
            lands_at: self.lands_at,
            homing: self.homing.is_some(),
        }
    }
}

/// Phase 5e of `tick`: every projectile of `store` due by then lands, in launch order, and leaves the store. Each is a
/// blast where it lands (`SimEvent::Blast`), whose hits on `targets`, the phase's snapshot, go on `hits`
/// ([`area::strike`]); a single-target one's, of radius 0, the one hit of [`struck`], if any. Whom a blast reveals is
/// phase 5e's to say, from the hits (`super::step`). Its hits leave from where it was launched, `origins`
/// (`super::damage::Origins`).
pub(super) fn land(
    store: &mut Vec<Projectile>,
    tick: Tick,
    targets: &Targets,
    hits: &mut Vec<Hit>,
    origins: &mut Origins,
    events: &mut Vec<SimEvent>,
) {
    store.retain(|p| {
        // A Blight missile lands after the tick's dead have left (`Sim::step_blight`).
        if p.lands_at > tick || p.blight.is_some() {
            return true;
        }
        events.push(SimEvent::Blast {
            at: p.to,
            radius: p.radius,
            attacker: Some(p.shooter),
        });
        origins.mark(hits.len(), p.from);
        if p.radius > 0.0 {
            let blast = Blast {
                attacker: p.shooter,
                at: p.to,
                radius: p.radius,
                damage: p.damage,
                domain: p.domain,
            };
            area::strike(&blast, targets, hits);
        } else if let Some(t) = struck(p, targets) {
            hits.push(single_hit(p, t));
        }
        false
    });
}

/// What single-target projectile `p` hits as it lands (module docs), of what its TargetDomain allows, other than its
/// shooter: the object at the spot it lands on ([`Targets::at_the_spot`]); a homing one, its target, which it has
/// reached, or nothing if its target left the game ([`homing`]).
fn struck<'t>(p: &Projectile, targets: &'t Targets) -> Option<&'t TargetView> {
    let hits = |t: &TargetView| t.id != p.shooter && domain_allows(p.domain, t.domain);
    if p.homing.is_some() {
        return p.target.and_then(|id| targets.get(id)).filter(|t| hits(t));
    }
    targets.at_the_spot(p.to, p.target, hits)
}

/// `p`'s single-target hit on `t` (`systems/combat.md > SingleTargetDamage`): its Damage against `t`'s PointArmor, from
/// the side it was launched from (`systems/units.md > UnitBase > DirectionalArmor`): a projectile's hits are judged by
/// its position at launch.
fn single_hit(p: &Projectile, t: &TargetView) -> Hit {
    let directional = if t.directional_armor {
        directional_multiplier(t.facing, p.from - t.pos)
    } else {
        1.0
    };
    Hit::single(p.shooter, t.id, p.damage, t.pre_armor, t.point_armor, directional)
}

/// The removal path (`Sim::remove_objects`): the objects `gone` (sorted by id) left the game. A projectile aimed at one
/// no longer names it, and flies on to its point; one whose shooter is gone keeps its id, which no object takes again.
pub(crate) fn forget(store: &mut [Projectile], gone: &[ObjectId]) {
    for p in store {
        if p.target.is_some_and(|id| gone.binary_search(&id).is_ok()) {
            p.target = None;
        }
    }
}

impl StateHash for TargetDomain {
    fn hash(&self, h: &mut StateHasher) {
        h.tag(match self {
            TargetDomain::Ground => 0,
            TargetDomain::Air => 1,
            TargetDomain::Universal => 2,
        });
    }
}

impl StateHash for Projectile {
    fn hash(&self, h: &mut StateHasher) {
        let Projectile {
            shooter,
            owner,
            target,
            from,
            to,
            lands_at,
            damage,
            radius,
            domain,
            homing,
            burst,
            blight,
        } = self;
        shooter.hash(h);
        owner.hash(h);
        target.hash(h);
        from.hash(h);
        to.hash(h);
        lands_at.hash(h);
        damage.hash(h);
        radius.hash(h);
        domain.hash(h);
        // Only while set: a DoublyDisjointed projectile hashes as it did before homing ones existed.
        if let Some(homing) = homing {
            h.tag(1);
            homing.hash(h);
        }
        // Only while set, as for `homing`.
        if let Some(burst) = burst {
            h.tag(2);
            burst.hash(h);
        }
        // Only while set, as for `homing`.
        if let Some(blight) = blight {
            h.tag(3);
            blight.radius.hash(h);
            blight.lifetime.hash(h);
            blight.pulse.damage.hash(h);
            blight.pulse.every.hash(h);
        }
    }
}

#[cfg(test)]
mod golden;
#[cfg(test)]
mod perf;
#[cfg(test)]
mod tests;
