use glam::Vec2;

use super::*;
use crate::defs::test_defs::TestDef;
use crate::economy::RATIO_ONE;
use crate::ids::PlayerId;
use crate::scenario::SpawnAt;
use crate::sim::Sim;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::{Ability, Command, DebugCommand, PlayerCommand, Reject, SimEvent, Tick};

/// A Drone Operator (1) and a Peacekeeper (2) of player 1, as they come into a game.
fn fresh_units() -> (Object, Object) {
    let builder = ScenarioBuilder::new(&"..........\n".repeat(8))
        .spawn(
            ObjectKind::DroneOperator,
            Some(PlayerId(1)),
            SpawnAt::Point(Vec2::new(100.0, 100.0)),
        )
        .spawn(
            ObjectKind::Peacekeeper,
            Some(PlayerId(1)),
            SpawnAt::Point(Vec2::new(300.0, 100.0)),
        );
    let sim = Sim::new(&builder.build());
    let unit = |id| sim.object(ObjectId(id)).expect("spawned").clone();
    (unit(1), unit(2))
}

/// The operator comes in with its type's start, and a type without a stock has none.
#[test]
fn a_unit_starts_with_its_types_stock() {
    let (operator, peacekeeper) = fresh_units();
    assert_eq!(
        operator.stock,
        Some(Stock {
            count: 1,
            buying: None,
            queued: 0
        })
    );
    assert_eq!(peacekeeper.stock, None);
    assert_eq!(fresh(ObjectKind::Peacekeeper), None);
}

/// Why a purchase can't start: the drone out first, then a purchase under way, then a full stock;
/// none once the drone has ended and the stock has room.
#[test]
fn a_purchase_starts_only_with_room_no_purchase_and_no_drone_out() {
    let (mut operator, _) = fresh_units();
    let stock_of = |o: &Object| o.stock.expect("a stock");
    assert_eq!(refusal(&operator, &stock_of(&operator)), Some(Unbuyable::Full));
    operator.drone = Some(ObjectId(9));
    operator.stock = Some(Stock {
        count: 0,
        buying: Some(Progress::new(160)),
        queued: 0,
    });
    assert_eq!(refusal(&operator, &stock_of(&operator)), Some(Unbuyable::DroneOut));
    operator.drone = None;
    assert_eq!(refusal(&operator, &stock_of(&operator)), Some(Unbuyable::Buying));
    operator.stock = Some(Stock {
        count: 0,
        buying: None,
        queued: 0,
    });
    assert_eq!(refusal(&operator, &stock_of(&operator)), None);
}

/// A purchase takes its frames at full speed, one a step, and adds its item at the last; a stock already at its max (a
/// lowered max's) takes none past it.
#[test]
fn a_purchase_adds_its_item_after_its_frames_and_never_past_the_max() {
    let (mut operator, _) = fresh_units();
    operator.stock = Some(Stock {
        count: 0,
        buying: None,
        queued: 0,
    });
    assert!(start_buying(&mut operator));
    let id = operator.id;
    let mut objects = BTreeMap::from([(id, operator)]);
    let frames = def_of(ObjectKind::DroneOperator).expect("a stock").frames;
    assert_eq!(frames, 160);
    for frame in 1..frames {
        assert_eq!(
            step(&mut objects, ObjectId(u32::MAX), &TechEffects::NONE),
            [],
            "frame {frame}"
        );
    }
    assert_eq!(step(&mut objects, ObjectId(u32::MAX), &TechEffects::NONE), [id]);
    assert_eq!(
        objects[&id].stock,
        Some(Stock {
            count: 1,
            buying: None,
            queued: 0
        })
    );
    let full = objects.get_mut(&id).unwrap();
    full.stock = Some(Stock {
        count: 1,
        buying: Some(Progress {
            elapsed: 159 * RATIO_ONE,
            total: 160,
        }),
        queued: 0,
    });
    assert_eq!(step(&mut objects, ObjectId(u32::MAX), &TechEffects::NONE), [id]);
    assert_eq!(objects[&id].stock.map(|s| s.count), Some(1), "never past the max");
    assert_eq!(
        step(&mut objects, ObjectId(1), &TechEffects::NONE),
        [],
        "only the units before the tick's new ones"
    );
}

/// A purchase at 2/3 of its time (`crate::tech_effects`, a test effect on the Drone Operator's purchases) takes its 160
/// frames in 107 steps, and one switched to it under way goes on from the frames done; another worker kind's effect
/// changes nothing.
#[test]
fn a_purchase_follows_its_owners_work_speed_at_once() {
    use crate::defs::{Effect, Job, Ratio};
    let effect = |kind| Effect::Work {
        kinds: match kind {
            ObjectKind::DroneOperator => &[ObjectKind::DroneOperator],
            _ => &[ObjectKind::Twister],
        },
        job: Job::Purchase,
        time: Ratio::new(2, 3),
    };
    let faster = TechEffects::from_effects([(PlayerId(1), effect(ObjectKind::DroneOperator))]);
    let others = TechEffects::from_effects([(PlayerId(1), effect(ObjectKind::Twister))]);
    let steps = |done: u32, speeds: &TechEffects| {
        let (mut operator, _) = fresh_units();
        let mut progress = Progress::new(160);
        progress.elapsed = done * RATIO_ONE;
        operator.stock = Some(Stock {
            count: 0,
            buying: Some(progress),
            queued: 0,
        });
        let id = operator.id;
        let mut objects = BTreeMap::from([(id, operator)]);
        (1..=160)
            .find(|_| !step(&mut objects, ObjectId(u32::MAX), speeds).is_empty())
            .expect("the purchase completes within 160 steps")
    };
    assert_eq!(steps(0, &faster), 107);
    assert_eq!(steps(80, &faster), 54, "the 80 frames left at 2/3");
    assert_eq!(steps(0, &others), 160);
}

/// The frames of the queuing test stock ([`queuing`]).
const FRAMES: u32 = 10;

/// A Drone Operator of player 1 (1) whose stock queues its purchases ([`PurchaseRule::Queued`]), `start` of 3, each
/// [`FRAMES`] long and 10 Space Crystals; the guard keeps its def.
fn queuing(start: u32) -> (TestDef, TestSim) {
    let def = TestDef::unit(ObjectKind::DroneOperator, |unit| {
        let stock = unit.stock.as_mut().expect("a stock");
        (stock.purchase, stock.max, stock.start, stock.frames) = (PurchaseRule::Queued, 3, start, FRAMES);
        stock.price = 10;
    });
    let builder = ScenarioBuilder::new(&"..........\n".repeat(8)).spawn(
        ObjectKind::DroneOperator,
        Some(PlayerId(1)),
        SpawnAt::Point(Vec2::new(100.0, 100.0)),
    );
    (def, TestSim::new(builder.build()))
}

/// The gate's answer to a Buy of unit 1 now.
fn gate(t: &TestSim) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand {
        player: PlayerId(1),
        command: Command::Ability {
            units: vec![ObjectId(1)],
            ability: Ability::Buy,
        },
    })
}

/// Presses Buy for unit 1 in the next tick, which runs, and returns that tick.
fn press(t: &mut TestSim) -> Tick {
    let tick = t.sim().tick() + 1;
    t.ability_at(tick, PlayerId(1), &[ObjectId(1)], Ability::Buy).step();
    tick
}

fn crystals(t: &TestSim) -> u32 {
    t.sim().player(PlayerId(1)).expect("in the game").crystals
}

/// The ticks of unit 1's purchases so far (`SimEvent::StockBought`).
fn bought(t: &TestSim) -> Vec<Tick> {
    (t.events().iter())
        .filter(|(_, e)| matches!(e, SimEvent::StockBought { unit } if *unit == ObjectId(1)))
        .map(|(tick, _)| *tick)
        .collect()
}

/// Three presses from 0 of 3, one a tick: each is paid at its press, and they run one after another, the items
/// arriving at `FRAMES`, 2 × and 3 × `FRAMES` from the first press (its own frame the first). A fourth is refused as
/// full, and so is one once the three have arrived.
#[test]
fn queued_purchases_run_one_after_another_up_to_the_free_stock() {
    let (_def, mut t) = queuing(0);
    let price = def_of(ObjectKind::DroneOperator).expect("a stock").price;
    let before = crystals(&t);
    let first = press(&mut t);
    for n in 1..=2 {
        assert_eq!(crystals(&t), before - n * price, "paid at press {n}");
        assert_eq!(gate(&t), Ok(()));
        press(&mut t);
    }
    assert_eq!(crystals(&t), before - 3 * price, "paid at press 3");
    let stock = t.sim().object(ObjectId(1)).and_then(|o| o.stock);
    assert!(stock.is_some_and(|s| s.count == 0 && s.buying.is_some() && s.queued == 2));
    assert_eq!(gate(&t), Err(Reject::StockFull(ObjectKind::OperatorDrone)), "a fourth");

    t.run_until(first + 3 * FRAMES);
    let arrivals: Vec<Tick> = [1, 2, 3].map(|n| first + n * FRAMES - 1).into();
    assert_eq!(bought(&t), arrivals);
    let stock = t.sim().object(ObjectId(1)).and_then(|o| o.stock);
    assert_eq!(
        stock,
        Some(Stock {
            count: 3,
            buying: None,
            queued: 0
        })
    );
    assert_eq!(crystals(&t), before - 3 * price, "paid once each");
    assert_eq!(gate(&t), Err(Reject::StockFull(ObjectKind::OperatorDrone)), "full");
}

/// With 1 of 3 held, two presses fit and a third is refused as full.
#[test]
fn queued_purchases_fit_only_the_room_left() {
    let (_def, mut t) = queuing(1);
    for _ in 0..2 {
        assert_eq!(gate(&t), Ok(()));
        press(&mut t);
    }
    assert_eq!(gate(&t), Err(Reject::StockFull(ObjectKind::OperatorDrone)));
}

/// A carrier that leaves the game with purchases waiting or under way has each refunded in full, and none completes.
#[test]
fn the_purchases_of_a_carrier_that_goes_are_refunded() {
    let (_def, mut t) = queuing(0);
    let before = crystals(&t);
    for _ in 0..3 {
        press(&mut t);
    }
    let stock = t.sim().object(ObjectId(1)).and_then(|o| o.stock);
    assert!(stock.is_some_and(|s| s.buying.is_some() && s.queued == 2));
    let tick = t.sim().tick() + 1;
    t.debug_at(tick, DebugCommand::Remove { id: ObjectId(1) });
    t.run(4 * FRAMES);
    assert!(t.sim().object(ObjectId(1)).is_none());
    assert_eq!(crystals(&t), before, "all three refunded");
    assert!(bought(&t).is_empty(), "none completes");
}

/// A cancel of unit 1 in the next tick, which runs.
fn cancel_next(t: &mut TestSim) {
    let tick = t.sim().tick() + 1;
    t.ability_at(tick, PlayerId(1), &[ObjectId(1)], Ability::CancelPurchase)
        .step();
}

/// Three presses from 0 of 3, then cancels: each takes off the last waiting, then the one under way, refunding its
/// price; with nothing bought, a cancel is refused (`Reject::NothingQueued`), and nothing completes.
#[test]
fn a_cancel_takes_off_the_last_purchase_refunded() {
    let (_def, mut t) = queuing(0);
    let price = def_of(ObjectKind::DroneOperator).expect("a stock").price;
    let before = crystals(&t);
    for _ in 0..3 {
        press(&mut t);
    }
    let stock = |t: &TestSim| t.sim().object(ObjectId(1)).and_then(|o| o.stock).expect("a stock");
    let progress = stock(&t).buying;
    for (n, queued) in [(1, 1), (2, 0)] {
        cancel_next(&mut t);
        assert_eq!(crystals(&t), before - (3 - n) * price, "cancel {n} refunded");
        assert_eq!(stock(&t).queued, queued);
        assert!(stock(&t).buying.is_some(), "the one under way goes on");
    }
    assert_ne!(stock(&t).buying, progress, "it went on meanwhile");
    cancel_next(&mut t);
    assert_eq!(crystals(&t), before);
    assert_eq!(stock(&t).buying, None);
    let cancel = PlayerCommand {
        player: PlayerId(1),
        command: Command::Ability {
            units: vec![ObjectId(1)],
            ability: Ability::CancelPurchase,
        },
    };
    assert_eq!(t.sim().validate(&cancel), Err(Reject::NothingQueued));
    t.run(2 * FRAMES);
    assert!(bought(&t).is_empty());
    assert_eq!(stock(&t).count, 0);
}
