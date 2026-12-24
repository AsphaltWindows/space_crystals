//! Suppress, the Prayer-mobile's screech — `factions/cults/units/prayer_mobile.md > Abilities`: its screech;
//! `factions/cults/units/prayer_mobile.md > Placeholder stats`. Its numbers are its def's
//! (`defs::cults::units::prayer_mobile::SUPPRESS`).
//!
//! - **The status**: `suppressed until tick T`, a buff (`Object::buffs`, `crate::buffs`: at most one, until its tick,
//!   hashed and saved only while a unit has one), which the cast (`Command::Cast`, in the commands phase) gives every
//!   unit whose centre is in its arc ([`in_arc`]): it affects units only, own and enemy, air included. It lasts
//!   128 ticks (4 s), the cast's own included, and the Buffs step ends it after its last
//!   (`docs/architecture/tick-pipeline.md > Tick pipeline`). A unit already suppressed has it restarted by a recast:
//!   **Placeholder (not in the design)**, as Inspire's recast restarts the duration. The vehicle isn't in its own arc,
//!   and has no weapon anyway.
//! - **The aim** (`systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted direction cast`): F carries a
//!   point, which sets the direction only: no approach and no range on it, so a point far off aims the same 5 grid
//!   units. A point at the vehicle's centre names no direction: the arc goes along its facing (the computer players
//!   send that). Aimed within its CastArc (`ObjectDef::cast_arc`), it screeches at once and keeps its orders; outside
//!   it, the cast becomes its order, which drives it round until the point is within its arc, screeches, and leaves it
//!   standing (`Sim::casts_at_once`, `orders::cast_toward`).
//! - **The arc** ([`in_arc`]): from the vehicle's centre, where the last tick left it, along the direction to the
//!   point, 45° to each side, bounds included, out to 5 grid units from its centre, the edge included: **Placeholder
//!   (not in the design: the bounds)**, as a turret's arc (`combat::turret`) and the Shrine's circle (`crate::buffs`).
//!   A unit is in it by its centre, air units by where they count as being (`Object::pos`).
//! - **What it stops**: a unit that holds fire ([`holds_fire`]) starts no attack sequence (`combat::phases::run`), on
//!   the map or firing from inside a building (`combat::occupants`: one suppressed outside that goes in stays so
//!   there), so it fires nothing, shot, projectile or strike. A Rocketman's Target Lock is kept, but fires nothing: its
//!   lock goes on counting, and holds or breaks as it would (`combat::target_lock`); locked, it engages its target, and
//!   its first missile's sequence starts once the status is over. It keeps the target its behaviour engages, its orders
//!   and its auto-targeting: it stands in range, or goes on chasing, and attacks once the status is over (the
//!   behaviours don't read the status: the attack waits, as a raised pop-up's would).
//! - **An attack under way** as it is suppressed: **Placeholder (not in the design: an Aiming cancelled or paused, and
//!   a Firing that has begun)**: an aim is cancelled, as a new command cancels one (`systems/combat.md > Aiming`), and
//!   a shot being fired, a Cooldown and a reload under way run on to their ends (Firing and Cooldown are not
//!   interruptible, `systems/combat.md > AttackPhase`; a reload keeps counting): the hit of a Firing under way lands. A
//!   pop-up turret that retracts does the same (`crate::popup`). The sequence's next aim waits for the status's end.
//! - **No cast** ([`may_cast`]; `factions/cults/units/prayer_mobile.md > Abilities`, Suppress): it casts no ability,
//!   of any of the archetypes (`systems/mechanics/energy_and_effects.md > Cast archetypes`): an area or direction cast
//!   (`Sim::can_cast`), a grenade's throw (`sim/throws.rs`), a targeted unit cast (`sim/cast_on.rs`), a cast on itself
//!   (`sim/cast_self.rs`), a Phase Anchor or a Phase Shift (`sim/anchor.rs`), a Mirage or a Shroud
//!   (`Sim::check_spell`), and a drain toggle switched on (`Sim::check_ability`). Each cast judges it where it judges
//!   its cooldown and its energy, or its grenade: a press is refused with `Reject::Suppressed`, nothing spent or
//!   started, as one it can't afford; a queued step, and an order that casts once it has closed in or turned
//!   (`orders::cast_on`, `orders::cast_toward`, `orders::throw_grenade`), is judged at its turn, and dropped then
//!   with a `SimEvent::OrderDropped` (`Sim::step_casts`, `Sim::step_throws`, `orders::shroud`, `Sim::step_mirage`).
//! - **A channel ends** as it lands ([`lands`], from `crate::buffs::give`): a Disciple's Shroud, its current order,
//!   ends as a Mirage's cast ends it: its cloud lingers (`crate::shroud`), and the orders queued behind it go on from
//!   the tick's phase 5a. An illusion's mirror of its parent's Shroud is no channel of its own, so it never ends one
//!   (`factions/cults/units/prayer_mobile.md > Abilities`, Suppress): it mirrors for as long as its parent channels.
//! - **What it doesn't stop** (`factions/cults/units/prayer_mobile.md > Abilities`, Suppress: of the effects already
//!   running, only a channel ends): a drain toggle on stays on, and one switches off (`crate::patches`); a Target Lock
//!   is kept (above); a Refract, the timed effects on it and an anchor in flight run on. A mode is no cast
//!   (`systems/mechanics/modes.md`): it raises or lowers a Riot Shield, and converts. It moves, takes and carries out
//!   its other orders, and builds, gathers and repairs. Its weapon's numbers are as they were.

use glam::Vec2;

use crate::defs::BuffEffect;
use crate::math;
use crate::object::Object;
use crate::sim::Reject;

/// Whether a unit at `pos` is in an arc of `arc` radians in all, from `at` along `facing`, `radius` space units long
/// (module docs): its centre within half the arc of the facing, bounds included, and at most `radius` from `at`. A
/// centre right at `at` is in it.
pub fn in_arc(at: Vec2, facing: f32, arc: f32, radius: f32, pos: Vec2) -> bool {
    let to = pos - at;
    if to.length_squared() > radius * radius {
        return false;
    }
    to == Vec2::ZERO || math::wrap_angle(math::vector_angle(to) - facing).abs() <= arc / 2.0
}

/// Whether `o` holds its fire (module docs): it is suppressed, a buff of Suppress's (`BuffEffect::HoldFire`) among its
/// buffs. What phase 5e asks of every attack before it starts one.
#[inline]
pub fn holds_fire(o: &Object) -> bool {
    !o.buffs.is_empty() && (o.buffs.iter()).any(|buff| buff.ability.effect() == Some(&BuffEffect::HoldFire))
}

/// Whether `o` may cast an ability now as far as Suppress goes (module docs, no cast): not while it is suppressed, as
/// it holds its fire ([`holds_fire`]), else [`Reject::Suppressed`].
pub fn may_cast(o: &Object) -> Result<(), Reject> {
    match holds_fire(o) {
        true => Err(Reject::Suppressed),
        false => Ok(()),
    }
}

/// Suppress lands on `o` (module docs, a channel ends): a Shroud channel under way, its current order
/// (`crate::shroud::stands_channelling`), ends, as a Mirage's cast ends it (`Sim::cast_mirage`). An illusion's mirror
/// of its parent's channel is not a channel, so it goes on. Nothing else it has running ends.
pub(crate) fn lands(o: &mut Object) {
    if crate::shroud::stands_channelling(o)
        && !crate::mirage::is_illusion(o)
        && let Some(orders) = &mut o.orders
    {
        orders.current = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::PI;

    /// Suppress's arc, 90° in all, 5 grid units (320 su) long, from a vehicle at `AT` facing east (0) or south (PI/2):
    /// a centre 44° off the facing is in it, one at 46° isn't; the edges at 45° and 320 su are in, 321 su isn't; a
    /// centre behind isn't; the vehicle's own centre is.
    #[test]
    fn a_unit_is_in_the_arc_by_its_centre() {
        const AT: Vec2 = Vec2::new(1000.0, 1000.0);
        let (arc, radius) = (PI / 2.0, 320.0);
        let off = |facing: f32, degrees: f32, distance: f32| {
            AT + math::facing_vector(facing + math::degrees_to_radians(degrees)) * distance
        };
        for facing in [0.0, PI / 2.0, -PI / 2.0, PI] {
            let inside = |degrees: f32, distance: f32| in_arc(AT, facing, arc, radius, off(facing, degrees, distance));
            assert!(inside(0.0, 100.0), "{facing}: straight ahead");
            assert!(
                inside(44.0, 300.0) && inside(-44.0, 300.0),
                "{facing}: just inside the 90°"
            );
            assert!(
                !inside(46.0, 100.0) && !inside(-46.0, 100.0),
                "{facing}: just outside the 90°"
            );
            assert!(!inside(180.0, 50.0) && !inside(90.0, 50.0), "{facing}: behind, beside");
            assert!(inside(0.0, 319.9), "{facing}: inside its length");
            assert!(!inside(0.0, 321.0), "{facing}: past its length");
        }
        assert!(
            in_arc(AT, 0.0, arc, radius, AT + Vec2::new(200.0, 200.0)),
            "on the 45° bound"
        );
        assert!(
            in_arc(AT, 0.0, arc, radius, AT + Vec2::new(320.0, 0.0)),
            "on its far edge"
        );
        assert!(in_arc(AT, 1.0, arc, radius, AT), "the centre");
    }
}
