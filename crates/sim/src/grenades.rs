//! The thrown grenades (`AbilityArea::Thrown`), one mechanic: the Guard's Sonic Grenade
//! (`factions/syndicate/units/guard.md > Sonic Grenade (ability)`), whose burst slows the infantry round it
//! (`BuffEffect::Slow`, `crate::buffs`), and the Grenadier's EMP Grenade (`factions/syndicate/units/grenadier.md > EMP
//! Grenade (ability)`), whose burst disables the ground vehicles round it (`BuffEffect::Disable`, `crate::disabled`).
//! Each one's def (`AreaAbility::def`, the Syndicate's rules') gives it its radius, its grenade's speed, its rearm
//! time, its effect and its duration; a unit's type casts one at most ([`thrown`]).
//!
//! - **The charge**: a unit whose type casts one carries it from its creation; the throw spends it
//!   (`Object::grenade_thrown`), and without it the gate refuses its ability, with its own reject ([`spent`]:
//!   [`Reject::NoSonicGrenade`], [`Reject::NoEmpGrenade`]) (`Sim::check_throw`, `sim/throws.rs`).
//! - **The Vault gate** (`AbilityDef::requires`; `factions/syndicate/structures/vault.md`): its ability is refused
//!   while its owner has no Vault in operation (`crate::tech::counts`), whatever it carries, [`Reject::Requires`];
//!   checked at each command and again at the throw. A grenade in flight bursts whatever became of the Vault, and a
//!   new unit carries its grenade all the same.
//! - **The rearm** ([`rearms`], [`rearm`]): one that has thrown it, held in its owner's Tunnel Network while they own
//!   a Vault in operation, waits in the Vault's queue and takes one of its places as any re-arming does
//!   (`network::services`, `factions/syndicate/structures/vault.md > Throughput`); free, it carries its grenade
//!   again once its turn has run its grenade's rearm time (`AbilityDef::rearm`). Its turn's progress is
//!   `Service::grenade`, which a unit leaving the network loses: in again, it starts over.
//! - **The throw**: a `Command::Cast` of one gives the order to every caster of it that carries its grenade, a
//!   `Command::Order` of `OrderKind::ThrowGrenade` (Shift-queued) to every unit that carries one, each its own
//!   (`systems/controls/selection.md > No smart-casting`), each walking into its weapon's Range of the point first
//!   (`orders::throw_grenade`). At the throw (`Sim::step_throws`), its grenade leaves at its def's speed, straight to
//!   the point, the arrival tick fixed then (`combat::Projectile::thrown`).
//! - **The burst** ([`burst`]), in phase 5e of its arrival tick, ahead of the projectiles' blasts, with no damage:
//!   - a slow: every unit of a type it affects (every infantry unit, whoever owns it, its thrower too) whose centre is
//!     in its circle, and not in stasis, gets its slow for its duration, a restarted one for a unit that has it
//!     (`buffs::give`);
//!   - a disable: once 5e's dead are gone (`Sim::disable_round`), every unit that can be disabled
//!     (`disabled::can_be`: a ground vehicle on the surface, not in stasis) whose centre is in its circle, whoever owns
//!     it, seen or not, is disabled for its duration from then (`Sim::disable_for`), one already disabled keeping the
//!     later end (`systems/mechanics/disabled.md > Duration and overlap`).
//!
//!   The units inside a building, a carrier or the Tunnel Network aren't on the map, and so aren't in its circle.
//!
//! [`Reject::NoSonicGrenade`]: crate::sim::Reject::NoSonicGrenade
//! [`Reject::NoEmpGrenade`]: crate::sim::Reject::NoEmpGrenade
//! [`Reject::Requires`]: crate::sim::Reject::Requires

use std::collections::BTreeMap;

use glam::Vec2;

use crate::augmentation::Research;
use crate::buffs;
use crate::combat::Projectile;
use crate::defs::{AbilityArea, AreaAbility, BuffEffect};
use crate::economy::RATIO_ONE;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::network::Held;
use crate::object::Object;
use crate::progress::Progress;
use crate::sim::Reject;
use crate::sim::capabilities as cap;
use crate::units::{Tick, seconds};

/// The grenade `o`'s type throws, if it throws one: the first thrown ability among its spells (module docs).
pub fn thrown(o: &Object) -> Option<AreaAbility> {
    let spells = o.def().unit.as_ref()?.spells;
    (spells.iter())
        .filter_map(|spell| spell.cast())
        .find(|ability| matches!(ability.def().area, AbilityArea::Thrown))
}

/// Whether `o` carries a grenade it may throw: its type throws one and it hasn't thrown it (module docs).
pub fn carries(o: &Object) -> bool {
    !o.grenade_thrown && throws(o)
}

/// Whether `o`'s type throws a grenade ([`thrown`]).
pub fn throws(o: &Object) -> bool {
    thrown(o).is_some()
}

/// The gate's refusal of `ability` to units that have all thrown theirs (module docs).
pub fn spent(ability: AreaAbility) -> Reject {
    match ability {
        AreaAbility::EmpGrenade => Reject::NoEmpGrenade,
        _ => Reject::NoSonicGrenade,
    }
}

/// Whether `o` has thrown its grenade and so waits for its rearm at a Vault (module docs).
pub(crate) fn rearms(o: &Object) -> bool {
    o.grenade_thrown && throws(o)
}

/// One tick of `held`'s Vault turn at rearming its grenade, if it rearms ([`rearms`]): a tick of its grenade's rearm
/// time (`AbilityDef::rearm`), after which it carries its grenade again; a time of none, at once.
pub(crate) fn rearm(held: &mut Held) {
    let Some(ability) = thrown(&held.object).filter(|_| held.object.grenade_thrown) else {
        held.service.grenade = None;
        return;
    };
    let ticks = seconds(ability.def().rearm);
    let turn = (held.service.grenade).get_or_insert(Progress::new(ticks));
    if ticks == 0 || turn.step(RATIO_ONE) {
        held.object.grenade_thrown = false;
        held.service.grenade = None;
    }
}

/// Phase 5e of `tick`: every grenade of `store` due by then bursts, in launch order, and leaves the store, with a
/// `SimEvent::Cast` of its ability where it burst: a slow to the units of `objects` it reaches; a disable joins
/// `disabling`, its ability, its point and how much wider than its def's its circle is, for `Sim::disable_round` once
/// 5e's dead are gone (module docs). Its circle is as wide as its thrower's owner's `research` makes it now
/// (`crate::tech_effects::radius`).
pub(crate) fn burst(
    store: &mut Vec<Projectile>,
    tick: Tick,
    objects: &mut BTreeMap<ObjectId, Object>,
    research: Research,
    disabling: &mut Vec<(AreaAbility, Vec2, f32)>,
    events: &mut Vec<SimEvent>,
) {
    if !store.iter().any(|p| p.burst.is_some()) {
        return;
    }
    let mut due = Vec::new();
    store.retain(|p| match p.burst {
        Some(ability) if p.lands_at <= tick => {
            due.push((p.shooter, p.owner, ability, p.to));
            false
        }
        _ => true,
    });
    for (shooter, owner, ability, at) in due {
        let wider = crate::tech_effects::radius(research, owner, ability);
        match ability.def().effect {
            BuffEffect::Disable => disabling.push((ability, at, wider)),
            _ => {
                if let Some(owner) = owner {
                    buffs::give(objects, shooter, owner, ability, (at, 0.0, wider), tick);
                }
            }
        }
        events.push(SimEvent::Cast {
            caster: shooter,
            ability,
            at,
            facing: 0.0,
        });
    }
}

/// `Object::grenade_thrown` as a capability (`crate::sim::capabilities`): set by a throw, kept through a change of
/// kind, hashed only while set.
pub(crate) struct GrenadeCapability;

impl cap::Capability for GrenadeCapability {
    fn tags(&self) -> &'static [u8] {
        &[47]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        if o.grenade_thrown {
            h.tag(47);
        }
    }
}
