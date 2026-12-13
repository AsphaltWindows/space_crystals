//! The cast order invariant O2 (`orders::cast_toward`; `systems/mechanics/energy_and_effects.md > Cast archetypes`): a
//! `OrderKind::CastToward` of an ability that isn't a direction cast (not `AbilityArea::Toward`: Inspire, cast round
//! its caster) has no turn, never in `Behaviour::Approach`, which only a direction cast's turn toward its point takes.

use super::Violation;
use crate::defs::AbilityArea;
use crate::orders::OrderKind;
use crate::orders::state::Behaviour;
use crate::sim::Sim;

/// O2 (module docs).
pub(super) fn casts(sim: &Sim) -> Result<(), Violation> {
    for o in sim.objects() {
        let Some(active) = o.orders.as_ref().and_then(|orders| orders.current.as_ref()) else {
            continue;
        };
        let OrderKind::CastToward { ability, .. } = active.order.kind else {
            continue;
        };
        let toward = matches!(ability.def().area, AbilityArea::Toward { .. });
        if !toward && matches!(active.state, Behaviour::Approach(_)) {
            return Err(Violation {
                invariant: "O2",
                message: format!(
                    "#{} ({:?}) turns to cast {ability:?}, which is cast round it",
                    o.id.0, o.kind
                ),
                at: o.pos,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::command::TickInputs;
    use crate::defs::{AreaAbility, ObjectKind};
    use crate::ids::{ObjectId, PlayerId};
    use crate::orders::state::Approach;
    use crate::orders::{ActiveOrder, Order, OrderGroup, Orders};
    use crate::scenario::SpawnAt;
    use crate::testing::ScenarioBuilder;
    use crate::testing::invariants::Invariants;

    /// A Prayer-mobile (1) of player 1 whose current order casts `ability` toward a point, in `state`.
    fn casting(ability: AreaAbility, state: Behaviour) -> Sim {
        let builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(30)).repeat(20)).spawn(
            ObjectKind::PrayerMobile,
            Some(PlayerId(1)),
            SpawnAt::Point(Vec2::new(320.0, 320.0)),
        );
        let mut sim = Sim::new(&builder.build());
        let order = Order {
            kind: OrderKind::CastToward {
                ability,
                at: Vec2::new(600.0, 320.0),
            },
            group: OrderGroup(0),
            slot: None,
        };
        let current = ActiveOrder { order, since: 0, state };
        sim.object_mut(ObjectId(1)).expect("in the game").orders = Some(Orders {
            current: Some(current),
            ..Orders::default()
        });
        sim
    }

    /// The negative test: an Inspire in `Behaviour::Approach` breaks O2; a Suppress turning toward its point, or an
    /// Inspire in the plain state, keeps it.
    #[test]
    fn a_cast_round_its_caster_that_turns_breaks_o2() {
        let check = |sim: &Sim| Invariants::new(sim).check_rules(sim, &TickInputs::default());
        let turning = Behaviour::Approach(Approach::default());
        assert_eq!(
            check(&casting(AreaAbility::Suppress, turning.clone())),
            Ok(()),
            "a Suppress turns"
        );
        assert_eq!(
            check(&casting(AreaAbility::Inspire, Behaviour::Plain)),
            Ok(()),
            "an Inspire stands"
        );
        let violation = check(&casting(AreaAbility::Inspire, turning)).unwrap_err();
        assert_eq!(violation.invariant, "O2", "{violation:?}");
        assert!(violation.message.contains("which is cast round it"), "{violation:?}");
    }
}
