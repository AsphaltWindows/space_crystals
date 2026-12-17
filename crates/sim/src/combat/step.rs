//! Phase 5e's run (`super`, module docs): the attacks of the tick, the projectiles due, and the tick's list of hits
//! applied together.

use std::collections::BTreeMap;

use super::{AttackPhase, Projectile, damage};
use super::{
    AttackState, Threats, WeaponSlots, Weapons, occupants, phases, power, projectiles, structures, target_lock,
    targeting, weapons,
};
use crate::aircraft;
use crate::augmentation::Research;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::map::Map;
use crate::movement;
use crate::network::Held;
use crate::object::Object;
use crate::popup;
use crate::shroud::Clouds;
use crate::toggle;
use crate::units::Tick;
use crate::vision::{Hiding, Vision};

/// Phase 5e of `tick` (`docs/movement.md > 4`): every unit before `first_new`, in id order, runs one tick of its attack
/// sequence against a snapshot of the targets taken before any of them acts, and so does every complete structure that
/// attacks, having picked its target first ([`structures`]; none while `auto_targeting` is off, as no unit auto-targets
/// then: `DebugCommand::SetAutoTargeting`), and the projectiles they launch join `projectiles`, the store
/// (`Sim::projectiles`), once its homing projectiles have flown on (`projectiles::steer`); then the projectiles due
/// land, in launch order, their blasts' hits ahead of the tick's new hits on the list; then the tick's hits are applied
/// together, and each reveals its attacker to the owner of the object hit if that player didn't see it. Returns the
/// objects destroyed, in id order, for the removal path (`Sim::remove_objects`). A death that removes a blocking
/// footprint must re-sync the grids (`paths::sync`), as phase 5b does. `vision` is the last tick's: what each owner
/// sees, all through the phase (the reveals don't change what it sees of tiles). `turns` holds the angle phase 5d of
/// this tick turned each unit: the aim turns a unit only by what is left of its TurnRate (one budget per tick). Each
/// attacks with its weapon as its Augmentations make it, at its owner's levels in `research` ([`super::weapon`]). While
/// there is a cloud (`Sim::clouds`), the hits on objects under one from outside it go into its buffer before the list
/// is applied (`damage::absorb`), each still revealing its attacker as a hit does, and the buffers due follow the
/// tick's hits on the list (`damage::release`), revealing no one. A unit whose type has a Target Lock runs its sequence
/// through the lock's tick (`target_lock::step`), with its locked missiles too. A unit its attack spent
/// (`phases::Volley::spent`, the operator's drone) is among the objects destroyed. An aircraft spends a round of its
/// ammo with each shot (`crate::aircraft`), and attacks nothing with none left, its sequence under way running on to
/// its end; those whose last round went in the tick join `emptied`, in the order they fired, for their return
/// (`Sim::send_home`).
#[expect(
    clippy::too_many_arguments,
    reason = "phase 5e's state, in the parts of the sim it reads and writes"
)]
pub(crate) fn step(
    objects: &mut BTreeMap<ObjectId, Object>,
    held: &mut BTreeMap<ObjectId, Held>,
    map: &Map,
    vision: &mut Vision,
    projectiles: &mut Vec<Projectile>,
    turns: &movement::Turns,
    first_new: ObjectId,
    tick: Tick,
    auto_targeting: bool,
    power_free: bool,
    research: Research,
    clouds: &mut Clouds,
    emptied: &mut Vec<ObjectId>,
    relayed: &[crate::relay::Feed],
    disabling: &mut Vec<(crate::defs::AreaAbility, glam::Vec2, f32)>,
    events: &mut Vec<SimEvent>,
) -> Vec<ObjectId> {
    // A structure that attacks is always busy: it looks for its targets in this phase. So is a turret with a target
    // locked, which it turns toward, and a unit with a Target Lock under way.
    let busy = |o: &Object| {
        o.attack.as_ref().is_some_and(|a| {
            a.target.is_some()
                || a.location.is_some()
                || a.phase.is_some()
                || a.locked().is_some()
                || a.target_lock.is_some()
                || o.placement.is_some()
        })
    };
    // So is a unit inside a building whose occupants fire (`occupants`).
    let inside = occupants::firing(objects, held, first_new);
    // And a cloud's release due (`crate::shroud`).
    let releases = !clouds.is_empty() && clouds.due(tick);
    if projectiles.is_empty()
        && inside.is_empty()
        && !releases
        && relayed.is_empty()
        && !objects.range(..first_new).any(|(_, o)| busy(o))
    {
        return Vec::new();
    }
    let targets =
        targeting::Targets::snapshot(map, objects, vision, research).with_occupants(&Threats::of(objects, held));
    // Where each attack leaves from, kept only while there is a cloud to absorb its hits.
    let shrouded = !clouds.list().is_empty();
    let mut volley = phases::Volley::new(tick, shrouded);
    // The owners' Power, which slows a consumer structure's weapon (`power`), only while one attacks.
    let powered = power::summaries(objects, first_new, power_free);
    for o in objects.range_mut(..first_new).map(|(_, o)| o) {
        // `factions/colonists/units/weapon_conversion.md`: a unit converting its weapon attacks nothing; what it
        // engages waits for the new weapon (`conversion`).
        if toggle::holds_still(o) {
            continue;
        }
        // A unit in stasis attacks nothing, its attack sequence and turret kept as they are (`crate::stasis`).
        if crate::stasis::holds(o) {
            continue;
        }
        // Not an aircraft out of ammo (`aircraft::armed`), as behind a raised Riot Shield, nor one on
        // an Airfield's slot, which holds fire there (`aircraft::may_fire`).
        // Nor one that can't act (`crate::acts::can_act`; but for one in stasis, left above): in a Transport's delay
        // (`crate::transport`) or disabled (`crate::disable`), its cooldown or reload runs on, and its turret, with
        // nothing to aim at, holds its facing.
        let may_attack =
            toggle::allows_attack(o) && aircraft::may_fire(o) && !crate::relay::locked_in(o) && crate::acts::can_act(o);
        // The weapon in hand: the form's, which a Legionnaire whose conversion waits still fights with; its shape and
        // its turn rate are its type's, the same in either form. A structure's is its type's. With its Augmentations'
        // effects.
        // A unit with two weapons: its sequence's target picks the one in hand (`super::take_weapon`).
        let held = super::weapons_in_hand(o);
        if held.two_held()
            && let Some(slot) = (o.attack.as_ref()).and_then(|state| wanted(o.kind, state, held, &targets))
        {
            super::take_weapon(o, slot, crate::kept_reloads::Clock { now: tick, research });
        }
        let mut slots = WeaponSlots::default();
        let in_hand = weapons(o, research, &mut slots);
        let Some(attrs) = in_hand.cycling() else {
            continue;
        };
        if o.attack.is_none() {
            continue;
        }
        // A structure that attacks: only once complete; it picks its own targets.
        let structure = o.def().unit.is_none();
        if structure && !o.is_operational() {
            continue;
        }
        // A pop-up turret fires only while raised (`popup::may_fire`; lowered, it is underground).
        let may_fire = popup::may_fire(o);
        let sight = o.owner.and_then(|owner| vision.player(owner));
        let mut shooter = phases::Shooter::new(map, o, attrs, sight, turns.angle(o.id));
        if in_hand.two_held() {
            shooter = shooter.holding(in_hand);
        }
        shooter.speed = power::speed(powered.as_ref(), o);
        // An armed Prism surges are its relaying units (`crate::relay::Feed`). It picks its own targets as a
        // structure does, but while an Attack order directs it.
        let feed = (relayed.binary_search_by_key(&o.id, |feed| feed.prism).ok()).map(|i| &relayed[i]);
        if let Some(feed) = feed {
            shooter = shooter.relayed(feed);
        }
        let relay_picks = feed.is_some() && crate::relay::picks_own(o);
        // A unit whose type has a Target Lock, with its locked missiles (`target_lock`).
        let lock = (o.def().unit.as_ref()).and_then(|unit| unit.target_lock);
        let lock_attrs = lock.map(|def| target_lock::attrs(attrs, &def));
        let locked = (lock_attrs.as_ref()).map(|attrs| phases::Shooter::new(map, o, attrs, sight, turns.angle(o.id)));
        let kind = o.kind;
        let Some(state) = &mut o.attack else {
            continue;
        };
        if !may_attack {
            state.engage(None);
            state.lock(None);
        }
        if structure {
            structures::pick(state, &shooter, &targets, auto_targeting);
            structures::face(state, &mut o.facing, &shooter, &targets);
        }
        if relay_picks && !structure {
            structures::pick(state, &shooter, &targets, auto_targeting);
        }
        if !may_fire {
            // It keeps the target it picked, which it rises for and faces from its first rising frame, and starts no
            // sequence: an aim is cancelled, and a shot or a reload under way runs on to its end.
            if matches!(
                state.phase,
                Some(AttackPhase::Aiming { .. } | AttackPhase::AimingAt { .. })
            ) {
                state.cancel();
            }
            if state.phase.is_none() {
                continue;
            }
        }
        match (lock, &locked) {
            (Some(def), Some(locked)) => target_lock::step(
                state,
                &mut o.facing,
                kind,
                &def,
                &shooter,
                locked,
                &targets,
                &mut volley,
                events,
            ),
            _ => phases::run(state, &mut o.facing, &shooter, &targets, &mut volley, events),
        }
    }
    occupants::step(
        &inside,
        objects,
        held,
        map,
        vision,
        &targets,
        auto_targeting,
        research,
        &mut volley,
        events,
    );
    // The homing projectiles in flight fly on, those launched in this tick from the next on.
    projectiles::steer(projectiles, tick, &targets);
    projectiles.append(&mut volley.launched);
    // The rounds the aircraft fired in the tick (`phases::Volley::rounds`), each one spent.
    for id in std::mem::take(&mut volley.rounds) {
        if objects.get_mut(&id).is_some_and(aircraft::spend) {
            emptied.push(id);
        }
    }
    // The charge the tick's surges used (`phases::Volley::surges`), spent from their pools (`crate::surge`).
    for (id, used) in std::mem::take(&mut volley.surges) {
        if let Some(o) = objects.get_mut(&id) {
            crate::surge::spend(o, used);
        }
    }
    // The units whose attack reached Firing come out of Refract (`crate::refract`), before their shots land.
    for id in std::mem::take(&mut volley.fired) {
        if let Some(o) = objects.get_mut(&id) {
            crate::refract::end(o, crate::refract::RefractEnd::Fired, events);
        }
    }
    // The blasts first: due projectiles land before this tick's new hits are applied.
    let mut hits = Vec::new();
    let mut origins = damage::Origins::new(shrouded);
    crate::grenades::burst(projectiles, tick, objects, research, disabling, events);
    projectiles::land(projectiles, tick, &targets, &mut hits, &mut origins, events);
    origins.append(std::mem::take(&mut volley.origins), hits.len());
    hits.append(&mut volley.hits);
    // Shroud: the hits under a cloud from outside it into its buffer, then the buffers due, after the tick's
    // own hits (`damage::absorb`, `damage::release`). Nothing of it runs without a cloud.
    let mut absorbed = Vec::new();
    let own = if clouds.is_empty() {
        hits.len()
    } else {
        absorbed = damage::absorb(clouds, &mut hits, &origins, &targets, tick);
        let own = hits.len();
        damage::release(clouds, &targets, tick, &mut hits, events);
        own
    };
    let mut dead = damage::apply(objects, &hits, vision, events);
    // The idle units an enemy damaged answer it in their next turn (`super::answer`).
    super::answer::record(objects, held, &hits);
    // The units their attack spent (`phases::Volley::spent`): the drones that exploded leave with the tick's
    // dead, each with a `SimEvent::Died`, once their blasts have landed, unless a hit of the tick killed them already.
    for id in std::mem::take(&mut volley.spent) {
        let Some(o) = objects.get(&id).filter(|_| !dead.contains(&id)) else {
            continue;
        };
        events.push(SimEvent::Died {
            id,
            kind: o.kind,
            owner: o.owner,
            pos: o.pos,
            hiding: Hiding::of(o, vision),
        });
        dead.push(id);
    }
    dead.sort_unstable();
    // (`core/vision.md > Attacks from outside vision`): a blast reveals its attacker as a shot does, here, when its
    // damage lands, not at the throw; to each damaged object's owner (every hit takes something, so a dodged
    // blast reveals nobody); and only if the attacker is still alive: one that died during the flight is out of the
    // game. One killed in this tick, by its own blast too, leaves with the tick's dead, unseen. A unit firing from
    // inside a building reveals the building (`occupants::building_of`). (`factions/cults/units/disciple.md > Spells >
    // Shroud`, Reveals): the hits a cloud absorbed (`damage::absorb`) reveal as the tick's own do, and a release's
    // (`hits[own..]`, `damage::release`) none.
    for hit in hits[..own].iter().chain(&absorbed) {
        let victim = objects.get(&hit.target).and_then(|o| o.owner);
        let attacker = (objects.get(&hit.attacker)).or_else(|| occupants::building_of(objects, held, hit.attacker));
        if let (Some(victim), Some(attacker)) = (victim, attacker) {
            vision.reveal(victim, attacker, tick);
        }
    }
    dead
}

/// The slot of the weapon `held` that the sequence of a unit of `kind` in `state` wants
/// (`systems/mechanics/multiple_weapons.md > Rules`): the one that can target the ground at a location
/// (`Weapons::ground_slot`), else the one for the object it aims at (`Weapons::slot_for_target`): a turret's
/// LockedTarget, a base's target. `None` while it aims at nothing, or at an object out of the game.
fn wanted(
    kind: crate::defs::ObjectKind,
    state: &AttackState,
    held: Weapons,
    targets: &targeting::Targets,
) -> Option<u8> {
    if state.location.is_some() {
        return Some(held.ground_slot());
    }
    let turret = kind.def().unit.as_ref().is_some_and(|unit| unit.has_turret());
    let aimed = if turret { state.locked() } else { state.target }?;
    Some(held.slot_for_target(targets.get(aimed)?.domain))
}
