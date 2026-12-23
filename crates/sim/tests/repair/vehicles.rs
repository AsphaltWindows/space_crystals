//! A vehicle's repair by its real recipe (the Junkyard's Seeker; `factions/cults/units/recruit.md > Repair`): from 0
//! to full in half its 160 frames with one Recruit, for half its 60 Space Crystals, so a Recruit restores 115 / 80 =
//! 1.4375 HP a tick and a crystal buys 115 / 30 = 3.83 HP.

use super::*;

/// Player 1's Seeker on a flat 40 × 30 map.
const SEEKER: u32 = 2;
/// Player 1's two Recruits, west of it.
const REPAIRERS: [u32; 2] = [3, 4];
/// What a Recruit at work on a Seeker restores in a tick.
const SEEKER_RATE: f32 = 1.4375;

/// Player 1's Storage (1), Seeker (2) and two Recruits (3, 4), and player 2's Storage, which keeps them in the game,
/// both players the Cults: [`BANK`] Space Crystals for player 1 and auto-targeting off, from tick 1, which has run.
fn vehicle() -> TestSim {
    let mut t = ScenarioBuilder::new(&flat(40, 30))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::Storage, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Seeker, Some(P1), point(900.0, 800.0))
        .spawn(ObjectKind::Recruit, Some(P1), point(780.0, 780.0))
        .spawn(ObjectKind::Recruit, Some(P1), point(780.0, 830.0))
        .spawn(ObjectKind::Storage, Some(P2), tile(34, 24))
        .start();
    t.debug_at(1, banks(BANK, 0));
    t.debug_at(1, DebugCommand::SetAutoTargeting { on: false });
    t.run(1);
    t
}

/// The whole crystals a Seeker's repair has paid by `hp` HP from 0 (`repair::payment`: a crystal at each step of 3.2
/// HP that the HP enters).
fn steps(hp: f32) -> u32 {
    (hp * 30.0 / 115.0).ceil() as u32
}

/// One Recruit repairs a Seeker from 51.75 to 115 HP in 44 frames, and two in 22. Either way it costs 16 SC, one per
/// 3.83 HP (half its 60 SC over its 115 HP, in whole crystals: 30 by full HP from 0, 14 by 51.75). The repair's terms
/// are the Junkyard's recipe's (`sc_sim::hp_restoration::repair::terms`: 80 frames and 30 Space Crystals from 0 to
/// full), with no test recipe; `n` Recruits restore `n` × 1.4375 HP a tick, so the 63.25 HP take 44 / `n` ticks.
/// At full HP they stop.
#[test]
fn one_recruit_repairs_a_seeker_from_51_75_to_115_hp_in_44_frames_and_two_in_22_for_16_crystals() {
    let terms = sc_sim::hp_restoration::repair::terms(ObjectKind::Seeker).map(|terms| (terms.frames, terms.price));
    assert_eq!(
        terms,
        Some((80.0, Some(30.0))),
        "half the Junkyard's 160 frames and 60 Space Crystals"
    );
    assert_eq!((steps(51.75), steps(115.0)), (14, 30));
    for n in 1..=2 {
        let mut sim = damaged(vehicle().sim(), SEEKER, 1.0);
        step(&mut sim, vec![repair(&REPAIRERS[..n], SEEKER)]);
        let rate = SEEKER_RATE * n as f32;
        until_gaining(&mut sim, SEEKER, rate, |_| {});
        let mut sim = damaged(&sim, SEEKER, 51.75);
        let bank = crystals(&sim);
        let paid = |sim: &Sim| {
            let now = hp(sim, SEEKER);
            assert_eq!(bank - crystals(sim), steps(now) - steps(51.75), "{n}: at {now} HP");
        };
        let ticks = restored_to(&mut sim, SEEKER, 115.0, rate, paid);
        assert_eq!(ticks, 44 / n as u32, "{n} Recruits");
        assert_eq!(bank - crystals(&sim), 16, "{n} Recruits");
        for recruit in &REPAIRERS[..n] {
            assert_eq!(current(&sim, *recruit), None, "{n}: {recruit} stopped at full HP");
        }
    }
}
