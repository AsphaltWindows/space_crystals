//! Its energy (`factions/cults/units/prayer_mobile.md > Placeholder stats`).

use super::*;

/// It starts at 50, neither ability affordable at first, Inspire affordable after about 33 s. A Prayer-mobile in the
/// game from tick 0 has 50, and the gate refuses both R and F (`Reject::NotEnoughEnergy`); it gains 3/128 of a point a
/// tick (0.75 a second), so it has Inspire's 75 at the end of tick 1067 (25 / (3/128) = 1066.7 ticks), 33.3 s in, when
/// the gate takes R and still refuses F, and Suppress's 100 at the end of tick 2134 (2133.3 ticks), 66.7 s in. It stops
/// at its MaxEnergy of 200 at the end of tick 6400, 200 s in.
#[test]
fn it_starts_at_50_inspires_after_about_33_s_and_suppresses_after_about_67_s() {
    let mut t = versus(Faction::Cults, 16, 10)
        .spawn(PRAYER_MOBILE, Some(P1), sc_sim::SpawnAt::Point(Vec2::new(400.0, 320.0)))
        .start();
    let pm = id(1);
    assert_eq!(energy(&t, pm), 50 * ONE, "it starts at 50");
    for ability in [INSPIRE, SUPPRESS] {
        assert_eq!(
            validate(&t, cast(&t, pm, ability)),
            Err(Reject::NotEnoughEnergy),
            "{ability:?}"
        );
    }
    t.run_until(1066);
    assert_eq!(energy(&t, pm), 50 * ONE + 1066 * A_TICK);
    assert_eq!(
        validate(&t, cast(&t, pm, INSPIRE)),
        Err(Reject::NotEnoughEnergy),
        "a tick short"
    );
    t.run_until(1067);
    assert_eq!(energy(&t, pm), 50 * ONE + 1067 * A_TICK, "33.3 s in");
    assert!(energy(&t, pm) >= 75 * ONE);
    assert_eq!(validate(&t, cast(&t, pm, INSPIRE)), Ok(()));
    assert_eq!(validate(&t, cast(&t, pm, SUPPRESS)), Err(Reject::NotEnoughEnergy));
    t.run_until(2133);
    assert_eq!(
        validate(&t, cast(&t, pm, SUPPRESS)),
        Err(Reject::NotEnoughEnergy),
        "a tick short"
    );
    t.run_until(2134);
    assert_eq!(energy(&t, pm), 50 * ONE + 2134 * A_TICK, "66.7 s in");
    assert!(energy(&t, pm) >= 100 * ONE);
    assert_eq!(validate(&t, cast(&t, pm, SUPPRESS)), Ok(()));
    t.run_until(6399);
    assert_eq!(energy(&t, pm), 50 * ONE + 6399 * A_TICK, "a tick short of full");
    t.run_until(6400);
    assert_eq!(energy(&t, pm), 200 * ONE, "full 200 s in");
    t.run(32);
    assert_eq!(energy(&t, pm), 200 * ONE, "and no more");
}
