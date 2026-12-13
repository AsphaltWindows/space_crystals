//! Level 2 of a line: its requirements, checked at queue, and its price in Space Crystals and Supplies, refunded in
//! full (`factions/gdo/structures/arsenal.md > Research > Level requirements`,
//! `factions/gdo/structures/arsenal.md > Research > Costs`; `core/tech_and_research.md > Research > Shared Rules` 6
//! and 7).

use super::*;

/// The Supply Tower's tiles, beside the Arsenal.
const TOWER_AT: (i32, i32) = (12, 6);

/// Missile Weapons Level 2 after Level 1: refused without a Supply Tower (`Reject::Requires`), then with one while
/// player 1 has 3 Supplies of its 4 (`Reject::InsufficientSupplies`); with 4 it queues, taking 175 Space Crystals and
/// the 4 Supplies. X gives both back; queued again, the Arsenal's destruction gives both back too.
#[test]
fn level_2_wants_a_supply_tower_and_its_supplies_and_both_come_back() {
    let (mut t, arsenal) = powered(L2_SUPPLIES - 1);
    research_to_completion(&mut t, arsenal, MW1, L1_FRAMES);
    let level_2 = || research(&[arsenal], MW2);
    assert_eq!(validate(&t, level_2()), Err(Reject::Requires(ObjectKind::SupplyTower)));

    let now = t.sim().tick() + 1;
    spawn_structure(&mut t, now, ObjectKind::SupplyTower, tile(TOWER_AT.0, TOWER_AT.1));
    run_checked(&mut t, now);
    assert_eq!(bank(&t), (BANK - L1_PRICE, L2_SUPPLIES - 1));
    assert_eq!(validate(&t, level_2()), Err(Reject::InsufficientSupplies));

    let crystals = BANK - L1_PRICE;
    t.debug_at(now + 1, resources(crystals, L2_SUPPLIES));
    t.at(now + 1, P1, level_2());
    run_checked(&mut t, now + 1);
    assert_eq!(queue(&t, arsenal), [MW2]);
    assert_eq!(bank(&t), (crystals - L2_PRICE, 0), "paid as it is queued");

    t.at(now + 2, P1, cancel(&[arsenal]));
    run_checked(&mut t, now + 2);
    assert_eq!(queue(&t, arsenal), []);
    assert_eq!(bank(&t), (crystals, L2_SUPPLIES), "X refunds both in full");

    t.at(now + 3, P1, level_2());
    run_checked(&mut t, now + 3);
    assert_eq!(bank(&t), (crystals - L2_PRICE, 0));
    t.debug_at(now + 4, DebugCommand::Remove { id: arsenal });
    run_checked(&mut t, now + 4);
    assert!(t.sim().object(arsenal).is_none());
    assert_eq!(bank(&t), (crystals, L2_SUPPLIES), "the destruction refunds both");
    assert_eq!(techs(&t), [MW1], "losing the Arsenal revokes nothing");
}
