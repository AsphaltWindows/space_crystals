//! The replay's simulation rate (`core/scale.md > SimulationFrame`): recorded, read back, and a replay of another
//! rate refused.

use super::*;
use crate::testing::ScenarioBuilder;

fn replay() -> Replay {
    let mut replay = Replay::new(ScenarioBuilder::new(&"........\n".repeat(4)).build());
    let mut sim = replay.start();
    for _ in 0..3 {
        let inputs = TickInputs::default();
        sim.step(&inputs);
        replay.record_checked(Some(inputs), &sim);
    }
    replay
}

/// A recording says the rate it was played at, and keeps it through its file.
#[test]
fn the_rate_round_trips() {
    let replay = replay();
    assert_eq!(replay.ticks_per_second, TICKS_PER_SECOND);
    let json = serde_json::to_string(&replay).unwrap();
    assert!(
        json.starts_with(&format!("{{\"ticks_per_second\":{TICKS_PER_SECOND},")),
        "{json}"
    );
    let back: Replay = serde_json::from_str(&json).unwrap();
    assert_eq!(back, replay);
    assert_eq!(back.check_rate(), Ok(()));
}

/// A file saved before replays said their rate was played at 16 frames a second, and still loads and plays.
#[test]
fn a_replay_without_a_rate_was_recorded_at_16() {
    let replay = replay();
    let mut json = serde_json::to_value(&replay).unwrap();
    json.as_object_mut().unwrap().remove("ticks_per_second");
    let back: Replay = serde_json::from_value(json).unwrap();
    assert_eq!(back.ticks_per_second, RATE_OF_A_REPLAY_WITHOUT_ONE);
    assert_eq!(RATE_OF_A_REPLAY_WITHOUT_ONE, 16);
    if TICKS_PER_SECOND == 16 {
        assert_eq!(back, replay);
        assert!(back.run_checked().is_ok());
    }
}

/// A replay of another rate is refused, naming both rates.
#[test]
fn a_replay_of_another_rate_is_refused() {
    let mut replay = replay();
    let other = TICKS_PER_SECOND * 2;
    replay.ticks_per_second = other;
    let json = serde_json::to_string(&replay).unwrap();
    let back: Replay = serde_json::from_str(&json).unwrap();
    let wrong = WrongRate {
        recorded: other,
        plays: TICKS_PER_SECOND,
    };
    assert_eq!(back.check_rate(), Err(wrong));
    assert_eq!(back.run_checked().err(), Some(ReplayError::Rate(wrong)));
    assert_eq!(
        wrong.to_string(),
        format!("recorded at {other} frames a second; this version plays {TICKS_PER_SECOND}")
    );
}
