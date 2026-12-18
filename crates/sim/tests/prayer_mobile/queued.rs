//! Inspire and Suppress Shift-queued (`systems/mechanics/energy_and_effects.md > Queueing`;
//! `factions/cults/units/prayer_mobile.md > Abilities`): the order `OrderKind::CastToward` behind a Move, cast at its
//! turn if the vehicle has the energy then, paying then, else dropped with nothing paid; and a queue of both through
//! save and load.

use sc_sim::{OrderKind, Sim, SpawnAt, Target};

use super::aimed::{HALF_ARC, off_facing, orders, screeches};
use super::*;

/// Where player 1's Prayer-mobile (1) starts, facing east.
const START: Vec2 = Vec2::new(300.0, 640.0);
/// The Move's end, east of [`START`].
const A: Vec2 = Vec2::new(900.0, 640.0);

/// A game of 40 × 20 tiles in which player 1's Prayer-mobile stands at [`START`], charged to `points`; auto-targeting
/// off.
fn charged(points: u32) -> TestSim {
    let mut t = versus(Faction::Cults, 40, 20)
        .spawn(PRAYER_MOBILE, Some(P1), SpawnAt::Point(START))
        .start();
    t.without_auto_targeting();
    charge(&mut t, id(1), points);
    t
}

/// The vehicle's Move to [`A`] in the next tick, then each of `casts` Shift-queued, one a tick, each taken by the
/// gate: the tick of the Move.
fn move_then(t: &mut TestSim, casts: &[(AreaAbility, Vec2)]) -> Tick {
    let pm = id(1);
    let c = t.sim().tick() + 1;
    t.order_at(c, P1, &[pm], OrderKind::Move(Target::Point(A)), false);
    t.run_until(c);
    for &(ability, at) in casts {
        let queued = Command::Order {
            units: vec![pm],
            kind: OrderKind::CastToward { ability, at },
            queue: true,
        };
        assert_eq!(validate(t, queued.clone()), Ok(()), "{ability:?} queued");
        let tick = t.sim().tick() + 1;
        t.at(tick, P1, queued);
        t.run_until(tick);
    }
    c
}

/// The Inspire casts so far: their ticks and the centres they were cast round.
fn inspires(t: &TestSim) -> Vec<(Tick, Vec2)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Cast {
                ability: INSPIRE, at, ..
            } => Some((*tick, at)),
            _ => None,
        })
        .collect()
}

/// Move to A, then a Suppress at a point north of A Shift-queued: the vehicle drives to A, then round until the point
/// is within its arc, and screeches toward it, paying its 100 then; it stands after.
#[test]
fn a_queued_suppress_drives_to_its_move_end_then_aims_and_casts() {
    let mut t = charged(100);
    let pm = id(1);
    let at = A + Vec2::new(0.0, -400.0);
    let before = energy(&t, pm);
    let c = move_then(&mut t, &[(SUPPRESS, at)]);
    assert_eq!(
        orders(&t, pm),
        [
            OrderKind::Move(Target::Point(A)),
            OrderKind::CastToward { ability: SUPPRESS, at }
        ]
    );
    let mut closest = f32::MAX;
    while screeches(&t).is_empty() {
        assert!(t.sim().tick() < c + 2400, "cast");
        closest = closest.min(t.sim().object(pm).unwrap().pos.distance(A));
        t.step();
    }
    let (tick, _) = screeches(&t)[0];
    assert!(closest < 48.0, "drove to A first: {closest}");
    assert!(off_facing(&t, pm, at) <= HALF_ARC, "aimed within its arc");
    let spent = before + (tick - c + 1) as u32 * A_TICK - energy(&t, pm);
    assert!(spent.abs_diff(100 * ONE) <= 2 * A_TICK, "paid its 100 then: {spent}");
    assert_eq!(orders(&t, pm), [], "it stands");
}

/// Move to A, then an Inspire Shift-queued (the client's point, where the vehicle stood): it is cast round A, where the
/// vehicle stands at its turn.
#[test]
fn a_queued_inspire_is_cast_round_where_its_move_ended() {
    let mut t = charged(75);
    let pm = id(1);
    let c = move_then(&mut t, &[(INSPIRE, START)]);
    while inspires(&t).is_empty() {
        assert!(t.sim().tick() < c + 2400, "cast");
        t.step();
    }
    let (_, centre) = inspires(&t)[0];
    assert!(centre.distance(A) < 48.0, "round A: {centre}");
    assert!(energy(&t, pm) < 5 * ONE, "paid its 75 then");
    assert_eq!(orders(&t, pm), [], "it stands");
}

/// Both queued behind the Move with the vehicle's energy spent: at each one's turn it is short, so each is dropped,
/// with its `SimEvent::OrderDropped`, nothing cast and nothing paid.
#[test]
fn queued_casts_short_of_energy_at_their_turn_are_dropped_with_nothing_paid() {
    let mut t = charged(75);
    let pm = id(1);
    cast_now(&mut t, pm, INSPIRE);
    let (left, from) = (energy(&t, pm), t.sim().tick());
    let suppress = OrderKind::CastToward {
        ability: SUPPRESS,
        at: A + Vec2::new(0.0, -400.0),
    };
    let inspire = OrderKind::CastToward {
        ability: INSPIRE,
        at: START,
    };
    let c = move_then(&mut t, &[(SUPPRESS, A + Vec2::new(0.0, -400.0)), (INSPIRE, START)]);
    let dropped = |t: &TestSim| -> Vec<OrderKind> {
        (t.events().iter())
            .filter_map(|(_, e)| match *e {
                SimEvent::OrderDropped { unit, order } if unit == pm => Some(order),
                _ => None,
            })
            .collect()
    };
    while dropped(&t).len() < 2 {
        assert!(t.sim().tick() < c + 2400, "both dropped: {:?}", dropped(&t));
        t.step();
    }
    assert_eq!(dropped(&t), [suppress, inspire]);
    assert_eq!(screeches(&t), [], "no screech");
    assert_eq!(inspires(&t).len(), 1, "only the first Inspire");
    let regenerated = (t.sim().tick() - from) * A_TICK;
    assert_eq!(energy(&t, pm), left + regenerated, "nothing paid");
    assert_eq!(orders(&t, pm), []);
}

/// A game with a Move, a queued Suppress and a queued Inspire saves and loads as the same game, which goes on alike.
#[test]
fn queued_casts_go_on_alike_after_a_save() {
    let mut t = charged(100);
    move_then(&mut t, &[(SUPPRESS, A + Vec2::new(0.0, -400.0)), (INSPIRE, START)]);
    let mut loaded: Sim = serde_json::from_str(&serde_json::to_string(t.sim()).unwrap()).unwrap();
    assert_eq!(&loaded, t.sim());
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    for _ in 0..1200 {
        t.step();
        loaded.step(t.replay().inputs.last().unwrap());
        assert_eq!(loaded.state_hash(), t.sim().state_hash(), "tick {}", t.sim().tick());
    }
    assert_eq!(screeches(&t).len(), 1, "the queued Suppress cast");
}

/// One press, one caster (`systems/mechanics/energy_and_effects.md > Energy pools`): with two Prayer-mobiles
/// selected and moving, a Shift Suppress queues on one of them only.
#[test]
fn a_queued_suppress_goes_to_one_of_two_selected_casters() {
    let mut t = versus(Faction::Cults, 40, 20)
        .spawn(PRAYER_MOBILE, Some(P1), SpawnAt::Point(START))
        .spawn(PRAYER_MOBILE, Some(P1), SpawnAt::Point(START + Vec2::new(0.0, 100.0)))
        .start();
    t.without_auto_targeting();
    let c = t.sim().tick() + 1;
    t.order_at(c, P1, &[id(1), id(2)], OrderKind::Move(Target::Point(A)), false);
    t.run_until(c);
    let queued = Command::Order {
        units: vec![id(1), id(2)],
        kind: OrderKind::CastToward {
            ability: SUPPRESS,
            at: A,
        },
        queue: true,
    };
    assert_eq!(validate(&t, queued.clone()), Ok(()));
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, queued);
    t.run_until(tick);
    let queued = |u| orders(&t, u).iter().any(|k| matches!(k, OrderKind::CastToward { .. }));
    assert!(queued(id(1)), "the first caster queues it");
    assert!(!queued(id(2)), "the second doesn't");
}
