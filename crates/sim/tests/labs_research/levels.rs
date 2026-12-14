//! Reinforced Airframes' levels 2 and 3: the buildings they require beside the Propulsion Labs, checked at queue
//! (`factions/gdo/structures/propulsion_labs.md > Research > Level requirements`); and a one-off researched at the Labs.

use super::*;

/// With Level 1 completed, Level 2 is refused without a Supply Tower (`Reject::Requires`), and accepted with one; with
/// Level 2 completed too, Level 3 is refused without an Industrial Powerplant, and accepted with one.
#[test]
fn level_2_wants_a_supply_tower_and_level_3_an_industrial_powerplant() {
    let [l1, l2, l3] = [
        Tech::ReinforcedAirframesL1,
        Tech::ReinforcedAirframesL2,
        Tech::ReinforcedAirframesL3,
    ];
    let mut t = started(gdo());
    assert_eq!(validate(&t, research(&[PL], l1)), Ok(()));
    grant(&mut t, l1);
    assert_eq!(
        validate(&t, research(&[PL], l2)),
        Err(Reject::Requires(ObjectKind::SupplyTower))
    );
    spawn(&mut t, ObjectKind::SupplyTower, P1, tile(12, 8));
    assert_eq!(validate(&t, research(&[PL], l2)), Ok(()));

    grant(&mut t, l2);
    assert_eq!(
        validate(&t, research(&[PL], l3)),
        Err(Reject::Requires(ObjectKind::IndustrialPowerplant))
    );
    spawn(&mut t, ObjectKind::IndustrialPowerplant, P1, tile(18, 8));
    assert_eq!(validate(&t, research(&[PL], l3)), Ok(()));
}

/// The Labs offers both one-offs with nothing beside it, and Expanded Cargo Bay, queued there, completes within its
/// time (`> Costs`) and is player 1's.
#[test]
fn the_labs_researches_a_one_off_in_its_time() {
    let mut t = started(gdo());
    assert_eq!(validate(&t, research(&[PL], Tech::AutomatedRearming)), Ok(()));
    research_to_completion(&mut t, Tech::ExpandedCargoBay, ONE_OFF_FRAMES + 2);
    assert_eq!(techs(&t), [Tech::ExpandedCargoBay]);
    assert_eq!(
        validate(&t, research(&[PL], Tech::ExpandedCargoBay)),
        Err(Reject::Researched(Tech::ExpandedCargoBay)),
        "a one-off once"
    );
}
