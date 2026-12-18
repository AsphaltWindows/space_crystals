//! Shield Training's price and time (`factions/gdo/structures/career_campus.md > Research > Shield Training`;
//! `core/tech_and_research.md > Research > Shared Rules`).

use super::*;

/// `factions/gdo/structures/career_campus.md > Research > Shield Training`.
const PRICE: (u32, u32) = (150, 4);
const FRAMES: Tick = 1920;

/// Shield Training queues at the Career Campus for 150 Space Crystals and 4 Supplies, both taken at once; X gives
/// both back. Queued again, it completes in its 1920 frames (60 s), counting the tick it was queued, and not a tick sooner.
#[test]
fn shield_training_costs_150_and_4_supplies_x_refunds_them_and_it_takes_960_frames() {
    let (mut t, campus) = campus(PRICE.1);
    t.at(2, P1, research(&[campus], Tech::ShieldTraining));
    run_checked(&mut t, 2);
    assert_eq!(queue(&t, campus), [Tech::ShieldTraining]);
    assert_eq!(bank(&t), (BANK - PRICE.0, 0), "paid as it is queued");

    t.at(3, P1, cancel(&[campus]));
    run_checked(&mut t, 3);
    assert_eq!(queue(&t, campus), []);
    assert_eq!(bank(&t), (BANK, PRICE.1), "X refunds both in full");

    let start = 4;
    t.at(start, P1, research(&[campus], Tech::ShieldTraining));
    run_checked(&mut t, start + FRAMES - 2);
    assert_eq!(completed(&t), [], "not done a tick early");
    run_checked(&mut t, start + FRAMES - 1);
    assert_eq!(completed(&t), [(start + FRAMES - 1, campus, Tech::ShieldTraining)]);
    assert_eq!(techs(&t), [Tech::ShieldTraining]);
    assert_eq!(bank(&t), (BANK - PRICE.0, 0));
}
