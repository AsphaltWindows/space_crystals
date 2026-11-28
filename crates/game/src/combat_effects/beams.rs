//! (M6-SL) A Laser Battery's constant beam (`factions/syndicate/units/laser_battery.md > Attack: constant beam with
//! surges`: "while attacking, a **constant thin red laser** connects the Laser Battery to its target. Periodic
//! **surges** along the beam"): from the end of its aim, while its attack sequence runs on a target its turret has
//! locked (`sc_sim::surge`: the beam holds between surges), a thin line from the Battery to the target. Its surges are
//! the shots' tracers (`super::Tracer`, a surge's `SimEvent::Attacked`), brighter and thicker along the same line.
//! Placeholder look (Q0001). Like every shot it shows only over the viewer's Visible tiles (`super::visible_spans`).

use bevy::prelude::*;
use sc_sim::{AttackPhase, ObjectId, Sim, surge};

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

/// The beams of every object whose attack has surges and is firing at a locked target now, as `sight` shows them.
pub fn beams(sim: &Sim, sight: &Sight, alpha: f32, tuning: &ClientTuning) -> Vec<Beam> {
    let mut beams = Vec::new();
    for o in sim.objects().filter(|o| surge::of_kind(o.kind).is_some()) {
        let Some(state) = o.attack.as_ref() else {
            continue;
        };
        let beam_on = matches!(
            state.phase,
            Some(AttackPhase::Firing { .. } | AttackPhase::Cooldown | AttackPhase::Reloading)
        );
        let Some(target) = state
            .locked()
            .filter(|_| beam_on)
            .and_then(|id: ObjectId| sim.object(id))
        else {
            continue;
        };
        let from = o.prev_pos.lerp(o.pos, alpha);
        let to = target.prev_pos.lerp(target.pos, alpha);
        let spans = visible_spans(sight, from, to);
        if !spans.is_empty() {
            let lift = (
                flight_lift(o.kind, &tuning.look),
                flight_lift(target.kind, &tuning.look),
            );
            beams.push(Beam { from, to, lift, spans });
        }
    }
    beams
}

#[cfg(test)]
mod tests {
    use sc_sim::testing::{ScenarioBuilder, TestSim};
    use sc_sim::{Faction, ObjectKind, OrderKind, PlayerId, SpawnAt, TilePos};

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

    fn drawn(t: &TestSim) -> Vec<Beam> {
        let sight = Sight::new(t.sim(), P1, true);
        beams(t.sim(), &sight, 1.0, &ClientTuning::BUILTIN)
    }

    /// The beam is constant: none before the aim ends, then one from the Battery to the Factory in every tick, between
    /// the surges too, and none once the Battery stops.
    #[test]
    fn the_beam_holds_from_the_end_of_the_aim_while_it_fires() {
        let mut t = duel();
        t.run_until(5);
        assert_eq!(drawn(&t), [], "still aiming");
        t.run_until(12);
        let [beam] = &drawn(&t)[..] else {
            panic!("one beam: {:?}", drawn(&t));
        };
        assert_eq!(beam.from, t.sim().object(ObjectId(1)).unwrap().pos);
        assert_eq!(beam.to, t.sim().object(ObjectId(2)).unwrap().pos);
        for tick in 12..100 {
            t.run_until(tick);
            assert_eq!(drawn(&t).len(), 1, "a beam at {tick}");
        }
        t.order_at(101, P1, &[ObjectId(1)], OrderKind::Stop, false);
        t.run_until(120);
        assert_eq!(drawn(&t), [], "stopped");
    }
}
