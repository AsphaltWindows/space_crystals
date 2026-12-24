//! The surges (`factions/syndicate/units/laser_battery.md > Battery`, `> Attack: constant beam with surges`, `> Amplify
//! (ability)`).

use sc_sim::TICKS_PER_SECOND;

use super::*;

/// A normal surge's damage (`> Placeholder stats`).
const NORMAL: f32 = 18.0;
/// A surge that uses what is left of an empty battery's charge, 5 (one interval's): about 11.3.
const LAST: f32 = 11.3393;
/// Amplify from full, the whole 100 charge.
const AMPLIFIED: f32 = 83.5486;

/// From a full battery, each surge deals 18, and the charge falls 5 a second while it fires (10 a surge, 5 charged
/// in the surge's second): 50 over the 10 surges between the 3rd and the 13th. It is empty after about 20 s (the
/// surges' pace, 1 a second), and each surge then deals 11.3, what its 5 a second of charging fills.
#[test]
fn from_full_each_surge_deals_18_and_the_charge_falls_5_a_second_until_it_is_empty() {
    let mut t = against_a_factory(BATTERY);
    assert_eq!(charge(&t), 100.0, "starts full");
    give(&mut t, order(attack(TARGET), false));
    let mut charges = vec![(t.sim().tick(), charge(&t))];
    while surges_on(&t, TARGET, ARMOR).len() < 30 {
        assert!(t.sim().tick() < 1200, "{:?}", surges_on(&t, TARGET, ARMOR));
        t.step();
        charges.push((t.sim().tick(), charge(&t)));
    }
    let surges = surges_on(&t, TARGET, ARMOR);
    assert!((surges[0].1 - NORMAL).abs() < 1e-4, "18: {:?}", surges[0]);
    for pair in surges.windows(2) {
        assert_eq!(
            pair[1].0 - pair[0].0,
            TICKS_PER_SECOND as Tick,
            "a surge a second: {pair:?}"
        );
    }
    let after = |surge: usize| charges.iter().find(|(tick, _)| *tick == surges[surge].0).unwrap().1;
    let (a, b) = (after(2), after(12));
    assert!((a - b - 50.0).abs() < 0.01, "5 a second over 10 s: {a} to {b}");
    let first_small = surges
        .iter()
        .position(|(_, damage)| *damage < NORMAL - 0.01)
        .expect("it runs dry");
    let seconds = (surges[first_small].0 - surges[0].0) as f32 / TICKS_PER_SECOND as f32;
    assert!((18.0..22.0).contains(&seconds), "empty after about 20 s: {seconds}");
    assert!(surges[..first_small].iter().all(|(_, d)| (d - NORMAL).abs() < 1e-4));
    for (tick, damage) in &surges[first_small + 3..] {
        assert!((damage - LAST).abs() < 0.02, "11.3 once empty: {damage} at {tick}");
    }
}

/// Amplify, pressed before the first surge: it uses the whole battery (100), so it deals about 83.5, and the
/// battery is empty after it; the mark is spent, and the next surge is the one the little charge allows.
#[test]
fn an_amplified_surge_deals_83_5_from_full_and_empties_the_battery() {
    let mut t = against_a_factory(BATTERY);
    give(&mut t, amplify());
    assert!(object(&t, UNIT).amplified, "marked");
    give(&mut t, order(attack(TARGET), false));
    let surges = until_surges(&mut t, TARGET, ARMOR, 1);
    assert!((surges[0].1 - AMPLIFIED).abs() < 0.01, "83.5: {surges:?}");
    assert!(charge(&t) < 1.0, "empty: {}", charge(&t));
    assert!(!object(&t, UNIT).amplified, "the mark is spent with its surge");
    let surges = until_surges(&mut t, TARGET, ARMOR, 2);
    assert!(
        (surges[1].1 - LAST).abs() < 0.02,
        "the next uses the 5 it charged: {surges:?}"
    );
}

/// Amplify pressed between two surges: the next one uses the whole battery, whatever it holds then, so it deals
/// 4 × charge^(2/3) of that and empties it.
#[test]
fn amplify_between_surges_spends_what_the_battery_holds() {
    let mut t = against_a_factory(BATTERY);
    give(&mut t, order(attack(TARGET), false));
    until_surges(&mut t, TARGET, ARMOR, 3);
    t.run(4);
    give(&mut t, amplify());
    let before = charge(&t);
    assert!((75.0..90.0).contains(&before), "three surges in: {before}");
    let mut last = before;
    let hit = loop {
        let surges = surges_on(&t, TARGET, ARMOR);
        if surges.len() > 3 {
            break surges[3];
        }
        last = charge(&t);
        t.step();
    };
    let at = |c: f32| 3.877_982_4 * libm::powf(c, 2.0 / 3.0);
    assert!(
        ((at(last) - 0.01)..=at(last + 0.4)).contains(&hit.1),
        "the surge of the {last} held is {}, dealt {}",
        at(last),
        hit.1
    );
    assert!(charge(&t) < 1.0, "empty");
}
