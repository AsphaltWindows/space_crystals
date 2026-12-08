//! The detection invariant V2 (`crate::vision::hidden`, `crate::vision::detection`;
//! `systems/mechanics/stealth_and_detection.md`): an object its own rule hides from a player (`Hiding::own`) that no
//! complete detector of that player's in the world covers (its DetectionRadius from the detector's centre reaching
//! the object's edge) is not in that player's sight (`Vision::sees`). Phase 5f, which works out the reveals, is the
//! tick's last, so the positions the check reads are those it read. V1 checks that the vision is a fresh build's; V2
//! checks the rule itself, from the objects alone.

use super::Violation;
use crate::ids::PlayerId;
use crate::object::Object;
use crate::shape::Shape;
use crate::sim::Sim;
use crate::units::gu;
use crate::vision::Hiding;

/// V2 (module docs).
pub(super) fn detection(sim: &Sim) -> Result<(), Violation> {
    let map = sim.map();
    let detectors: Vec<&Object> = (sim.objects())
        .filter(|o| o.owner.is_some() && o.def().detection_radius > 0.0 && o.construction.is_none())
        .collect();
    for o in sim.objects() {
        let Some(owner) = Hiding::own(o).hidden_by() else {
            continue;
        };
        let shape = Shape::on_map(o, map);
        let covered = |player: PlayerId| {
            (detectors.iter())
                .any(|d| d.owner == Some(player) && shape.distance_to(d.map_pos(map)) <= gu(d.def().detection_radius))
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
}
