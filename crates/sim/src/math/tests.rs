use super::*;

/// A U-turn at pi/4 a tick takes four ticks: the rounding the first three leave doesn't cost a fifth.
#[test]
fn a_turn_of_pi_at_a_quarter_pi_a_tick_takes_four_ticks() {
    for start in [0.0, 1.0, -2.5, PI] {
        let wanted = wrap_angle(start + PI);
        let mut facing = start;
        let ticks = (1..=8)
            .find(|_| turn_toward(&mut facing, wanted, PI / 4.0).done)
            .expect("the turn completes within eight ticks");
        assert_eq!(ticks, 4, "from {start}");
        assert_eq!(facing, wanted, "from {start}");
    }
}

/// A turn over the budget by more than a rounding turns the budget and goes on.
#[test]
fn a_turn_over_the_budget_turns_the_budget() {
    let mut facing = 0.0;
    let turn = turn_toward(&mut facing, 1.0, 0.5);
    assert_eq!(
        turn,
        Turn {
            angle: 0.5,
            done: false
        }
    );
    assert_eq!(facing, 0.5);
}
