//! Nothing affects or moves a unit in stasis (`systems/mechanics/stasis.md > Rules`; `crate::stasis`): its orders
//! dropped and none taken, the casts and loads on it refused, no push, no sidestep and no crush, an aircraft held in
//! the air, a queued Stasis dropped, a Transport ending at its frozen Transporter and no area buff reaching it, each in
//! a game of the units a test puts down ([`game`]).

use std::cell::Cell;

use crate::buffs::BuffKind;
use crate::defs::AreaAbility;
use crate::testing::invariants::Invariants;

use super::*;

/// A test's units, from the first it puts down.
const FIRST: ObjectId = ObjectId(1);
const NEXT: ObjectId = ObjectId(2);
const THIRD: ObjectId = ObjectId(3);
/// A Transport's delay, ticks.
const DELAY: u32 = 16;

/// Player 1 of `faction` and player 2 of the Syndicate, with `units` at their points, their ids from [`FIRST`] on, and
/// [`casters`]' test def. One tick in.
fn game(faction: Faction, units: &[(ObjectKind, PlayerId, Vec2)]) -> (Vec<TestDef>, Sim) {
    let defs = vec![casters()];
    let mut builder = ScenarioBuilder::new(&format!("{}\n", ".".repeat(60)).repeat(22))
        .faction(P1, faction)
        .faction(P2, Faction::Syndicate);
    for &(kind, owner, at) in units {
        builder = builder.spawn(kind, Some(owner), SpawnAt::Point(at));
    }
    let mut sim = Sim::new(&builder.build());
    step(&mut sim, Vec::new());
    (defs, sim)
}

/// The Sabre Legionnaire as [`super::caster`] makes it, its energy full and not regenerating, with the Stasis Shield,
/// an Overcharge and a Transport of [`DELAY`] (`factions/colonists/units/transporter.md > Placeholder stats`).
fn casters() -> TestDef {
    let mut caster = ObjectKind::SabreLegionnaire.def().clone();
    caster.energy = Some(PoolDef {
        max: 200.0,
        start: PoolStart::At(200.0),
        refill: Refill::PerSecond(0.0),
        min: 0.0,
    });
    let on_unit = |effect, cost, targets, time, amount| {
        SpellDef::OnUnit(OnUnitDef {
            effect,
            cost,
            range: Some(7.0),
            targets,
            time,
            amount,
            cooldown: 0,
            bases: &[],
            gate: None,
            leash: None,
            queueable: true,
        })
    };
    caster.unit.as_mut().unwrap().spells = Vec::leak(vec![
        on_unit(
            OnUnitEffect::Stasis,
            CastCost::Fixed(100.0),
            CastTargets::Any,
            TIME,
            0.0,
        ),
        on_unit(
            OnUnitEffect::Overcharge,
            CastCost::Fixed(50.0),
            CastTargets::Own,
            320,
            50.0,
        ),
        SpellDef::OnUnit(OnUnitDef {
            effect: OnUnitEffect::Transport,
            cost: CastCost::PerCapacity(25.0),
            range: None,
            targets: CastTargets::Own,
            time: DELAY,
            amount: 0.0,
            cooldown: 0,
            bases: &[],
            gate: None,
            leash: None,
            queueable: true,
        }),
    ]);
    TestDef::set(caster)
}

/// Player 1's `caster` casts its `spell` on `target`.
fn cast(caster: ObjectId, spell: OnUnitEffect, target: ObjectId) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![caster],
            ability: Ability::CastOn { spell, target },
        },
    }
}

fn order_of(units: Vec<ObjectId>, kind: OrderKind, queue: bool) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Order { units, kind, queue },
    }
}

fn move_to(unit: ObjectId, to: Vec2, queue: bool) -> PlayerCommand {
    order_of(vec![unit], OrderKind::Move(Target::Point(to)), queue)
}

/// `id` is put in stasis in the next tick for `ticks` by the cast's own entry (`Sim::stasis`), which drops its orders
/// and what it engages.
fn freeze(sim: &mut Sim, id: ObjectId, ticks: u32) {
    sim.stasis(id, 1 + ticks);
    step(sim, Vec::new());
}

fn pos(sim: &Sim, id: ObjectId) -> Vec2 {
    sim.object(id).unwrap().pos
}

/// Steps `sim` until `done` holds, at most `limit` ticks, checking the movement invariants after each
/// (`crate::testing::invariants`), and asserting `each` after each: the events.
fn until(sim: &mut Sim, limit: u32, mut done: impl FnMut(&Sim) -> bool, mut each: impl FnMut(&Sim)) -> Vec<SimEvent> {
    let mut invariants = Invariants::new(sim);
    let inputs = TickInputs { commands: Vec::new() };
    let mut events = Vec::new();
    for _ in 0..limit {
        if done(sim) {
            return events;
        }
        sim.step(&inputs);
        events.extend(sim.events().iter().cloned());
        if let Err(violation) = invariants.check(sim, &inputs) {
            panic!("tick {}: {violation:?}", sim.tick());
        }
        each(sim);
    }
    assert!(done(sim), "not within {limit} ticks");
    events
}

/// Whether `id` stands at `at`.
fn at(sim: &Sim, id: ObjectId, at: Vec2) -> bool {
    pos(sim, id).distance(at) < 1.0
}

/// Player 1's Sabre [`FIRST`] casts Stasis on its Rifle Legionnaire [`NEXT`] under way to `A`, after a few ticks;
/// `during` are given in the stasis's next tick. Through it the Rifle doesn't move; the stasis is over.
fn frozen_under_way(during: Vec<PlayerCommand>) -> (Vec<TestDef>, Sim) {
    let units = [
        (ObjectKind::SabreLegionnaire, P1, Vec2::new(300.0, 700.0)),
        (ObjectKind::RifleLegionnaire, P1, Vec2::new(500.0, 700.0)),
    ];
    let (defs, mut sim) = game(Faction::Colonists, &units);
    step(&mut sim, vec![move_to(NEXT, A, false)]);
    run(&mut sim, 4);
    cast_now(&mut sim, FIRST, NEXT);
    let still = pos(&sim, NEXT);
    step(&mut sim, during);
    for _ in 2..TIME {
        step(&mut sim, Vec::new());
        assert_eq!(pos(&sim, NEXT), still, "tick {}", sim.tick);
    }
    assert_eq!(sim.stasis_of(NEXT), None, "over");
    (defs, sim)
}

const A: Vec2 = Vec2::new(500.0, 1100.0);
const B: Vec2 = Vec2::new(900.0, 700.0);

/// Whether `id` has no order, current or queued.
fn idle(sim: &Sim, id: ObjectId) -> bool {
    (sim.object(id).unwrap().orders.as_ref()).is_some_and(|orders| orders.current.is_none() && orders.queue.is_empty())
}

/// With no order given during it, its own are gone: it stands idle after it, never going on to `A`.
#[test]
fn its_own_orders_are_dropped_and_it_is_idle_after_the_stasis() {
    let (_defs, mut sim) = frozen_under_way(Vec::new());
    let still = pos(&sim, NEXT);
    assert!(idle(&sim, NEXT), "dropped");
    run(&mut sim, 40);
    assert!(idle(&sim, NEXT), "idle after");
    assert!(pos(&sim, NEXT).distance(still) < 1.0, "not towards A");
}

/// A Move given during it, with Shift or without, is refused: it stands idle after it, going nowhere.
#[test]
fn an_order_given_in_stasis_is_refused() {
    let (_defs, mut sim) = frozen_under_way(vec![move_to(NEXT, B, false), move_to(NEXT, B, true)]);
    let still = pos(&sim, NEXT);
    run(&mut sim, 40);
    assert!(idle(&sim, NEXT), "nothing taken");
    assert!(pos(&sim, NEXT).distance(still) < 1.0, "neither to A nor to B");
}

/// A Transport and an Overcharge on a unit in stasis, an own one, are refused and named so, and cost nothing.
#[test]
fn a_transport_or_an_overcharge_on_a_unit_in_stasis_is_refused() {
    let units = [
        (ObjectKind::SabreLegionnaire, P1, Vec2::new(300.0, 700.0)),
        (ObjectKind::RifleLegionnaire, P1, Vec2::new(1400.0, 700.0)),
        (ObjectKind::RifleLegionnaire, P1, Vec2::new(500.0, 700.0)),
    ];
    let (_defs, mut sim) = game(Faction::Colonists, &units);
    let transport = cast(FIRST, OnUnitEffect::Transport, NEXT);
    let overcharge = cast(FIRST, OnUnitEffect::Overcharge, THIRD);
    assert_eq!((sim.validate(&transport), sim.validate(&overcharge)), (Ok(()), Ok(())));
    freeze(&mut sim, NEXT, TIME);
    freeze(&mut sim, THIRD, TIME);
    assert_eq!(sim.validate(&transport), Err(Reject::TargetInStasis));
    assert_eq!(sim.validate(&overcharge), Err(Reject::TargetInStasis));
    let shields = sim.object(THIRD).unwrap().shields;
    step(&mut sim, vec![transport, overcharge]);
    assert_eq!(energy_of(&sim, FIRST), 200.0, "nothing spent");
    assert_eq!(sim.transport_of(NEXT), None);
    let third = sim.object(THIRD).unwrap();
    assert!(third.buffs.is_empty() && third.shields == shields, "no Overcharge");
}

/// A Supply Chopper's Load of a unit in stasis is refused, named so; one given before it is dropped, its unit not
/// sent: it stays where it is.
#[test]
fn a_carriers_load_of_a_unit_in_stasis_is_refused_or_dropped() {
    let units = [
        (ObjectKind::SupplyChopper, P1, Vec2::new(600.0, 600.0)),
        (ObjectKind::Peacekeeper, P1, Vec2::new(1800.0, 1000.0)),
    ];
    let (_defs, mut sim) = game(Faction::Gdo, &units);
    let load = order_of(vec![FIRST], OrderKind::Load(NEXT), false);
    assert_eq!(sim.validate(&load), Ok(()));
    step(&mut sim, vec![load.clone()]);
    let still = pos(&sim, NEXT);
    // In stasis from the next tick, as `freeze` puts it.
    sim.object_mut(NEXT).unwrap().stasis = Some(sim.tick + 1 + 120);
    assert_eq!(sim.validate(&load), Err(Reject::TargetInStasis));
    let dropped = Cell::new(false);
    until(
        &mut sim,
        400,
        |_| dropped.get(),
        |sim| {
            assert_eq!(pos(sim, NEXT), still);
            dropped.set((sim.events().iter()).any(|event| {
                matches!(event, SimEvent::OrderDropped { unit, order: OrderKind::Load(of) } if *unit == FIRST && *of == NEXT)
            }));
        },
    );
    assert!(sim.object(FIRST).unwrap().orders.as_ref().unwrap().current.is_none());
}

/// A unit in stasis in a friend's way is neither pushed nor sidesteps: the friend goes round it.
#[test]
fn a_unit_in_stasis_in_a_friends_way_stays_and_the_friend_goes_round() {
    let units = [
        (ObjectKind::RifleLegionnaire, P1, Vec2::new(600.0, 700.0)),
        (ObjectKind::RifleLegionnaire, P1, Vec2::new(300.0, 700.0)),
    ];
    let (_defs, mut sim) = game(Faction::Colonists, &units);
    freeze(&mut sim, FIRST, 240);
    let still = pos(&sim, FIRST);
    step(&mut sim, vec![move_to(NEXT, B, false)]);
    until(
        &mut sim,
        1000,
        |sim| at(sim, NEXT, B),
        |sim| assert_eq!(pos(sim, FIRST), still, "tick {}", sim.tick),
    );
}

/// An enemy Hand of Heaven driving into a Field Engineer in stasis, Light Infantry, crushes nothing: the engineer
/// takes nothing and stays, an obstacle the tank goes round. The engineer carries no weapon, so out of stasis it
/// doesn't walk after the tank as an armed unit's acquisition reach would take it. Its stasis lasts 240 ticks
/// (7.5 s): the tank, at 2.5 su a tick, meets it about 110 ticks on and has gone round it, some 170 su past it, when
/// the stasis ends.
#[test]
fn a_crusher_driving_into_light_infantry_in_stasis_crushes_nothing() {
    let units = [
        (ObjectKind::HandOfHeaven, P1, Vec2::new(300.0, 700.0)),
        (ObjectKind::FieldEngineer, P2, Vec2::new(600.0, 700.0)),
    ];
    let (_defs, mut sim) = game(Faction::Cults, &units);
    freeze(&mut sim, NEXT, 240);
    let (still, hp) = (pos(&sim, NEXT), sim.object(NEXT).unwrap().hp);
    step(&mut sim, vec![move_to(FIRST, B, false)]);
    let events = until(
        &mut sim,
        500,
        |sim| at(sim, FIRST, B),
        |sim| {
            let engineer = sim.object(NEXT).expect("not crushed");
            assert_eq!((engineer.pos, engineer.hp), (still, hp), "tick {}", sim.tick);
        },
    );
    assert!(!(events.iter()).any(|event| matches!(event, SimEvent::Crushed { .. })));
}

/// An aircraft and a glider under way, put in stasis, stay where they are in the air through it, and another
/// aircraft flying onto the first doesn't push it.
#[test]
fn an_aircraft_and_a_glider_in_stasis_stay_where_they_are() {
    let units = [
        (ObjectKind::Hornet, P1, Vec2::new(300.0, 700.0)),
        (ObjectKind::Sparrow, P1, Vec2::new(300.0, 900.0)),
        (ObjectKind::Hornet, P1, Vec2::new(700.0, 500.0)),
    ];
    let (_defs, mut sim) = game(Faction::Colonists, &units);
    step(
        &mut sim,
        vec![
            move_to(FIRST, Vec2::new(1500.0, 700.0), false),
            move_to(NEXT, Vec2::new(1500.0, 900.0), false),
        ],
    );
    run(&mut sim, 6);
    sim.object_mut(NEXT).unwrap().stasis = Some(sim.tick + 1 + TIME);
    freeze(&mut sim, FIRST, TIME);
    let still = (pos(&sim, FIRST), pos(&sim, NEXT));
    assert_ne!(still, (Vec2::new(300.0, 700.0), Vec2::new(300.0, 900.0)), "under way");
    step(&mut sim, vec![move_to(THIRD, still.0, false)]);
    for _ in 2..TIME {
        step(&mut sim, Vec::new());
        assert_eq!((pos(&sim, FIRST), pos(&sim, NEXT)), still, "tick {}", sim.tick);
    }
    assert!(pos(&sim, THIRD).distance(still.0) < 100.0, "the other came onto it");
    assert_eq!((sim.stasis_of(FIRST), sim.stasis_of(NEXT)), (None, None));
}

/// A Stasis queued with Shift on a unit put in stasis before its turn is dropped at its turn: nothing spent.
#[test]
fn a_queued_stasis_on_a_unit_in_stasis_at_its_turn_is_dropped() {
    let units = [
        (ObjectKind::SabreLegionnaire, P1, Vec2::new(300.0, 700.0)),
        (ObjectKind::SabreLegionnaire, P1, Vec2::new(300.0, 800.0)),
        (ObjectKind::RifleLegionnaire, P2, Vec2::new(600.0, 700.0)),
    ];
    let (_defs, mut sim) = game(Faction::Colonists, &units);
    let queued = OrderKind::CastOn {
        spell: OnUnitEffect::Stasis,
        target: THIRD,
    };
    step(
        &mut sim,
        vec![
            move_to(FIRST, Vec2::new(300.0, 600.0), false),
            order_of(vec![FIRST], queued, true),
        ],
    );
    cast_now(&mut sim, NEXT, THIRD);
    let until_tick = sim.stasis_of(THIRD);
    let idle = |sim: &Sim| {
        let orders = sim.object(FIRST).unwrap().orders.as_ref().unwrap();
        orders.current.is_none() && orders.queue.is_empty()
    };
    until(&mut sim, 100, idle, |_| {});
    assert_eq!(energy_of(&sim, FIRST), 200.0, "nothing spent");
    assert_eq!(sim.stasis_of(THIRD), until_tick, "the first Stasis's");
}

/// A Transporter put in stasis during a Transport's delay: the unit still arrives at the delay's end, beside the frozen
/// Transporter.
#[test]
fn a_transport_ends_at_its_frozen_transporter() {
    let units = [
        (ObjectKind::SabreLegionnaire, P1, Vec2::new(300.0, 700.0)),
        (ObjectKind::RifleLegionnaire, P1, Vec2::new(1400.0, 700.0)),
    ];
    let (_defs, mut sim) = game(Faction::Colonists, &units);
    step(&mut sim, vec![cast(FIRST, OnUnitEffect::Transport, NEXT)]);
    let arrives = sim.transport_of(NEXT).expect("under way").arrives;
    freeze(&mut sim, FIRST, TIME);
    let still = pos(&sim, FIRST);
    let arrived = Cell::new(None);
    until(
        &mut sim,
        DELAY + 2,
        |_| arrived.get().is_some(),
        |sim| {
            let event = sim
                .events()
                .iter()
                .any(|e| matches!(e, SimEvent::Transported { unit, .. } if *unit == NEXT));
            arrived.set(arrived.get().or(event.then_some(sim.tick)));
        },
    );
    assert_eq!(arrived.get(), Some(arrives), "at the delay's end");
    assert_eq!(pos(&sim, FIRST), still);
    assert!(pos(&sim, NEXT).distance(still) < 60.0, "beside it");
}

/// The buffs of `id` now.
fn buffs_of(sim: &Sim, id: ObjectId) -> Vec<BuffKind> {
    (sim.object(id).unwrap().buffs.iter())
        .map(|buff| buff.ability)
        .collect()
}

/// A Prayer-mobile's Inspire and Suppress over two of its Recruits, one in stasis: only the other gets them.
#[test]
fn no_area_buff_reaches_a_unit_in_stasis() {
    let units = [
        (ObjectKind::PrayerMobile, P1, Vec2::new(600.0, 700.0)),
        (ObjectKind::Recruit, P1, Vec2::new(720.0, 670.0)),
        (ObjectKind::Recruit, P1, Vec2::new(720.0, 730.0)),
    ];
    let (_defs, mut sim) = game(Faction::Cults, &units);
    freeze(&mut sim, NEXT, 400);
    for ability in [AreaAbility::Inspire, AreaAbility::Suppress] {
        sim.object_mut(FIRST).unwrap().energy = Some(crate::pool::units(100.0));
        let cast = PlayerCommand {
            player: P1,
            command: Command::Cast {
                casters: vec![FIRST],
                ability,
                at: pos(&sim, FIRST),
            },
        };
        assert_eq!(sim.validate(&cast), Ok(()), "{ability:?}");
        step(&mut sim, vec![cast]);
        assert!(buffs_of(&sim, THIRD).contains(&BuffKind::Area(ability)), "{ability:?}");
        assert_eq!(buffs_of(&sim, NEXT), Vec::new(), "{ability:?}");
    }
}
