//! Cooldowns: the wait after a cast of an ability with one
//! (`AbilityDef::cooldown`), each caster's own (`Object::cooldown`, a [`Progress`]): the Radar Station's Scan, which
//! has a cooldown of 60 seconds (960 frames) per Radar Station
//! (`factions/gdo/structures/radar_station.md > Placeholder stats`).
//!
//! - **The start**: the cast sets it (`Sim::cast`, in the commands phase), and the gate refuses the caster's next cast
//!   while it is set (`Sim::can_cast`: `Reject::CoolingDown`).
//! - **The wait** ([`step`]): every tick's economy phase, the tick of the cast's included, takes each one tick on at
//!   its caster's speed, as the constructors' progress (`crate::construction`): the timers advance each frame by the
//!   speed ratio (generated ÷ consumed, capped at 100%), as production does, and producers (Deployment Center,
//!   Generators) are still never slowed (`factions/gdo/overview.md > GDOResources > Power`;
//!   `economy::PowerSummary::speed`). Once done it is dropped, and
//!   the caster casts again from the next tick. So a cast in tick `t` at full Power waits ticks `t` to `t + 959` and
//!   may cast again in tick `t + 960`; at about 59% Power (30 generated, 51 consumed, a speed of 38551 of 65536) the
//!   wait takes 1632 ticks, 102 s; a wait under way goes on at the speed of each tick (durations already running
//!   stretch from that moment on), so a Generator that brings the Power back up gives it full speed at once.

use crate::sim::capabilities as cap;
use std::collections::BTreeMap;

use crate::economy::{PowerSummary, RATIO_ONE};
use crate::ids::{ObjectId, PlayerId};
use crate::object::Object;
use crate::progress::Progress;
use crate::units::Tick;

/// The wait that a cast of an ability with a cooldown of `ticks` starts (module docs).
pub(crate) fn start(ticks: Tick) -> Progress {
    Progress::new(ticks)
}

/// Whether `o` may cast now: no wait under way (module docs).
pub fn ready(o: &Object) -> bool {
    o.cooldown.is_none()
}

/// The economy phase (module docs): every wait under way, one tick on at its caster's speed by its owner's Power in
/// `power` (`economy::power::summaries`), and dropped once done.
pub(crate) fn step(objects: &mut BTreeMap<ObjectId, Object>, power: &BTreeMap<PlayerId, PowerSummary>) {
    for o in objects.values_mut() {
        let Some(cooldown) = &mut o.cooldown else {
            continue;
        };
        let speed = o.owner.map_or(RATIO_ONE, |owner| {
            power.get(&owner).copied().unwrap_or_default().speed(o.kind)
        });
        if cooldown.step(speed) {
            o.cooldown = None;
        }
    }
}

/// `Object::cooldown` as a capability (`crate::sim::capabilities`): set by a cast. No type of the design becomes a
/// Radar Station or stops being one.
pub(crate) struct CooldownCapability;

impl cap::Capability for CooldownCapability {
    fn tags(&self) -> &'static [u8] {
        &[10]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 10, &o.cooldown);
    }
}
