//! The detection invariant V2 (`crate::vision::hidden`, `crate::vision::detection`;
//! `systems/mechanics/stealth_and_detection.md`): an object its own rule hides from a player (`Hiding::own`) that no
//! complete detector of that player's in the world covers (its DetectionRadius from the detector's centre reaching
//! the object's edge; a type's or its sight's, or a Null Chamber exit buff's: `crate::vision::detection::radius`), nor
//! a scan of theirs under way (its radius from its point: `crate::vision::scans`), is not in that player's sight
//! (`Vision::sees`). Phase 5f, which works out the reveals, is the tick's last, so the positions the check reads are
//! those it read. V1 checks that the vision is a fresh build's; V2 checks the rule itself, from the objects and the
//! scans alone.
//!
//! The underground invariant U3 (`crate::underground`; `systems/mechanics/stealth_and_detection.md > Hidden`,
//! `systems/units.md > UnitCollision > Underground Collision`), the hiding of a DrillUnit and its surfacing:
//!
//! - **Below ground** (`underground::below_ground`): hidden by its own rule from every player but its owner
//!   (`Hiding::own`), recorded by none of the others (`PlayerVision::record`), not Disabled (`disable::takes`) and no
//!   unit's attack target for a player it is hidden from now (`Sim::hidden_from`, detection counted:
//!   `systems/combat.md > ValidTarget` 2). V3, checked before it, catches a Disabled one first.
//! - **Surfacing with its spot reserved** (`underground::reserves`): hidden from no one, and a Ground target
//!   (`combat::object_domain`).
//! - **Held there**: one Disabled at both checks that reserved its spot at the earlier one still reserves it (a
//!   Disable pauses its surfacing, it doesn't undo it).

use std::collections::BTreeSet;

use glam::Vec2;

use super::Violation;
use crate::combat::object_domain;
use crate::defs::Domain;
use crate::ids::{ObjectId, PlayerId};
use crate::object::Object;
use crate::shape::Shape;
use crate::sim::Sim;
use crate::underground;
use crate::units::gu;
use crate::vision::Hiding;

/// V2 (module docs).
pub(super) fn detection(sim: &Sim) -> Result<(), Violation> {
    let map = sim.map();
    let effects = sim.tech_effects();
    let radius = |o: &Object| crate::vision::detection::radius_with(o, &effects);
    let mut detectors: Vec<(PlayerId, Vec2, f32)> = (sim.objects())
        .filter(|o| o.construction.is_none() && radius(o) > 0.0)
        .filter_map(|o| Some((o.owner?, o.map_pos(map), gu(radius(o)))))
        .collect();
    for player in sim.players().iter().map(|p| p.id) {
        let scans = sim.vision().player(player).into_iter().flat_map(|v| v.scans());
        detectors.extend(scans.map(|scan| (player, scan.at, gu(scan.radius))));
    }
    for o in sim.objects() {
        let Some(owner) = Hiding::own(o).hidden_by() else {
            continue;
        };
        let shape = Shape::on_map(o, map);
        let covered = |player: PlayerId| {
            (detectors.iter()).any(|&(owner, at, radius)| owner == player && shape.distance_to(at) <= radius)
        };
        for player in sim.players().iter().map(|p| p.id) {
            if player != owner && !covered(player) && sim.vision().sees(player, o) {
                return Err(Violation {
                    invariant: "V2",
                    message: format!(
                        "#{} ({:?}) is hidden by {owner:?}'s rule and seen by {player:?}, whose detectors don't cover it",
                        o.id.0, o.kind
                    ),
                    at: o.pos,
                });
            }
        }
    }
    Ok(())
}

fn fail(o: &Object, problem: String) -> Violation {
    Violation {
        invariant: "U3",
        message: format!("#{} ({:?}) {problem}", o.id.0, o.kind),
        at: o.pos,
    }
}

/// The units Disabled at a check with their spot reserved, for U3 at the next.
#[derive(Clone, Debug, Default)]
pub(crate) struct Surfacing(BTreeSet<ObjectId>);

impl Surfacing {
    pub(crate) fn of(sim: &Sim) -> Self {
        let held = (sim.objects()).filter(|o| o.disabled.is_some() && underground::reserves(o));
        Self(held.map(|o| o.id).collect())
    }

    /// U3 (module docs), from these, the last check's, to `sim` now.
    pub(crate) fn check(&self, sim: &Sim) -> Result<(), Violation> {
        for o in sim.objects() {
            if underground::below_ground(o) {
                below_ground(sim, o)?;
            }
            if underground::reserves(o) {
                if let Some(owner) = Hiding::own(o).hidden_by() {
                    return Err(fail(o, format!("reserves its spot, hidden by {owner:?}'s rule")));
                }
                let domain = object_domain(o);
                if domain != Domain::Ground {
                    return Err(fail(o, format!("reserves its spot, its domain {domain:?}")));
                }
            } else if self.0.contains(&o.id) && o.disabled.is_some() {
                return Err(fail(o, "reserved its spot Disabled, and no longer does".to_string()));
            }
        }
        Ok(())
    }
}

/// U3's rules of a unit below ground (module docs).
fn below_ground(sim: &Sim, o: &Object) -> Result<(), Violation> {
    let hiding = Hiding::own(o);
    if hiding.hidden_by() != o.owner {
        return Err(fail(
            o,
            format!("is below ground, hidden by {:?}'s rule", hiding.hidden_by()),
        ));
    }
    if o.disabled.is_some() {
        return Err(fail(o, "is below ground and Disabled".to_string()));
    }
    for vision in sim.vision().players() {
        if Some(vision.player()) != o.owner && vision.record(o.id).is_some() {
            return Err(fail(o, format!("is below ground, recorded by {:?}", vision.player())));
        }
    }
    let attackers = (sim.objects()).filter(|u| u.attack.as_ref().is_some_and(|attack| attack.target == Some(o.id)));
    for u in attackers {
        if u.owner.is_some_and(|player| sim.hidden_from(o, player)) {
            return Err(fail(
                o,
                format!(
                    "is below ground, the target of #{} ({:?}), whose owner it is hidden from",
                    u.id.0, u.kind
                ),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::command::TickInputs;
    use crate::defs::ObjectKind;
    use crate::ids::ObjectId;
    use crate::scenario::SpawnAt;
    use crate::testing::ScenarioBuilder;
    use crate::testing::invariants::Invariants;

    /// The negative test: player 1's Observer (1), always invisible, and player 2's (2) beside it, each detecting the
    /// other, keep V2 after a tick; player 2's moved off between the tick and the check, so that player 2 still sees
    /// player 1's with no detector covering it, breaks V2.
    #[test]
    fn an_object_seen_with_no_detector_covering_it_breaks_v2() {
        let builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(40)).repeat(12))
            .spawn(
                ObjectKind::Observer,
                Some(PlayerId(1)),
                SpawnAt::Point(Vec2::new(112.0, 112.0)),
            )
            .spawn(
                ObjectKind::Observer,
                Some(PlayerId(2)),
                SpawnAt::Point(Vec2::new(240.0, 112.0)),
            );
        let mut sim = Sim::new(&builder.build());
        sim.step(&TickInputs::default());
        let first = sim.object(ObjectId(1)).expect("in the game");
        assert!(
            sim.vision().sees(PlayerId(2), first),
            "player 2 detects player 1's Observer"
        );
        let check = |sim: &Sim| Invariants::new(sim).check_rules(sim, &TickInputs::default());
        assert_eq!(check(&sim), Ok(()), "detected");
        sim.object_mut(ObjectId(2)).expect("in the game").pos = Vec2::new(1200.0, 300.0);
        let violation = check(&sim).unwrap_err();
        assert_eq!(violation.invariant, "V2", "{violation:?}");
        assert!(violation.message.contains("#1 (Observer)"), "{violation:?}");
    }

    /// The negative test of U3: player 1's burrowed Transport (1), hidden from player 2, made the attack target of
    /// player 2's Guard (2) breaks U3; the Guard targeting nothing, or a Transport that has come up, keeps it.
    #[test]
    fn a_target_below_ground_hidden_from_its_attacker_breaks_u3() {
        use super::super::edits::{P1, P2, a_tick_on, broken, object, saved};
        let before = saved(&[
            (ObjectKind::SubterraneanTransportBurrowed, P1, Vec2::new(320.0, 320.0)),
            (ObjectKind::Guard, P2, Vec2::new(500.0, 320.0)),
        ]);
        assert_eq!(a_tick_on(&before, |_| ()), Ok(()), "a tick on");
        let target = |json: &mut serde_json::Value| object(json, 2)["attack"]["target"] = 1.into();
        broken(&before, target, "U3", "whose owner it is hidden from");
    }

    /// The negative test of a held surfacing: player 1's burrowed Transport (1), surfacing and Disabled with its spot
    /// reserved, keeps U3 a tick on, its Surface paused; made up (its surfaced type) while still Disabled, it breaks
    /// U3. (One put back below ground while Disabled is caught by the below-ground clause, and by V3, first.)
    #[test]
    fn a_disabled_unit_that_stops_reserving_its_spot_breaks_u3() {
        use crate::command::{Command, PlayerCommand};
        use crate::ids::PlayerId;
        use crate::orders::OrderKind;
        let transport = ObjectId(1);
        let builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(30)).repeat(20))
            .spawn(
                ObjectKind::SubterraneanTransportBurrowed,
                Some(PlayerId(1)),
                SpawnAt::Point(Vec2::new(320.0, 320.0)),
            )
            .spawn(
                ObjectKind::Psion,
                Some(PlayerId(2)),
                // Beside it, clear of the spot one length ahead that it surfaces onto.
                SpawnAt::Point(Vec2::new(320.0, 440.0)),
            );
        let mut sim = Sim::new(&builder.build());
        let into = ObjectKind::SubterraneanTransport;
        let surface = PlayerCommand {
            player: PlayerId(1),
            command: Command::Order {
                units: vec![transport],
                kind: OrderKind::VehicleDeploy { into },
                queue: false,
            },
        };
        sim.step(&TickInputs {
            commands: vec![surface],
        });
        for _ in 0..10 {
            sim.step(&TickInputs::default());
        }
        assert!(underground::reserves(sim.object(transport).unwrap()), "surfacing");
        // As player 2's Psion (2) beside it would disable it.
        let until = sim.tick() + 20;
        sim.object_mut(transport).unwrap().disabled = Some(
            crate::disable::Tether {
                caster: ObjectId(2),
                until,
            }
            .into(),
        );
        let before = Surfacing::of(&sim);
        sim.step(&TickInputs::default());
        assert!(sim.object(transport).unwrap().disabled.is_some(), "still Disabled");
        assert_eq!(before.check(&sim), Ok(()), "its Surface paused");
        sim.object_mut(transport).unwrap().kind = into;
        let violation = before.check(&sim).unwrap_err();
        assert_eq!(violation.invariant, "U3", "{violation:?}");
        assert!(violation.message.contains("no longer does"), "{violation:?}");
    }
}
