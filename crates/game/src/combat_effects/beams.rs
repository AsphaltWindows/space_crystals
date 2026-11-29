//! A Laser Battery's constant beam (`factions/syndicate/units/laser_battery.md > Attack: constant beam with surges`):
//! from the end of its aim, while its attack sequence runs on a target its turret has locked, a thin line The held
//! beams ([`HeldBeams`]): through the next surge's aim at the target its last surge hit, and the tick between two
//! sequences, while its turret through the next surge's aim at the target its last surge hit, and the tick between two
//! sequences, while its turret still locks it. Its surges are the shots' tracers (`super::Tracer`, a surge's
//! `SimEvent::Attacked`), brighter and thicker along the same line. Placeholder look. Like every shot it shows only
//! over the viewer's Visible tiles (`super::visible_spans`).

use std::collections::BTreeMap;

use bevy::prelude::*;
use sc_sim::{AttackPhase, ObjectId, ObjectKind, Sim, Tick, relay, surge};

use super::visible_spans;
use crate::fog::Sight;
use crate::object_render::flight_lift;
use crate::tuning::ClientTuning;

/// A beam to draw: its two ends (space units, at the interpolated positions), how high each is lifted
/// (`crate::object_render::flight_lift`), and the parts of its line the viewer sees (fractions of the way).
#[derive(Clone, Debug, PartialEq)]
pub struct Beam {
    pub from: Vec2,
    pub to: Vec2,
    pub lift: (f32, f32),
    pub spans: Vec<(f32, f32)>,
}

/// The targets the beams hold between surges (module docs): for each object whose attack has surges, the target of
/// its last surge and the tick it hit, while its turret still locks that target. `super::collect_effects` feeds it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeldBeams(BTreeMap<ObjectId, (ObjectId, Tick)>);

impl HeldBeams {
    /// `attacker`'s shot at `target` in `tick` (`SimEvent::Attacked`): a surge, if its attack has them.
    pub fn shot(&mut self, sim: &Sim, tick: Tick, attacker: ObjectId, target: ObjectId) {
        if sim.object(attacker).is_some_and(|o| surge::of_kind(o.kind).is_some()) {
            self.0.insert(attacker, (target, tick));
        }
    }

    /// Drops each hold whose object is gone, or whose turret locks another target or none.
    pub fn prune(&mut self, sim: &Sim) {
        self.0
            .retain(|&id, &mut (target, _)| sim.object(id).and_then(|o| o.attack.as_ref()?.locked()) == Some(target));
    }

    /// The ticks since `id`'s last surge at `target`, if its beam holds on it.
    fn since(&self, sim: &Sim, id: ObjectId, target: ObjectId) -> Option<Tick> {
        let &(held, tick) = self.0.get(&id)?;
        (held == target).then(|| sim.tick().saturating_sub(tick))
    }
}

/// `kind`'s attack cycle, Aim + Firing + Cooldown + Reload ticks: the time from one surge to the next.
fn cycle(kind: ObjectKind) -> Tick {
    let attack = kind.def().unit.as_ref().and_then(|unit| unit.attack);
    attack.map_or(0, |a| {
        Tick::from(a.aim_ticks + a.firing_ticks + a.cooldown_ticks + a.reload_ticks)
    })
}

/// The beams of every object whose attack has surges and is firing at a locked target now, or holds on it between two
/// surges (`held`), as `sight` shows them.
pub fn beams(sim: &Sim, held: &HeldBeams, sight: &Sight, alpha: f32, tuning: &ClientTuning) -> Vec<Beam> {
    let mut beams = Vec::new();
    let line = |o: &sc_sim::Object, target: &sc_sim::Object| {
        let from = o.prev_pos.lerp(o.pos, alpha);
        let to = target.prev_pos.lerp(target.pos, alpha);
        let spans = visible_spans(sight, from, to);
        let lift = (
            flight_lift(o.kind, &tuning.look),
            flight_lift(target.kind, &tuning.look),
        );
        (!spans.is_empty()).then_some(Beam { from, to, lift, spans })
    };
    for o in sim
        .objects()
        .filter(|o| surge::of_kind(o.kind).is_some() || relay::armed(o))
    {
        let Some(state) = o.attack.as_ref() else {
            continue;
        };
        let Some(locked) = state.locked() else {
            continue;
        };
        // An armed Prism's beam stays on its target while its turret locks it: its surges are its Batteries'.
        if relay::armed(o) {
            beams.extend(sim.object(locked).and_then(|target| line(o, target)));
            continue;
        }
        let since = held.since(sim, o.id, locked);
        let beam_on = match state.phase {
            Some(AttackPhase::Firing { .. } | AttackPhase::Cooldown | AttackPhase::Reloading) => true,
            // The next surge's aim at the target it holds, and the tick between two sequences, until a surge is due.
            Some(AttackPhase::Aiming { target }) => target == locked && since.is_some(),
            None => since.is_some_and(|ticks| ticks < cycle(o.kind)),
            Some(_) => false,
        };
        let Some(target) = beam_on.then_some(locked).and_then(|id| sim.object(id)) else {
            continue;
        };
        beams.extend(line(o, target));
    }
    beams
}

/// The beams of the relays, one per link (module docs of `sc_sim::relay`): from each relaying Battery to the Prism it
/// locked onto, and on from each Prism of its chain to the next, to the armed one at its end, as `sight` shows them.
/// Between surges these are the thin harmless line `factions/syndicate/units/laser_battery.md > Relay (ability,
/// deployed only) > Firing` has stay visible; the armed Prism's own beam to its target is [`beams`]'.
pub fn relay_beams(sim: &Sim, sight: &Sight, alpha: f32, tuning: &ClientTuning) -> Vec<Beam> {
    let mut beams = Vec::new();
    let at = |o: &sc_sim::Object| (o.prev_pos.lerp(o.pos, alpha), flight_lift(o.kind, &tuning.look));
    for o in sim.objects() {
        let Some(sc_sim::relay::Relay::Lock(chain)) = &o.relay else {
            continue;
        };
        let path = std::iter::once(o).chain(chain.iter().filter_map(|&id| sim.object(id)));
        let points: Vec<_> = path.map(at).collect();
        for pair in points.windows(2) {
            let ((from, from_lift), (to, to_lift)) = (pair[0], pair[1]);
            let spans = visible_spans(sight, from, to);
            if !spans.is_empty() {
                beams.push(Beam {
                    from,
                    to,
                    lift: (from_lift, to_lift),
                    spans,
                });
            }
        }
    }
    beams
}

#[cfg(test)]
mod tests {
    use sc_sim::testing::{ScenarioBuilder, TestSim};
    use sc_sim::{Faction, OrderKind, PlayerId, SimEvent, SpawnAt, TilePos};

    use super::*;

    const P1: PlayerId = PlayerId(1);
    const P2: PlayerId = PlayerId(2);

    /// Player 1's Laser Battery (1) 5 GU west of player 2's Factory (2), on flat ground; auto-targeting off.
    fn duel() -> TestSim {
        let scenario = ScenarioBuilder::new(&vec![".".repeat(32); 16].join("\n"))
            .faction(P1, Faction::Syndicate)
            .faction(P2, Faction::Gdo)
            .spawn(
                ObjectKind::LaserBattery,
                Some(P1),
                SpawnAt::Point(Vec2::new(352.0, 480.0)),
            )
            .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(8, 6)))
            .build();
        let mut t = TestSim::new(scenario);
        t.without_auto_targeting();
        t.order_at(2, P1, &[ObjectId(1)], OrderKind::Attack(ObjectId(2)), false);
        t
    }

    /// Feeds `held` the shots of the tick just run and prunes it, as `super::super::collect_effects` does.
    fn hold(held: &mut HeldBeams, t: &TestSim) {
        let now = t.sim().tick();
        for (tick, e) in t.events().iter().filter(|(tick, _)| *tick == now) {
            if let SimEvent::Attacked { attacker, target, .. } = *e {
                held.shot(t.sim(), *tick, attacker, target);
            }
        }
        held.prune(t.sim());
    }

    fn drawn(t: &TestSim, held: &HeldBeams) -> Vec<Beam> {
        let sight = Sight::new(t.sim(), P1, true);
        beams(t.sim(), held, &sight, 1.0, &ClientTuning::BUILTIN)
    }

    /// The beam is constant: none through the first aim, then one from the Battery to the Factory in every tick,
    /// between the surges too, through the next surges' aims at it and the ticks between two sequences, and none once
    /// the Battery stops.
    #[test]
    fn the_beam_holds_from_the_end_of_the_aim_while_it_fires() {
        let mut t = duel();
        let mut held = HeldBeams::default();
        let (mut started, mut phases) = (false, Vec::new());
        for tick in 1..100 {
            t.run_until(tick);
            hold(&mut held, &t);
            let phase = t
                .sim()
                .object(ObjectId(1))
                .unwrap()
                .attack
                .as_ref()
                .and_then(|a| a.phase);
            started |= !matches!(phase, None | Some(AttackPhase::Aiming { .. }));
            if !started {
                assert_eq!(drawn(&t, &held), [], "still aiming at {tick}");
                continue;
            }
            let [beam] = &drawn(&t, &held)[..] else {
                panic!("one beam at {tick} ({phase:?}): {:?}", drawn(&t, &held));
            };
            assert_eq!(beam.from, t.sim().object(ObjectId(1)).unwrap().pos);
            assert_eq!(beam.to, t.sim().object(ObjectId(2)).unwrap().pos);
            phases.push(phase);
        }
        assert!(
            phases.iter().any(|p| matches!(p, Some(AttackPhase::Aiming { .. }))),
            "drawn through an aim at the same target: {phases:?}"
        );
        assert!(phases.contains(&None), "and between two sequences: {phases:?}");
        t.order_at(101, P1, &[ObjectId(1)], OrderKind::Stop, false);
        t.run_until(120);
        hold(&mut held, &t);
        assert_eq!(drawn(&t, &held), [], "stopped");
    }
}
