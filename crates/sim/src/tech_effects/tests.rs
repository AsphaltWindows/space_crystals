//! The effects' arithmetic and lookup, with test values (`crate::tech_effects`): a work time × 2/3 rounded to the
//! nearest frame (`factions/gdo/structures/career_campus.md > Mechanical Expertise`), and grid units added to a sight
//! or a leash (`factions/gdo/structures/career_campus.md > Improved Communications`).

use super::*;
use crate::economy::RATIO_ONE;
use crate::player::Faction;
use crate::progress::Progress;

const TWO_THIRDS: Ratio = Ratio::new(2, 3);
const ME: PlayerId = PlayerId(1);

/// The ticks a job of `frames` takes at `speed` a tick, from `done` ticks already done at full speed. Bounded.
fn ticks(frames: u32, done: u32, speed: impl Fn() -> u32) -> u32 {
    let mut progress = Progress::new(frames);
    progress.elapsed = done * RATIO_ONE;
    for tick in 1..=10 * frames {
        if progress.step(speed()) {
            return tick;
        }
    }
    panic!("a job of {frames} frames never ended");
}

/// A test effect: the Field Engineer's `job` at 2/3 of its time.
fn engineer(job: Job) -> Effect {
    Effect::Work {
        kinds: &[ObjectKind::FieldEngineer],
        job,
        time: TWO_THIRDS,
    }
}

#[test]
fn a_time_rounds_to_the_nearest_frame() {
    assert_eq!(TWO_THIRDS.frames(80), 53);
    assert_eq!(TWO_THIRDS.frames(160), 107);
    assert_eq!(TWO_THIRDS.frames(320), 213);
    assert_eq!(Ratio::ONE.frames(80), 80);
    assert_eq!(Ratio::new(1, 3).frames(1), 1, "at least a frame");
}

#[test]
fn a_purchase_ends_in_its_rounded_frames() {
    assert_eq!(ticks(80, 0, || TWO_THIRDS.step(80)), 53);
    assert_eq!(ticks(160, 0, || TWO_THIRDS.step(160)), 107);
    assert_eq!(ticks(80, 0, || Ratio::ONE.step(80)), 80);
    assert_eq!(Ratio::ONE.step(80), RATIO_ONE);
}

#[test]
fn a_site_of_320_frames_takes_213_ticks() {
    let speeds = TechEffects::from_effects([(ME, engineer(Job::Build))]);
    let step = speeds.time(Some(ME), ObjectKind::FieldEngineer, Job::Build).step(320);
    assert_eq!(ticks(320, 0, || step), 213);
}

#[test]
fn two_workers_on_one_site_add_up() {
    let speeds = TechEffects::from_effects([(ME, engineer(Job::Build))]);
    let one = speeds.time(Some(ME), ObjectKind::FieldEngineer, Job::Build).step(320);
    assert_eq!(ticks(320, 0, || 2 * one), 107, "213 / 2, rounded up");
    assert_eq!(ticks(320, 0, || 2 * RATIO_ONE), 160);
}

#[test]
fn an_effect_mid_job_goes_on_from_the_progress_made() {
    // Half the 320 frames at full speed, then the rest at 2/3 of the time: 107 more ticks, not 213 from the start.
    assert_eq!(ticks(320, 160, || TWO_THIRDS.step(320)), 107);
}

#[test]
fn an_unlisted_worker_or_work_is_unaffected() {
    let speeds = TechEffects::from_effects([(ME, engineer(Job::Build))]);
    assert_eq!(speeds.time(Some(ME), ObjectKind::FieldEngineer, Job::Build), TWO_THIRDS);
    for kind in [ObjectKind::Recruit, ObjectKind::Agent] {
        assert_eq!(speeds.time(Some(ME), kind, Job::Build), Ratio::ONE, "{kind:?}");
    }
    assert_eq!(
        speeds.time(Some(ME), ObjectKind::FieldEngineer, Job::Repair),
        Ratio::ONE
    );
    assert_eq!(speeds.repair_price(Some(ME), ObjectKind::FieldEngineer), Ratio::ONE);
    assert_eq!(
        speeds.time(Some(PlayerId(2)), ObjectKind::FieldEngineer, Job::Build),
        Ratio::ONE,
        "another's"
    );
    assert_eq!(
        speeds.time(None, ObjectKind::FieldEngineer, Job::Build),
        Ratio::ONE,
        "neutral"
    );
}

#[test]
fn effects_on_one_work_multiply() {
    let price = Effect::RepairPrice {
        kinds: &[ObjectKind::FieldEngineer],
        price: TWO_THIRDS,
    };
    let speeds = TechEffects::from_effects([(ME, price), (ME, price)]);
    assert_eq!(
        speeds.repair_price(Some(ME), ObjectKind::FieldEngineer),
        Ratio::new(4, 9)
    );
}

#[test]
fn players_without_technologies_bring_no_effects() {
    let players = [
        Player::starting(ME, "a".into(), Faction::Gdo),
        Player::starting(PlayerId(2), "b".into(), Faction::Cults),
    ];
    assert_eq!(TechEffects::of(&players), TechEffects::NONE);
}

/// Grid units are added for the owner's listed kinds alone, and two effects add up; an unlisted kind, another player's
/// unit and a neutral one gain none, and a sight effect adds nothing to a leash.
#[test]
fn grid_units_add_up_for_the_owner_s_listed_kinds() {
    let sight = Effect::Sight {
        kinds: &[ObjectKind::OperatorDrone, ObjectKind::Twister],
        gu: 2.0,
    };
    let leash = Effect::Leash {
        kinds: &[ObjectKind::OperatorDrone],
        gu: 0.5,
    };
    let effects = TechEffects::from_effects([(ME, sight), (ME, leash), (ME, leash)]);
    assert_eq!(effects.sight(Some(ME), ObjectKind::Twister), 2.0);
    assert_eq!(effects.sight(Some(ME), ObjectKind::OperatorDrone), 2.0);
    assert_eq!(effects.leash(Some(ME), ObjectKind::OperatorDrone), 1.0, "two add up");
    assert_eq!(effects.leash(Some(ME), ObjectKind::Twister), 0.0);
    assert_eq!(effects.sight(Some(ME), ObjectKind::Peacekeeper), 0.0, "unlisted");
    assert_eq!(effects.sight(Some(PlayerId(2)), ObjectKind::Twister), 0.0, "another's");
    assert_eq!(effects.sight(None, ObjectKind::Twister), 0.0, "neutral");
    assert_eq!(TechEffects::NONE.leash(Some(ME), ObjectKind::OperatorDrone), 0.0);
}
