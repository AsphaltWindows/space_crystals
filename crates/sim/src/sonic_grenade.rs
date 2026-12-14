//! The Grenadier's Sonic Grenade (`factions/syndicate/units/grenadier.md > Sonic Grenade (ability)`): an area ability
//! (`AreaAbility::SonicGrenade`, its numbers `SyndicateRules::sonic_grenade`) thrown at a point
//! (`AbilityArea::Thrown`), whose burst slows the infantry round it (`BuffEffect::Slow`, `crate::buffs`).
//!
//! - **The charge**: a unit whose type casts it carries one from its creation; the throw spends it
//!   (`Object::grenade_thrown`), and without it the gate refuses the ability, [`Reject::NoSonicGrenade`]
//!   (`Sim::check_throw`, `sim/throws.rs`).
//! - **The rearm** ([`rearms`], [`rearm`]): one that has thrown it, held in its owner's Tunnel Network while they own
//!   a Vault in operation, waits in the Vault's queue and takes one of its places as any re-arming does
//!   (`network::services`, `factions/syndicate/structures/vault.md > Throughput`); free, it carries its grenade
//!   again once its turn has run the grenade's rearm time (`AbilityDef::rearm`;
//!   `factions/syndicate/units/grenadier.md > Sonic Grenade placeholders`). Its turn's progress is
//!   `Service::grenade`, which a unit leaving the network loses: in again, it starts over.
//! - **The throw**: a `Command::Cast` of it, or a `Command::Order` of `OrderKind::ThrowGrenade` (Shift-queued), gives
//!   that order to every caster that carries one (`systems/controls/selection.md > No smart-casting`), each walking
//!   into its weapon's Range of the point first (`orders::throw_grenade`). At the throw (`Sim::step_throws`), its
//!   grenade leaves as its own grenade would (`combat::Projectile::thrown`): at its ProjectileSpeed, straight to the
//!   point, the arrival tick fixed then.
//! - **The burst** ([`burst`]), in phase 5e of its arrival tick, ahead of the projectiles' blasts: no damage; every
//!   unit of a type it affects (every infantry unit, whoever owns it, its thrower too) whose centre is in its circle,
//!   and not in stasis, gets its slow for its duration, a restarted one for a unit that has it (`buffs::give`). The
//!   units inside a building, a carrier or the Tunnel Network aren't on the map, and so aren't in it.
//!
//! [`Reject::NoSonicGrenade`]: crate::sim::Reject::NoSonicGrenade

use std::collections::BTreeMap;

use crate::buffs;
use crate::combat::Projectile;
use crate::defs::AreaAbility;
use crate::economy::RATIO_ONE;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::network::Held;
use crate::object::Object;
use crate::progress::Progress;
use crate::sim::capabilities as cap;
use crate::units::{Tick, seconds};

/// Whether `o` carries a grenade it may throw: its type casts a thrown ability (`AbilityArea::Thrown`) and it hasn't
/// thrown it (module docs).
pub fn carries(o: &Object) -> bool {
    !o.grenade_thrown && throws(o)
}

/// Whether `o`'s type casts the Sonic Grenade.
pub fn throws(o: &Object) -> bool {
    buffs::casts(o, crate::defs::AreaAbility::SonicGrenade)
}

/// Whether `o` has thrown its grenade and so waits for its rearm at a Vault (module docs).
pub(crate) fn rearms(o: &Object) -> bool {
    o.grenade_thrown && throws(o)
}

/// One tick of `held`'s Vault turn at rearming its grenade, if it rearms ([`rearms`]): a tick of the grenade's rearm
/// time (`AbilityDef::rearm`), after which it carries its grenade again; a time of none, at once.
pub(crate) fn rearm(held: &mut Held) {
    if !rearms(&held.object) {
        held.service.grenade = None;
        return;
    }
    let ticks = seconds(AreaAbility::SonicGrenade.def().rearm);
    let turn = (held.service.grenade).get_or_insert(Progress::new(ticks));
    if ticks == 0 || turn.step(RATIO_ONE) {
        held.object.grenade_thrown = false;
        held.service.grenade = None;
    }
}

/// Phase 5e of `tick`: every burst projectile of `store` due by then bursts, in launch order, and leaves the store: its
/// slow to the units of `objects` it reaches (module docs), with a `SimEvent::Cast` of its ability where it burst.
pub(crate) fn burst(
    store: &mut Vec<Projectile>,
    tick: Tick,
    objects: &mut BTreeMap<ObjectId, Object>,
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
        if let Some(owner) = owner {
            buffs::give(objects, shooter, owner, ability, (at, 0.0), tick);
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
