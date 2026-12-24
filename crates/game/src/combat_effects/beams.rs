//! The held beams: a line from a shooter to its target for as long as its attack holds on it, drawn from the end of its
//! aim. A Laser Battery's constant beam (`factions/syndicate/units/laser_battery.md > Attack: constant beam with
//! surges`) is held through its sequences on a target its turret has locked, and between two surges
//! ([`HeldBeams`]); its surges are the shots' tracers (`super::Tracer`, a surge's `SimEvent::Attacked`), brighter and
//! thicker along the same line. A kind whose [`ShotStyle`] is [`ShotStyle::HeldBeam`] holds one on the target it attacks
//! (its locked target, or its order's), through Firing, Cooldown and Reloading and the aims at the same target between,
//! in its owner's colour; each of its hits flashes along it the same way. Placeholder look. Like every shot they show
//! only over the viewer's Visible tiles (`super::visible_spans`).

use std::collections::BTreeMap;

use bevy::prelude::*;
use sc_sim::{AttackPhase, Object, ObjectId, ObjectKind, Sim, Tick, relay, surge};

use super::{ShotStyle, visible_spans};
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
    /// Whose beam it is, for a held beam's colour (`ShotStyle::HeldBeam`); none: a Syndicate laser's red.
    pub owner: Option<sc_sim::PlayerId>,
    /// Where it leaves its shooter, su in view axes from the shooter's drawn ground point, as a shot does
    /// (`super::Tracer::muzzle`): the muzzle of its last shot it holds, else of the tick its attack's phase began
    /// ([`beams`]); none: `super::draw::MUZZLE_LIFT` up, as for a relay's link.
    pub muzzle: Option<Vec2>,
}

/// How `kind`'s shots are drawn (`ShotStyle::of`): what the beams are asked with, which tests replace.
pub fn style_of(kind: ObjectKind) -> ShotStyle {
    ShotStyle::of(Some(kind))
}

/// Whether `kind`'s style holds a beam on its target ([`ShotStyle::HeldBeam`]).
fn holds(kind: ObjectKind, style: &impl Fn(ObjectKind) -> ShotStyle) -> bool {
    style(kind) == ShotStyle::HeldBeam
}

/// The target `o`'s attack holds on: its turret's lock, or, for a held-beam kind, its order's target.
fn tracked(o: &sc_sim::Object, held_kind: bool) -> Option<ObjectId> {
    let state = o.attack.as_ref()?;
    state.locked().or_else(|| held_kind.then_some(state.target).flatten())
}

/// The targets the beams hold between surges (module docs): for each object whose attack has surges, the target of
/// its last surge and the tick it hit, while its turret still locks that target. `super::collect_effects` feeds it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeldBeams(BTreeMap<ObjectId, (ObjectId, Tick)>);

impl HeldBeams {
    /// `attacker`'s shot at `target` in `tick` (`SimEvent::Attacked`): a surge, if its attack has them.
    pub fn shot(
        &mut self,
        sim: &Sim,
        tick: Tick,
        attacker: ObjectId,
        target: ObjectId,
        style: impl Fn(ObjectKind) -> ShotStyle,
    ) {
        if sim
            .object(attacker)
            .is_some_and(|o| surge::of_kind(o.kind).is_some() || holds(o.kind, &style))
        {
            self.0.insert(attacker, (target, tick));
        }
    }

    /// Drops each hold whose object is gone, or whose attack is on another target or none, or whose target is gone.
    pub fn prune(&mut self, sim: &Sim, style: impl Fn(ObjectKind) -> ShotStyle) {
        self.0.retain(|&id, &mut (target, _)| {
            sim.object(id).and_then(|o| tracked(o, holds(o.kind, &style))) == Some(target)
                && sim.object(target).is_some()
        });
    }

    /// The tick of `id`'s last surge at `target`, if its beam holds on it.
    fn last(&self, id: ObjectId, target: ObjectId) -> Option<Tick> {
        let &(held, tick) = self.0.get(&id)?;
        (held == target).then_some(tick)
    }

    /// The ticks since `id`'s last surge at `target`, if its beam holds on it.
    fn since(&self, sim: &Sim, id: ObjectId, target: ObjectId) -> Option<Tick> {
        let &(held, tick) = self.0.get(&id)?;
        (held == target).then(|| sim.tick().saturating_sub(tick))
    }
}

/// `o`'s attack cycle, Aim + Firing + Cooldown + Reload ticks, of the weapon in hand (`AttackState::weapon`): the time
/// from one surge to the next.
fn cycle(o: &Object) -> Tick {
    let attack = sc_sim::combat::weapons_in_hand(o).cycling();
    attack.map_or(0, |a| {
        Tick::from(a.aim_ticks + a.firing_ticks + a.cooldown_ticks + a.reload_ticks)
    })
}

/// The beams of every object whose attack has surges and is firing at a locked target now, or holds on it between two
/// surges (`held`), as `sight` shows them, each from the muzzle its shooter fired from in a tick (`muzzle`: su in
/// view axes from its drawn ground point, as `crate::sprites::Muzzles::of` gives it).
pub fn beams(
    sim: &Sim,
    held: &HeldBeams,
    sight: &Sight,
    alpha: f32,
    tuning: &ClientTuning,
    style: impl Fn(ObjectKind) -> ShotStyle,
    muzzle: impl Fn(ObjectId, Tick) -> Option<Vec2>,
) -> Vec<Beam> {
    let mut beams = Vec::new();
    let line = |o: &sc_sim::Object, target: &sc_sim::Object| {
        let from = o.prev_pos.lerp(o.pos, alpha);
        let to = target.prev_pos.lerp(target.pos, alpha);
        let spans = visible_spans(sight, from, to);
        let lift = (
            flight_lift(o.kind, &tuning.look),
            flight_lift(target.kind, &tuning.look),
        );
        let owner = holds(o.kind, &style).then_some(o.owner).flatten();
        let phase_began = || sim.tick().saturating_sub(o.attack.as_ref().map_or(0, |a| a.elapsed));
        let fired = held.last(o.id, target.id).unwrap_or_else(phase_began);
        (!spans.is_empty()).then_some(Beam {
            from,
            to,
            lift,
            spans,
            owner,
            muzzle: muzzle(o.id, fired),
        })
    };
    for o in sim
        .objects()
        .filter(|o| surge::of_kind(o.kind).is_some() || holds(o.kind, &style) || relay::armed(o))
    {
        let Some(state) = o.attack.as_ref() else {
            continue;
        };
        let Some(locked) = tracked(o, holds(o.kind, &style)) else {
            continue;
        };
        // An armed Prism's beam stays on its target while its turret locks it: its surges are its Batteries'.
        if relay::armed(o) {
            beams.extend(sim.object(locked).and_then(|target| line(o, target)));
            continue;
        }
        let since = held.since(sim, o.id, locked);
        let beam_on = match state.phase {
            Some(AttackPhase::Firing { .. }) => true,
            // A held beam ends with the attack on its target; a Battery's turret keeps its lock, which `locked` is.
            Some(AttackPhase::Cooldown | AttackPhase::Reloading) => !holds(o.kind, &style) || since.is_some(),
            // The next surge's aim at the target it holds, and the tick between two sequences, until a surge is due.
            Some(AttackPhase::Aiming { target }) => target == locked && since.is_some(),
            None => since.is_some_and(|ticks| ticks < cycle(o)),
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
                    owner: None,
                    muzzle: None,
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
                held.shot(t.sim(), *tick, attacker, target, style_of);
            }
        }
        held.prune(t.sim(), style_of);
    }

    fn drawn(t: &TestSim, held: &HeldBeams) -> Vec<Beam> {
        let sight = Sight::new(t.sim(), P1, true);
        beams(t.sim(), held, &sight, 1.0, &ClientTuning::BUILTIN, style_of, |_, _| {
            None
        })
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

    /// The Militant, a stand-in for a kind with a held beam or a streak: only its style differs from a tracer's.
    fn styled(style: ShotStyle) -> impl Fn(ObjectKind) -> ShotStyle + Copy {
        move |kind| {
            if kind == ObjectKind::Militant {
                style
            } else {
                style_of(kind)
            }
        }
    }

    /// Player 1's Militant (1) ordered to attack player 2's Factory (2), with a second Factory (3) to the south.
    fn militant() -> TestSim {
        let scenario = ScenarioBuilder::new(&vec![".".repeat(32); 16].join("\n"))
            .faction(P1, Faction::Cults)
            .faction(P2, Faction::Gdo)
            .spawn(ObjectKind::Militant, Some(P1), SpawnAt::Point(Vec2::new(352.0, 480.0)))
            .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(8, 6)))
            .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(8, 9)))
            .build();
        let mut t = TestSim::new(scenario);
        t.without_auto_targeting();
        t.order_at(2, P1, &[ObjectId(1)], OrderKind::Attack(ObjectId(2)), false);
        t
    }

    fn drawn_as(t: &TestSim, held: &HeldBeams, player: PlayerId, style: ShotStyle) -> Vec<Beam> {
        let sight = Sight::new(t.sim(), player, true);
        beams(
            t.sim(),
            held,
            &sight,
            1.0,
            &ClientTuning::BUILTIN,
            styled(style),
            |_, _| None,
        )
    }

    fn step(t: &mut TestSim, held: &mut HeldBeams, tick: Tick, style: ShotStyle) {
        t.run_until(tick);
        let now = t.sim().tick();
        for (at, e) in t.events().iter().filter(|(at, _)| *at == now) {
            if let SimEvent::Attacked { attacker, target, .. } = *e {
                held.shot(t.sim(), *at, attacker, target, styled(style));
            }
        }
        held.prune(t.sim(), styled(style));
    }

    fn phase(t: &TestSim) -> Option<AttackPhase> {
        t.sim()
            .object(ObjectId(1))
            .unwrap()
            .attack
            .as_ref()
            .and_then(|a| a.phase)
    }

    /// A held beam is drawn in its owner's colour from the end of the aim through a whole cycle on one target, with
    /// a hit (an `Attacked` event) in it, and not before the aim ends.
    #[test]
    fn a_held_beam_runs_from_the_end_of_the_aim_through_the_cycle() {
        let mut t = militant();
        let mut held = HeldBeams::default();
        let (mut started, mut hits, mut beams_seen) = (false, 0, 0);
        for tick in 1..200 {
            step(&mut t, &mut held, tick, ShotStyle::HeldBeam);
            let now_tick = t.sim().tick();
            hits += t
                .events()
                .iter()
                .filter(|(at, e)| *at == now_tick && matches!(e, SimEvent::Attacked { .. }))
                .count();
            let now = drawn_as(&t, &held, P1, ShotStyle::HeldBeam);
            started |= matches!(phase(&t), Some(AttackPhase::Firing { .. }));
            if !started {
                assert_eq!(now, [], "before the aim ends, at {tick}");
                continue;
            }
            let [beam] = &now[..] else {
                panic!("one beam at {tick} ({:?}): {now:?}", phase(&t));
            };
            assert_eq!(beam.owner, Some(P1));
            assert_eq!(beam.to, t.sim().object(ObjectId(2)).unwrap().pos);
            beams_seen += 1;
        }
        assert!(hits >= 2 && beams_seen > 100, "{hits} hits, {beams_seen} beams");
        // Not drawn as a line for any other style.
        for style in [ShotStyle::Streak, ShotStyle::Tracer] {
            assert_eq!(drawn_as(&t, &held, P1, style), [], "{style:?} is no held line");
        }
    }

    /// The beam goes with the hold: on a new target (until its own Firing), on Stop, when the target dies, and
    /// outside the viewer's sight.
    #[test]
    fn a_held_beam_goes_with_its_attack() {
        let held_at = |tick: Tick| {
            let mut t = militant();
            let mut held = HeldBeams::default();
            for tick in 1..=tick {
                step(&mut t, &mut held, tick, ShotStyle::HeldBeam);
            }
            (t, held)
        };
        // A tick in the Reloading of the first sequence.
        let mut reload = None;
        let mut probe = militant();
        for tick in 1..200 {
            probe.run_until(tick);
            if reload.is_none() && phase(&probe) == Some(AttackPhase::Reloading) {
                reload = Some(tick);
            }
        }
        let reload = reload.expect("the Militant reloads");
        let (t, held) = held_at(reload);
        assert_eq!(drawn_as(&t, &held, P1, ShotStyle::HeldBeam).len(), 1);
        assert_eq!(
            drawn_as(&t, &held, PlayerId(3), ShotStyle::HeldBeam),
            [],
            "out of sight"
        );

        let (mut t, mut held) = held_at(reload);
        t.order_at(reload + 1, P1, &[ObjectId(1)], OrderKind::Attack(ObjectId(3)), false);
        step(&mut t, &mut held, reload + 1, ShotStyle::HeldBeam);
        step(&mut t, &mut held, reload + 2, ShotStyle::HeldBeam);
        let target = t.sim().object(ObjectId(2)).unwrap().pos;
        assert!(
            drawn_as(&t, &held, P1, ShotStyle::HeldBeam)
                .iter()
                .all(|b| b.to != target),
            "new target"
        );

        let (mut t, mut held) = held_at(reload);
        t.order_at(reload + 1, P1, &[ObjectId(1)], OrderKind::Stop, false);
        step(&mut t, &mut held, reload + 2, ShotStyle::HeldBeam);
        assert_eq!(drawn_as(&t, &held, P1, ShotStyle::HeldBeam), [], "stopped");

        let (mut t, mut held) = held_at(reload);
        t.debug_at(reload + 1, sc_sim::DebugCommand::Remove { id: ObjectId(2) });
        step(&mut t, &mut held, reload + 2, ShotStyle::HeldBeam);
        assert_eq!(drawn_as(&t, &held, P1, ShotStyle::HeldBeam), [], "target gone");
    }

    /// The Lancer's beam (`factions/colonists/units/lancer.md > AttackAttributes`) is held on its target through its
    /// cycles, in the real kind's style, from where it stands to its target, and gone once it stops.
    #[test]
    fn a_lancers_beam_is_held_on_its_target_while_it_attacks() {
        let scenario = ScenarioBuilder::new(&vec![".".repeat(32); 16].join("\n"))
            .faction(P1, Faction::Colonists)
            .faction(P2, Faction::Cults)
            .spawn(ObjectKind::Lancer, Some(P1), SpawnAt::Point(Vec2::new(352.0, 480.0)))
            .spawn(ObjectKind::Seeker, Some(P2), SpawnAt::Point(Vec2::new(462.0, 480.0)))
            .build();
        assert_eq!(style_of(ObjectKind::Lancer), ShotStyle::HeldBeam);
        let mut t = TestSim::new(scenario);
        t.without_auto_targeting();
        t.order_at(2, P1, &[ObjectId(1)], OrderKind::Attack(ObjectId(2)), false);
        let mut held = HeldBeams::default();
        for tick in 1..60 {
            t.run_until(tick);
            hold(&mut held, &t);
            if tick >= 12 {
                let [beam] = &drawn(&t, &held)[..] else {
                    panic!("one beam at {tick}: {:?}", drawn(&t, &held));
                };
                assert_eq!(beam.from, t.sim().object(ObjectId(1)).unwrap().pos);
                assert_eq!(beam.to, t.sim().object(ObjectId(2)).unwrap().pos);
            }
        }
        t.order_at(61, P1, &[ObjectId(1)], OrderKind::Stop, false);
        t.run_until(72);
        hold(&mut held, &t);
        assert_eq!(drawn(&t, &held), [], "stopped");
    }

    /// A streak is a short segment that runs along the shot's path within its frames, gone with them.
    #[test]
    fn a_streak_travels_along_the_shot() {
        use super::super::draw::streak_window;
        let whole = (0.0, 1.0);
        assert_eq!(streak_window(whole, 0.0), None);
        let mid = streak_window(whole, 0.5).unwrap();
        assert!(
            mid.1 - mid.0 < 0.5 && mid.0 > 0.0,
            "short, ahead of the shooter: {mid:?}"
        );
        let late = streak_window(whole, 0.9).unwrap();
        assert!(late.0 > mid.0 && late.1 <= 1.0, "moves on: {late:?}");
        assert_eq!(streak_window((0.0, 0.2), 0.9), None, "only over what the viewer sees");
        assert_eq!(streak_window(whole, 1.0).map(|w| w.1), Some(1.0));
    }
}
