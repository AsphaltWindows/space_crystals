//! A line's levels 2 and 3: the buildings they require beside Advanced Mechanics, checked at queue
//! (`factions/gdo/structures/advanced_mechanics.md > Research > Level requirements`).

use super::*;

/// For each line, with Level 1 completed: Level 2 is refused without a Supply Tower (`Reject::Requires`), and accepted
/// with one; with Level 2 completed too, Level 3 is refused without an Industrial Powerplant, and accepted with one.
#[test]
fn level_2_wants_a_supply_tower_and_level_3_an_industrial_powerplant() {
    let lines = [
        [Tech::VehiclePlatingL1, Tech::VehiclePlatingL2, Tech::VehiclePlatingL3],
        [
            Tech::ReinforcedStructuresL1,
            Tech::ReinforcedStructuresL2,
            Tech::ReinforcedStructuresL3,
        ],
    ];
    for [l1, l2, l3] in lines {
        let mut t = started(gdo());
        t.grant_at(2, P1, l1);
        run_checked(&mut t, 2);
        assert_eq!(
            validate(&t, research(&[AM], l2)),
            Err(Reject::Requires(ObjectKind::SupplyTower)),
            "{l2:?}"
        );
        spawn(&mut t, ObjectKind::SupplyTower, P1, tile(12, 8));
        assert_eq!(validate(&t, research(&[AM], l2)), Ok(()), "{l2:?}");

        let now = t.sim().tick() + 1;
        t.grant_at(now, P1, l2);
        run_checked(&mut t, now);
        assert_eq!(
            validate(&t, research(&[AM], l3)),
            Err(Reject::Requires(ObjectKind::IndustrialPowerplant)),
            "{l3:?}"
        );
        spawn(&mut t, ObjectKind::IndustrialPowerplant, P1, tile(18, 8));
        assert_eq!(validate(&t, research(&[AM], l3)), Ok(()), "{l3:?}");
    }
}
