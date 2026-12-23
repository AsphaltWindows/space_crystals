//! The field invariant N2 (`crate::regeneration_aura`; `systems/mechanics/shield_regeneration_aura.md`): from a check
//! to the next, an object's Shields rise by at most a tick's regeneration plus one aura's bonus, never two auras'
//! (they don't stack), and by more than the regeneration alone only inside an aura of its owner's that affects it
//! and gives (none round a held unit). Checked on the objects on the map at both checks whose kind and maximum
//! Shields stayed as they were: a change of either (a transformation, a deploy, an Overcharge, a new rule) moves the
//! Shields by its own rule. An aura is counted if it gave at either check, round where the object stood at either, so
//! that a unit that moves or an aura that starts or stops in the tick's later phases breaks nothing; and by the
//! owner at either check, so that a defeat in the tick (which leaves the object and its auras neutral) breaks nothing.

use std::collections::BTreeMap;

use glam::Vec2;

use super::Violation;
use crate::defs::ObjectKind;
use crate::ids::{ObjectId, PlayerId};
use crate::regeneration_aura::Auras;
use crate::ruleset::rules;
use crate::sim::Sim;

/// What a rounding error may add to a tick's gain, Shields.
const SLACK: f32 = 1e-3;

/// An object's Shields at a check, with what N2 compares.
#[derive(Clone, Debug)]
struct Was {
    kind: ObjectKind,
    owner: Option<PlayerId>,
    pos: Vec2,
    shields: f32,
    max: Option<f32>,
}

/// The objects' Shields and the fields that gave at a check, for N2 at the next.
#[derive(Clone, Debug, Default)]
pub(crate) struct Regenerated {
    objects: BTreeMap<ObjectId, Was>,
    fields: Auras,
}

impl Regenerated {
    /// Those of `sim` now.
    pub(crate) fn of(sim: &Sim) -> Self {
        let objects = (sim.objects())
            .filter_map(|o| {
                let was = Was {
                    kind: o.kind,
                    owner: o.owner,
                    pos: o.pos,
                    shields: o.shields?,
                    max: o.max_shields(),
                };
                Some((o.id, was))
            })
            .collect();
        Self {
            objects,
            fields: Auras::of(sim.objects()),
        }
    }

    /// N2 (module docs), from these, the last check's, to `sim` now.
    pub(crate) fn check(&self, sim: &Sim) -> Result<(), Violation> {
        let base = rules().tuning.shields.shield_regen_per_tick;
        let now = Self::of(sim);
        for (id, is) in &now.objects {
            let Some(was) = self.objects.get(id) else {
                continue;
            };
            if was.kind != is.kind || was.max != is.max {
                continue;
            }
            let gain = is.shields - was.shields;
            if gain <= base + SLACK {
                continue;
            }
            // The owner at either check too: a defeat after the Shields' phase leaves the object and its
            // owner's auras neutral at the second (`core/game_rules.md > On Defeat`).
            let bonus = ([was.owner, is.owner].into_iter().flatten())
                .flat_map(|owner| {
                    let at = |fields: &Auras, pos| fields.bonus_at(owner, is.kind, pos);
                    [
                        at(&self.fields, was.pos),
                        at(&self.fields, is.pos),
                        at(&now.fields, was.pos),
                        at(&now.fields, is.pos),
                    ]
                })
                .flatten()
                .reduce(f32::max)
                .unwrap_or(0.0);
            // The owner's Shield Generators raise the rate (`shields::rate`), at either check's owner.
            // (a neutral object's kept research too).
            let kept = sim.object(*id).and_then(|o| o.kept_research);
            let base = ([was.owner, is.owner, kept].into_iter())
                .map(|owner| crate::shields::rate(sim.research(), owner))
                .fold(base, f32::max);
            if gain > base + bonus + SLACK {
                return Err(Violation {
                    invariant: "N2",
                    message: format!(
                        "#{} ({:?}) regained {gain} Shields in a tick, more than its {base} plus a field's {bonus}",
                        id.0, is.kind
                    ),
                    at: is.pos,
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::command::TickInputs;
    use crate::ids::PlayerId;
    use crate::scenario::SpawnAt;
    use crate::testing::ScenarioBuilder;

    /// Player 1's Shield Battery (1), its Lancer (2) beside it and its Talon (4) above it, and player 2's Lancer (3)
    /// beside it, the Lancers and the Talon damaged, a tick in. The Battery's 64 × 48 reaches 32 su east of its centre,
    /// the Lancers' 84 × 60 boxes 42 su along and 30 across: player 1's Lancer stands 22 su east of it, 96 from its
    /// centre, player 2's 10 su south of it.
    fn game() -> Sim {
        let builder = ScenarioBuilder::new(&"..........\n".repeat(8))
            .spawn(
                ObjectKind::ShieldBattery,
                Some(PlayerId(1)),
                SpawnAt::Point(Vec2::new(112.0, 112.0)),
            )
            .spawn(
                ObjectKind::Lancer,
                Some(PlayerId(1)),
                SpawnAt::Point(Vec2::new(208.0, 112.0)),
            )
            .spawn(
                ObjectKind::Lancer,
                Some(PlayerId(2)),
                SpawnAt::Point(Vec2::new(112.0, 176.0)),
            )
            .spawn(
                ObjectKind::Talon,
                Some(PlayerId(1)),
                SpawnAt::Point(Vec2::new(112.0, 112.0)),
            );
        let mut sim = Sim::new(&builder.build());
        for id in [2, 3, 4] {
            sim.object_mut(ObjectId(id)).unwrap().shields = Some(0.0);
        }
        sim.step(&TickInputs::default());
        sim
    }

    /// The negative test: the field's bonus once keeps N2; a gain of two fields' bonus, or of one on an enemy's
    /// unit or on an aircraft the Battery's field doesn't affect, breaks it.
    #[test]
    fn a_gain_beyond_the_rate_and_one_field_s_bonus_breaks_n2() {
        let mut sim = game();
        let mut before = Regenerated::of(&sim);
        sim.step(&TickInputs::default());
        assert_eq!(before.check(&sim), Ok(()), "the regeneration and one field's bonus");
        before = Regenerated::of(&sim);
        let own = sim.object_mut(ObjectId(2)).unwrap();
        *own.shields.as_mut().unwrap() += 0.125 + 0.125;
        let twice = before.check(&sim).unwrap_err();
        assert_eq!(twice.invariant, "N2", "{twice:?}");
        assert!(twice.message.contains("#2"), "{twice:?}");
        *sim.object_mut(ObjectId(2)).unwrap().shields.as_mut().unwrap() -= 0.25;
        *sim.object_mut(ObjectId(3)).unwrap().shields.as_mut().unwrap() += 0.125 + 0.0625;
        let enemy = before.check(&sim).unwrap_err();
        assert!(enemy.message.contains("#3"), "{enemy:?}");
        *sim.object_mut(ObjectId(3)).unwrap().shields.as_mut().unwrap() -= 0.1875;
        *sim.object_mut(ObjectId(4)).unwrap().shields.as_mut().unwrap() += 0.125 + 0.0625;
        let aircraft = before.check(&sim).unwrap_err();
        assert!(aircraft.message.contains("#4"), "{aircraft:?}");
    }

    /// The negative test of a held Battery: one in stasis (`systems/mechanics/stasis.md > Rules`) gives no bonus, so
    /// its field's bonus on its Lancer breaks N2.
    #[test]
    fn a_battery_in_stasis_gives_no_bonus() {
        let mut sim = game();
        sim.stasis(ObjectId(1), 100);
        sim.step(&TickInputs::default());
        let before = Regenerated::of(&sim);
        sim.step(&TickInputs::default());
        assert_eq!(before.check(&sim), Ok(()), "the regeneration alone");
        *sim.object_mut(ObjectId(2)).unwrap().shields.as_mut().unwrap() += 0.125;
        let held = before.check(&sim).unwrap_err();
        assert_eq!(held.invariant, "N2", "{held:?}");
        assert!(held.message.contains("#2"), "{held:?}");
    }

    /// A defeat in the tick keeps N2: player 1 leaves, so its Lancer (2), which player 2's Lancer held in stasis can't
    /// hit, regenerates with its Battery's bonus at the Shields' phase, then it and the Battery become neutral
    /// (`core/game_rules.md > On Defeat`) before the check.
    #[test]
    fn a_defeat_after_the_shields_phase_keeps_n2() {
        use crate::command::{Command, PlayerCommand};
        let mut sim = game();
        sim.stasis(ObjectId(3), 100);
        let (before, was) = (Regenerated::of(&sim), sim.object(ObjectId(2)).unwrap().shields.unwrap());
        let leave = PlayerCommand {
            player: PlayerId(1),
            command: Command::Leave,
        };
        sim.step(&TickInputs { commands: vec![leave] });
        let lancer = sim.object(ObjectId(2)).unwrap();
        assert_eq!(lancer.owner, None, "neutral by the check");
        assert_eq!(lancer.shields, Some(was + 0.125 + 0.0625), "the field's bonus");
        assert_eq!(before.check(&sim), Ok(()));
    }

    /// A Battery carried as a passenger gives no bonus: player 1's Battery (1) boards its Supply Chopper (2), which
    /// takes a vehicle of any base (`factions/gdo/units/supply_chopper.md > Unit Transport`), and its damaged Lancer
    /// (3) beside the Chopper then gains the regeneration alone; the field's bonus on it breaks N2.
    #[test]
    fn a_battery_carried_as_a_passenger_gives_no_bonus() {
        use crate::command::{Command, PlayerCommand};
        use crate::orders::OrderKind;
        let (battery, chopper, lancer) = (ObjectId(1), ObjectId(2), ObjectId(3));
        let builder = ScenarioBuilder::new(&"............\n".repeat(8))
            .spawn(
                ObjectKind::ShieldBattery,
                Some(PlayerId(1)),
                SpawnAt::Point(Vec2::new(112.0, 112.0)),
            )
            .spawn(
                ObjectKind::SupplyChopper,
                Some(PlayerId(1)),
                SpawnAt::Point(Vec2::new(208.0, 112.0)),
            )
            .spawn(
                ObjectKind::Lancer,
                Some(PlayerId(1)),
                SpawnAt::Point(Vec2::new(272.0, 176.0)),
            );
        let mut sim = Sim::new(&builder.build());
        let enter = PlayerCommand {
            player: PlayerId(1),
            command: Command::Order {
                units: vec![battery],
                kind: OrderKind::Enter(chopper),
                queue: false,
            },
        };
        sim.step(&TickInputs { commands: vec![enter] });
        for _ in 0..600 {
            if !sim.passengers(chopper).is_empty() {
                break;
            }
            sim.step(&TickInputs::default());
        }
        assert!(sim.object(battery).is_none(), "the Battery is aboard");
        sim.object_mut(lancer).unwrap().shields = Some(0.0);
        let before = Regenerated::of(&sim);
        sim.step(&TickInputs::default());
        let base = rules().tuning.shields.shield_regen_per_tick;
        let gained = sim.object(lancer).unwrap().shields.unwrap();
        assert!((gained - base).abs() < SLACK, "the regeneration alone: {gained}");
        assert_eq!(before.check(&sim), Ok(()));
        *sim.object_mut(lancer).unwrap().shields.as_mut().unwrap() += 0.125;
        let held = before.check(&sim).unwrap_err();
        assert_eq!(held.invariant, "N2", "{held:?}");
        assert!(held.message.contains("#3"), "{held:?}");
    }
}
