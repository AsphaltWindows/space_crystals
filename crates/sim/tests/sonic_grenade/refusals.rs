//! The one grenade a Guard carries (`factions/syndicate/units/guard.md > Sonic Grenade (ability)`): spent by
//! its throw, after which the ability is refused; each of a selection throws its own
//! (`systems/controls/selection.md > No smart-casting`); a throw Shift-queued behind a move.

use sc_sim::{OrderKind, PlayerCommand, Reject};

use super::*;

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

fn thrown(t: &TestSim, id: ObjectId) -> bool {
    t.sim().object(id).expect("alive").grenade_thrown
}

/// Two Guards selected (1, 2), 42 su apart (1 su between them), throw at one point: each throws its own, in the same
/// tick. After that, the ability is refused for both, as a cast or as its order (`Reject::NoSonicGrenade`), and for
/// either one.
#[test]
fn after_its_throw_r_is_refused_and_two_guards_each_throw_theirs() {
    let second = ObjectId(2);
    let mut t = game(&[(GUARD, P1, FROM + Vec2::new(0.0, 42.0))]);
    let both = [THROWER, second];
    assert_eq!(validate(&t, throw(&both, AT)), Ok(()));
    t.at(2, P1, throw(&both, AT));
    t.run_until(2);
    let throwers: Vec<(Tick, ObjectId)> = launches(&t).iter().map(|l| (l.0, l.1)).collect();
    assert_eq!(throwers, [(2, THROWER), (2, second)]);
    assert!(thrown(&t, THROWER) && thrown(&t, second));
    for units in [&both[..], &[THROWER], &[second]] {
        assert_eq!(validate(&t, throw(units, AT)), Err(Reject::NoSonicGrenade), "{units:?}");
        let order = Command::Order {
            units: units.to_vec(),
            kind: OrderKind::ThrowGrenade { at: AT },
            queue: false,
        };
        assert_eq!(validate(&t, order), Err(Reject::NoSonicGrenade), "{units:?}");
    }
    // The second, a few su further off, lands a tick later.
    let lands: Vec<Tick> = launches(&t).iter().map(|l| l.4).collect();
    t.run_until(lands[0].max(lands[1]));
    let bursts: Vec<(Tick, ObjectId)> = bursts(&t).iter().map(|b| (b.0, b.1)).collect();
    assert_eq!(
        bursts,
        [(lands[0], THROWER), (lands[1], second)],
        "each bursts as it lands"
    );
}

/// A throw Shift-queued behind a move: the Guard walks 64 su north, then throws at the point from there, 248 su off.
#[test]
fn a_queued_throw_follows_its_move() {
    let mut t = game(&[]);
    let stop = FROM - Vec2::new(0.0, 64.0);
    t.order_at(2, P1, &[THROWER], OrderKind::Move(Target::Point(stop)), false);
    let queued = Command::Order {
        units: vec![THROWER],
        kind: OrderKind::ThrowGrenade { at: AT },
        queue: true,
    };
    assert_eq!(validate(&t, queued.clone()), Ok(()));
    t.at(2, P1, queued);
    until_burst(&mut t);
    let [(_, _, from, to, _)] = launches(&t)[..] else {
        panic!("one launch: {:?}", launches(&t));
    };
    assert!(
        from.distance(stop) < 1.0 && to == AT,
        "thrown from where its move ended: {from}"
    );
}
