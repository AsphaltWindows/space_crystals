//! The parent's buffs on its illusions, and Mirage as a step of the order queue
//! (`factions/cults/units/disciple.md > Spells > Mirage`: its Health and Shift-queueing lines).

use super::*;
use sc_sim::buffs::Buff;
use sc_sim::{AreaAbility, Target, secs};

/// `factions/cults/units/prayer_mobile.md > Placeholder stats`: Inspire's 75 energy, and its 10 s in ticks.
const INSPIRE_COST: u32 = 75;
const INSPIRE_TICKS: Tick = secs(10.0);
/// 4 s, in ticks.
const FOUR_S: Tick = secs(4.0);

/// Unit `id`'s buffs.
fn buffs(t: &TestSim, id: u32) -> Vec<Buff> {
    t.sim().object(ObjectId(id)).expect("on the map").buffs.clone()
}

/// Unit `id`'s top speed now, its buffs' included (`Object::max_speed`).
fn top_speed(t: &TestSim, id: u32) -> f32 {
    t.sim()
        .object(ObjectId(id))
        .expect("on the map")
        .max_speed(t.sim().research())
}

/// The Move order to the point `(x, y)`.
fn move_to(x: f32, y: f32) -> OrderKind {
    OrderKind::Move(Target::Point(Vec2::new(x, y)))
}

/// Player 1's `units` queue a Mirage in tick `tick` (Shift+F).
fn queue_mirage(t: &mut TestSim, tick: Tick, units: &[u32]) {
    t.order_at(tick, P1, &ids(units), OrderKind::Mirage, true);
}

/// The orders dropped so far, as `(tick, unit, order)`.
fn dropped(t: &TestSim) -> Vec<(Tick, u32, OrderKind)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::OrderDropped { unit, order } => Some((*tick, unit.0, order)),
            _ => None,
        })
        .collect()
}

/// Inspire a Disciple, and cast Mirage 4 s later: all five move at the inspired speed, and the illusions' buff ends in
/// the same tick as the parent's. Player 1's Prayer-mobile (2) stands west of the Disciple (1) and charges its 75,
/// then inspires it in tick `c`; the Disciple casts Mirage in tick `c` + 64, its illusions (3 to 6) with the parent's
/// buff, until the same tick, and all five walk east from the next tick: each tick, each illusion's top speed is its
/// parent's, the inspired one while the buff lasts and the plain one from the tick it ends, and each covers what the
/// parent covers.
#[test]
fn an_inspired_disciple_s_illusions_move_at_its_speed_and_lose_the_buff_with_it() {
    let mut t = quiet(
        flat(80, 20)
            .spawn(DISCIPLE, Some(P1), point(AT.x, AT.y))
            .spawn(ObjectKind::PrayerMobile, Some(P1), point(AT.x - 200.0, AT.y))
            .start(),
    );
    let plain = top_speed(&t, 1);
    let charged = |t: &TestSim| {
        (t.sim().object(ObjectId(2)).and_then(sc_sim::energy::of)).is_some_and(|e| e.0 >= INSPIRE_COST as f32)
    };
    step_until(&mut t, 9600, "the vehicle charged", charged);
    let c = t.sim().tick() + 1;
    let inspire = Command::Cast {
        casters: ids(&[2]),
        ability: AreaAbility::Inspire,
        at: t.pos(2),
    };
    t.at(c, P1, inspire);
    t.run_until(c);
    let until = c + INSPIRE_TICKS;
    assert_eq!(
        buffs(&t, 1),
        [Buff::new(AreaAbility::Inspire.into(), until)],
        "inspired"
    );
    let inspired = top_speed(&t, 1);
    assert!(inspired > plain, "{inspired} over {plain}");
    let m = c + FOUR_S;
    cast(&mut t, m, &[1]);
    t.run_until(m);
    assert_eq!(illusions(&t, 1), [3, 4, 5, 6]);
    for id in [3, 4, 5, 6] {
        assert_eq!(
            buffs(&t, id),
            buffs(&t, 1),
            "#{id}: the parent's buff, for the time it has left"
        );
    }
    for id in [1, 3, 4, 5, 6] {
        let y = t.pos(id).y;
        order(&mut t, m + 1, P1, &[id], move_to(4800.0, y));
    }
    let mut last = [1, 3, 4, 5, 6].map(|id| t.pos(id));
    while t.sim().tick() < until + 20 {
        // The stride in play when the buff ends carries its leftover time into the next, a plain one's, first tick
        // (`systems/units.md > StrideMovement > Rules`): a step up to twice the plain peak, which I3's bound doesn't
        // allow for a cycle of a whole number of ticks. From the buff's end the test compares the steps itself.
        if t.sim().tick() == until {
            t.check_invariants(false);
        }
        step_checked(&mut t);
        let tick = t.sim().tick();
        // The buff ends after the last tick it works in: from then on, the plain speed.
        let speed = if tick + 1 < until { inspired } else { plain };
        let now = [1, 3, 4, 5, 6].map(|id| t.pos(id));
        for (i, id) in [1, 3, 4, 5, 6].into_iter().enumerate() {
            assert_eq!(top_speed(&t, id), speed, "tick {tick}: #{id}'s top speed");
            assert_eq!(
                buffs(&t, id).is_empty(),
                buffs(&t, 1).is_empty(),
                "tick {tick}: #{id}'s buff"
            );
            if tick > m + 2 {
                let step = now[i].distance(last[i]);
                assert_eq!(
                    step,
                    now[0].distance(last[0]),
                    "tick {tick}: #{id} keeps up with its parent"
                );
            }
        }
        last = now;
    }
}

/// Order a Move, then Shift+F: Mirage casts when the Disciple arrives. Player 1's Disciple (1) walks 6 grid units east
/// from tick 1, a Mirage queued behind: it casts when the Disciple stands at the Move's end, its illusions (2 to 5)
/// round that point, and not before.
#[test]
fn a_move_then_shift_f_casts_mirage_on_arrival() {
    let mut t = lone();
    let to = Vec2::new(AT.x + 6.0 * GU, AT.y);
    order(&mut t, 1, P1, &[1], move_to(to.x, to.y));
    queue_mirage(&mut t, 1, &[1]);
    step_until(&mut t, 1200, "the queued Mirage", |t| !mirages(t).is_empty());
    let cast = mirages(&t);
    let [(tick, disciple, made)] = &cast[..] else {
        panic!("one Mirage: {cast:?}");
    };
    assert!(*tick > 10, "on arrival, not at once: tick {tick}");
    assert_eq!((*disciple, made.clone()), (1, vec![2, 3, 4, 5]));
    assert!(t.pos(1).distance(to) < 1.0, "at the Move's end: {:?}", t.pos(1));
    assert_eq!(t.pos(2), to - Vec2::Y * GU, "round where it arrived");
    assert_eq!(dropped(&t), []);
}

/// With too little energy when its turn comes, a queued Mirage casts nothing, and the player gets the refusal
/// feedback. Player 1's Disciple (1) casts Mirage in each tick until its energy is spent; then it walks 3 grid units east, a
/// Mirage queued behind, which the gate takes: on arrival, with a few points, it is dropped, a `SimEvent::OrderDropped`,
/// nothing cast and nothing spent, and the Disciple stands idle.
#[test]
fn a_queued_mirage_without_the_energy_is_dropped_with_the_refusal_feedback() {
    let mut t = lone();
    // Casts until what is left of the energy is less than the cost, then walks.
    let casts = (start() / cost()) as Tick;
    for tick in 1..=casts {
        cast(&mut t, tick, &[1]);
    }
    let to = Vec2::new(AT.x + 3.0 * GU, AT.y);
    order(&mut t, casts + 1, P1, &[1], move_to(to.x, to.y));
    t.run_until(casts);
    let queued = Command::Order {
        units: ids(&[1]),
        kind: OrderKind::Mirage,
        queue: true,
    };
    assert_eq!(
        validate(&t, P1, queued),
        Ok(()),
        "the gate leaves the energy to its turn"
    );
    queue_mirage(&mut t, casts + 1, &[1]);
    step_until(&mut t, 1200, "the Mirage dropped", |t| !dropped(t).is_empty());
    let [(tick, unit, kind)] = dropped(&t)[..].try_into().expect("one dropped");
    assert_eq!((unit, kind), (1, OrderKind::Mirage));
    assert!(t.pos(1).distance(to) < 1.0, "on arrival, tick {tick}");
    assert_eq!(mirages(&t).len(), casts as usize, "nothing more cast");
    let before = energy(&t, 1);
    assert!(before < cost(), "{before} points");
    step_checked(&mut t);
    assert_eq!(energy(&t, 1), before + A_TICK, "nothing spent");
    let o = t.sim().object(ObjectId(1)).expect("the Disciple");
    assert!(
        o.orders
            .as_ref()
            .is_none_or(|orders| orders.current.is_none() && orders.queue.is_empty()),
        "idle"
    );
}

/// Plain F during a Move still casts at once. Player 1's Disciple (1) walks east from tick 1 and casts Mirage, not
/// queued, in tick 10: its illusions come in tick 10, and it walks on.
#[test]
fn plain_f_during_a_move_casts_at_once() {
    let mut t = lone();
    order(&mut t, 1, P1, &[1], move_to(AT.x + 8.0 * GU, AT.y));
    cast(&mut t, 10, &[1]);
    t.run_until(10);
    assert_eq!(mirages(&t), [(10, 1, vec![2, 3, 4, 5])]);
    let at = t.pos(1);
    t.run_until(20);
    assert!(t.pos(1).x > at.x, "it walks on: {:?} from {at:?}", t.pos(1));
}

/// An illusion's Shift+F is refused (`Reject::IllusionsCantCast`), as its F is.
#[test]
fn an_illusion_s_shift_f_is_refused() {
    let mut t = lone();
    cast(&mut t, 1, &[1]);
    t.run_until(1);
    let queued = Command::Order {
        units: ids(&[2]),
        kind: OrderKind::Mirage,
        queue: true,
    };
    assert_eq!(validate(&t, P1, queued), Err(Reject::IllusionsCantCast));
    assert_eq!(validate(&t, P1, mirage(&[2])), Err(Reject::IllusionsCantCast));
}
