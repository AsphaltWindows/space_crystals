//! `systems/controls/behaviors.md > BaseAutoTargeting > Responding to attack while idle`: an idle unit an enemy hits
//! answers it. Phase 5e records the attacker on the unit (`Object::attacked_by`), and the unit's next turn in the
//! behaviours clears it, its idle scan acquiring it if it is a ValidTarget for it (`orders::engage::idle`).

use std::collections::BTreeMap;

use super::damage::Hit;
use super::occupants;
use crate::ids::ObjectId;
use crate::network::Held;
use crate::object::Object;
use crate::orders::Auto;

/// Records on each unit the tick's `hits` damaged the enemy that fired the last of them, if the unit stood idle,
/// scanning ([`answers`]): the object that fired, or the building an occupant fired from
/// (`occupants::building_of`), where its shots come from. An attacker of its own side's or nobody's, none.
pub(super) fn record(objects: &mut BTreeMap<ObjectId, Object>, held: &BTreeMap<ObjectId, Held>, hits: &[Hit]) {
    for hit in hits {
        let attacker = objects
            .get(&hit.attacker)
            .or_else(|| occupants::building_of(objects, held, hit.attacker));
        let Some((attacker, by)) = attacker.map(|a| (a.id, a.owner)) else {
            continue;
        };
        if let Some(o) = objects.get_mut(&hit.target)
            && by.is_some()
            && by != o.owner
            && answers(o)
        {
            o.attacked_by = Some(attacker);
        }
    }
}

/// Whether `o` answers a hit: an armed unit with no order, scanning (`Auto::Watching`), not one engaging a target of
/// its own, which keeps it ("If it already has an auto-acquired target, it keeps it"), nor one walking back to its
/// IdleOrigin, which doesn't scan.
fn answers(o: &Object) -> bool {
    super::weapon_in_hand(o).is_some()
        && (o.orders.as_ref()).is_some_and(|orders| orders.is_idle() && matches!(orders.auto, Auto::Watching { .. }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::ObjectKind;
    use crate::ids::PlayerId;
    use crate::testing::ScenarioBuilder;
    use glam::Vec2;

    /// A hit of `attacker` on `target`.
    fn hit_on(target: &Object, attacker: &Object) -> Hit {
        Hit::single(attacker.id, target.id, 1.0, 1.0, 0.0, 1.0)
    }

    #[test]
    /// Player 1's idle Guards, and player 2's out of their sight: one that hits them is recorded, but on one
    /// walking back to its IdleOrigin, and a hit of their own side's isn't.
    fn only_an_idle_armed_unit_hit_by_an_enemy_records_it() {
        let mut t = ScenarioBuilder::new(&format!("{0}\n{0}\n", ".".repeat(24))).start();
        t.spawn_unit_at(1, ObjectKind::Guard, PlayerId(1), Vec2::new(100.0, 64.0))
            .spawn_unit_at(1, ObjectKind::Guard, PlayerId(2), Vec2::new(1400.0, 64.0))
            .spawn_unit_at(1, ObjectKind::Guard, PlayerId(1), Vec2::new(200.0, 64.0));
        t.run_until(2);
        let ids = [1, 2, 3].map(ObjectId);
        let mut objects: BTreeMap<_, _> = ids.map(|id| (id, t.sim().object(id).unwrap().clone())).into();
        let [a, b, c] = ids.map(|id| objects[&id].clone());
        let held = BTreeMap::new();
        record(&mut objects, &held, &[hit_on(&a, &b), hit_on(&c, &a)]);
        assert_eq!(objects[&a.id].attacked_by, Some(b.id), "the enemy's hit");
        assert_eq!(objects[&c.id].attacked_by, None, "its own side's");
        // One with an order answers nothing.
        let orders = objects.get_mut(&a.id).unwrap().orders.as_mut().unwrap();
        orders.auto = Auto::Returning;
        objects.get_mut(&a.id).unwrap().attacked_by = None;
        record(&mut objects, &held, &[hit_on(&a, &b)]);
        assert_eq!(objects[&a.id].attacked_by, None, "walking back");
    }
}
