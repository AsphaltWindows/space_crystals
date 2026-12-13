//! The Arsenal's research under low Power (`factions/gdo/overview.md > Power`: a consumer works at the speed ratio).

use super::*;

/// Two Arsenals (−20 each) on the Deployment Center's +30 alone: player 1's Power is negative, and Missile Weapons
/// Level 1 takes its 960 frames divided by the speed ratio (`PowerSummary::ratio`), rounded up: a frame of progress
/// is a `RATIO_ONE`, and each tick adds the ratio.
#[test]
fn under_low_power_the_research_runs_at_the_speed_ratio() {
    let (scenario, arsenals) = gdo(0, 2);
    let mut t = scenario.start();
    t.without_auto_targeting();
    t.debug_at(1, resources(BANK, 0));
    run_checked(&mut t, 1);
    let power = t.sim().power(P1);
    assert_eq!((power.generated, power.consumed), (30, 40));
    let ratio = power.ratio();
    assert!(ratio < RATIO_ONE, "slowed");
    let expected = (u64::from(L1_FRAMES) * u64::from(RATIO_ONE)).div_ceil(u64::from(ratio));
    let took = research_to_completion(&mut t, arsenals[0], MW1, 2 * L1_FRAMES);
    assert_eq!(u64::from(took), expected);
    assert!(took > L1_FRAMES);
}
