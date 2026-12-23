//! The two unit types and the toggle's window (`factions/gdo/units/peacekeeper.md > Riot Shield > Two unit types`,
//! `> During the toggle`, `> Toggle time`): the type switches at the press; while the shield goes up or down the unit
//! is slow and doesn't attack, and only a shield all the way up protects; a press mid-way turns back from there; a
//! raise pressed mid-attack waits for the shot; the Barracks trains the Peacekeeper, and both types cost the same Unit
//! Control.

use sc_sim::testing::ScenarioBuilder;
use sc_sim::{DebugCommand, ProductionCommand, SpawnAt, TilePos};

use super::*;

/// The `KindChanged` events of the game: `(tick, unit, from, to)`.
fn kind_changes(t: &TestSim) -> Vec<(Tick, u32, ObjectKind, ObjectKind)> {
    t.events()
        .iter()
        .filter_map(|(tick, e)| match e {
            SimEvent::KindChanged { id, from, to } => Some((*tick, id.0, *from, *to)),
            _ => None,
        })
        .collect()
}

/// The unit's type at the press (`> Two unit types`). A walking Peacekeeper raised in tick 3 is a Peacekeeper
/// (Shielded) from that tick on, its shield on its way up; lowered in tick 24, a Peacekeeper again from that tick, its
/// shield on its way down. It stays the same unit: its id, HP and orders, and its walk goes on: 4.5 su a tick on
/// average in tick 2, 2.25 from the raise to the end of the lowering (ticks 3 to 24 + T − 2), and 4.5 again from then
/// on. Player 1's Unit Control stays 1 all along.
#[test]
fn the_type_switches_at_the_press() {
    let mut t = spawned(&[(PK, P1, Vec2::new(100.0, 300.0))], false);
    // The first full-speed stride after the slow ticks begins with the carry of the last one's leftover, a step of
    // 1.5 ticks' span (the invariant I3's carry allowance is for a speed factor other than 1).
    t.check_invariants(false);
    let to = OrderKind::Move(Target::Point(Vec2::new(900.0, 300.0)));
    t.order_at(2, P1, &ids(&[1]), to, false)
        .ability_at(3, P1, &ids(&[1]), RAISE)
        .ability_at(24, P1, &ids(&[1]), LOWER)
        .run_until(2);
    let hp = t.sim().object(ObjectId(1)).unwrap().hp;
    let mut seen = Vec::new();
    for tick in 3..=42 {
        t.run_until(tick);
        let unit = t.sim().object(ObjectId(1)).unwrap();
        let current = unit
            .orders
            .as_ref()
            .unwrap()
            .current
            .as_ref()
            .map(|active| active.order.kind);
        assert_eq!((unit.hp, current), (hp, Some(to)), "tick {tick}");
        assert_eq!(t.sim().unit_control(P1), 1, "tick {tick}");
        seen.push((tick, kind(&t, 1), shield(&t, 1)));
    }
    assert_eq!(
        seen[0],
        (3, SHIELDED, ShieldMode::Raising { left: T - 1 }),
        "the tick of the raise"
    );
    assert_eq!(seen[20], (23, SHIELDED, ShieldMode::Raised));
    assert_eq!(
        seen[21],
        (24, PK, ShieldMode::Lowering { left: T - 1 }),
        "the tick of the lowering"
    );
    assert_eq!(
        kind_changes(&t),
        [(3, 1, PK, SHIELDED), (24, 1, SHIELDED, PK)],
        "once each way, at each press"
    );
    // Its strides (`systems/units.md > StrideMovement`): a cycle is the Shielded type's 36 su in 16 ticks and the
    // Peacekeeper's 72 su in 16 at full speed, 32 at half; a long quarter (0.4 of it) is 4 ticks of a cycle's
    // first and third quarter, a short one (0.1) its second and fourth. Tick 2 is a long full-speed step, 7.2 su,
    // 1/16 into the cycle; the 32 slow ticks are the Shielded type's 21 (to 1.375 cycles: 48.6 su, as 36 + 14.4 + 1.8
    // less the first tick's 3.6) and the lowering Peacekeeper's 11 at half speed (to 1.71875: 61.2 − 32.4 of a
    // 72 su cycle, 28.8 su); the 8 full-speed ticks after them cover half a cycle, 36 su, whatever their place in it.
    assert_eq!(24 + T - 2 - 3 + 1, 32);
    let walked = 7.2 + 48.6 + 28.8 + 36.0;
    // Within 1/64 su: a stride's steps are rounded to it (`sc_sim::defs::STRIDE_STEP_GRAIN`), and the slow ticks
    // leave it mid-cycle.
    let off = t.pos(1) - Vec2::new(100.0 + walked, 300.0);
    assert!(off.length() <= 1.0 / 64.0, "it walked on: {}", t.pos(1));
}

/// The slowdown and the ban on attacks while toggling (`> During the toggle`). A walking Peacekeeper raised in tick 3
/// and lowered in tick 24 walks at half speed from tick 3 to the end of the lowering, tick 24 + T − 1, and at full
/// speed from then on; it never fires. Its strides (`systems/units.md > StrideMovement`) vary step by step: at half
/// speed none is longer than half a long step, 3.609375 su (7.2 at full speed); at full speed eight ticks, half a
/// cycle, cover 36 su (72 su a cycle), whatever its place in the cycle. The gate takes no Attack order for it while
/// it is a Peacekeeper (Shielded) (`Reject::CannotAttack`), and takes one from the lowering on, its shield on its way
/// down.
#[test]
fn while_the_shield_goes_up_or_down_the_unit_is_slow_and_does_not_attack() {
    let mut t = spawned(
        &[
            (PK, P1, Vec2::new(100.0, 300.0)), // 1
            (PK, P2, Vec2::new(250.0, 420.0)), // 2, in sight
        ],
        false,
    );
    // The first full-speed stride after the slow ticks begins with the carry of the last one's leftover (the
    // invariant I3's carry allowance is for a speed factor other than 1).
    t.check_invariants(false);
    let to = OrderKind::Move(Target::Point(Vec2::new(900.0, 300.0)));
    t.order_at(2, P1, &ids(&[1]), to, false)
        .ability_at(3, P1, &ids(&[1]), RAISE)
        .ability_at(24, P1, &ids(&[1]), LOWER)
        .run_until(2);
    let down = 24 + T - 1;
    let mut fast = 0.0;
    for tick in 3..=down + 7 {
        let before = t.pos(1);
        t.run_until(tick);
        let attack = t.sim().validate(&attack_order(&[1], 2, false));
        if tick < down {
            assert_ne!(shield(&t, 1), ShieldMode::Lowered, "tick {tick}");
        }
        let step = t.pos(1).distance(before);
        if tick < down {
            assert!(step > 0.0 && step <= 3.609375, "tick {tick}: {step}");
        } else {
            fast += step;
        }
        let takes = if tick < 24 { Err(Reject::CannotAttack) } else { Ok(()) };
        assert_eq!(attack, takes, "tick {tick}");
    }
    assert!((fast - 36.0_f32).abs() <= 1.0 / 32.0, "{fast}");
    assert_eq!(attacks_by(&t, 1), Vec::<Tick>::new());
}

/// Hits during the raise and the lowering: full damage while the shield isn't fully up. Ordered in tick 10, the
/// attackers hit in ticks 15 and 47 (Damage 8 on PointArmor 1: 7 in full, 3 behind a raised shield). Unit 1, raised in
/// tick 11, is on its way up in tick 15 (7) and up in tick 47 (3); unit 3, raised in tick 2 and lowered in tick 40, is
/// up in tick 15 (3) and on its way down in tick 47 (7).
#[test]
fn a_hit_mid_toggle_takes_full_damage() {
    let mut t = spawned(
        &[
            (PK, P1, Vec2::new(300.0, 300.0)), // 1
            (PK, P2, Vec2::new(300.0, 450.0)), // 2
            (PK, P1, Vec2::new(700.0, 300.0)), // 3
            (PK, P2, Vec2::new(700.0, 450.0)), // 4
        ],
        false,
    );
    t.ability_at(11, P1, &ids(&[1]), RAISE)
        .ability_at(2, P1, &ids(&[3]), RAISE)
        .ability_at(40, P1, &ids(&[3]), LOWER);
    for (attacker, target) in [(2, 1), (4, 3)] {
        t.at(10, P2, attack_order(&[attacker], target, false).command);
    }
    t.run_until(60);
    assert_eq!(hits_on(&t, 1), [(15, 7.0), (47, 3.0)], "mid-raise, then up");
    assert_eq!(hits_on(&t, 3), [(15, 3.0), (47, 7.0)], "up, then mid-lowering");
}

/// Press again halfway: lowering takes half the toggle time. Raised in tick 3, the shield is half-way up at the end of
/// tick 2 + T/2; lowered in the next tick, it is down at the end of tick 3 + T/2 + T/2 − 1, after T/2 ticks. Raised
/// again half-way down, it turns back up from there too.
#[test]
fn a_press_mid_way_turns_back_from_where_the_shield_is() {
    const HALF: Tick = T / 2;
    const { assert!(HALF * 2 == T) };
    let mut t = spawned(&[(PK, P1, Vec2::new(300.0, 300.0))], false);
    let lowered = 3 + HALF;
    t.ability_at(3, P1, &ids(&[1]), RAISE)
        .ability_at(lowered, P1, &ids(&[1]), LOWER)
        .run_until(lowered - 1);
    assert_eq!(shield(&t, 1), ShieldMode::Raising { left: HALF }, "half-way up");
    let mut down = lowered;
    while shield(t.step(), 1) != ShieldMode::Lowered {
        down += 1;
    }
    assert_eq!(down, lowered + HALF - 1, "down after T/2 ticks");

    // Up all the way, then down half-way, then up again: T/2 ticks to the top.
    t.ability_at(40, P1, &ids(&[1]), RAISE)
        .ability_at(60, P1, &ids(&[1]), LOWER)
        .ability_at(60 + HALF, P1, &ids(&[1]), RAISE)
        .run_until(60 + HALF - 1);
    assert_eq!(shield(&t, 1), ShieldMode::Lowering { left: HALF }, "half-way down");
    t.run_until(60 + HALF + HALF - 2);
    assert_eq!(shield(&t, 1), ShieldMode::Raising { left: 1 });
    assert_eq!(shield(t.step(), 1), ShieldMode::Raised, "up after T/2 ticks");
}

/// Peacekeepers fighting, press the shield key: every one raises its shield, some a few frames after the others. Five
/// Peacekeepers, ordered to attack one tick apart (unit `n` in tick `n + 1`), aim for 2 ticks, fire in the next (Aim 2,
/// Firing 1: unit `n` in tick `n + 3`), then cool down for 2 ticks. In tick 7 all five are given the raise, and all
/// five are Peacekeepers (Shielded) from that tick. Unit 1, its Cooldown over (ticks 5 and 6), and unit 5, still aiming
/// (an aim can be interrupted), start the shield up at once; units 2 to 4, in Cooldown or Firing
/// (`combat::mid_attack`), finish their shot first, their shields down, and start them up in the first tick after their
/// Cooldown: units 2 and 3 in ticks 8 and 9, and unit 4, whose aim was done and whose shot goes out in tick 7, in tick
/// 10. Each shot fired lands, unit 5's aim is cancelled, and nobody fires once shielded.
#[test]
fn fighting_peacekeepers_all_raise_some_a_few_frames_later() {
    let mut t = spawned(
        &[
            (PK, P1, Vec2::new(360.0, 200.0)),       // 1
            (PK, P1, Vec2::new(360.0, 260.0)),       // 2
            (PK, P1, Vec2::new(360.0, 320.0)),       // 3
            (PK, P1, Vec2::new(360.0, 380.0)),       // 4
            (PK, P1, Vec2::new(360.0, 440.0)),       // 5
            (SHIELDED, P2, Vec2::new(500.0, 320.0)), // 6, its shield up: it never fires back
        ],
        false,
    );
    for unit in 1..=5 {
        t.at(unit * 2 + 2, P1, attack_order(&[unit], 6, false).command);
    }
    t.ability_at(14, P1, &ids(&[1, 2, 3, 4, 5]), RAISE).run_until(12);
    let mut raised: Vec<(Tick, u32)> = Vec::new();
    while t.sim().tick() < 80 {
        t.step();
        for unit in 1..=5 {
            let up = t.sim().object(ObjectId(unit)).unwrap().riot_shield().unwrap().up;
            if up > 0 && !raised.iter().any(|&(_, id)| id == unit) {
                raised.push((t.sim().tick(), unit));
            }
            if t.sim().tick() >= 14 {
                assert_eq!(kind(&t, unit), SHIELDED, "#{unit} in tick {}", t.sim().tick());
            }
        }
    }
    assert_eq!(raised, [(14, 1), (14, 5), (16, 2), (18, 3), (20, 4)], "off the ground");
    let switched: Vec<(Tick, u32)> = kind_changes(&t).iter().map(|&(tick, id, _, _)| (tick, id)).collect();
    assert_eq!(switched, [(14, 1), (14, 2), (14, 3), (14, 4), (14, 5)], "at the press");
    let fired: Vec<(Tick, u32)> = t
        .events()
        .iter()
        .filter_map(|(tick, e)| match e {
            SimEvent::Attacked { attacker, .. } => Some((*tick, attacker.0)),
            _ => None,
        })
        .collect();
    assert_eq!(
        fired,
        [(9, 1), (11, 2), (13, 3), (15, 4)],
        "the shots under way, and no other"
    );
    assert_eq!(
        hits_on(&t, 6),
        [(9, 3.0), (11, 3.0), (13, 3.0), (15, 3.0)],
        "each one lands"
    );
    for unit in 1..=5 {
        assert_eq!(
            (kind(&t, unit), shield(&t, unit)),
            (SHIELDED, ShieldMode::Raised),
            "#{unit}"
        );
    }
}

/// The Barracks produces the unshielded Peacekeeper (`> Two unit types`). A Peacekeeper trained at a Barracks comes out
/// a Peacekeeper with its shield down, and the gate refuses to train a Peacekeeper (Shielded)
/// (`Reject::CannotProduce`).
/// Raised, it costs the Unit Control it did.
#[test]
fn the_barracks_trains_the_peacekeeper() {
    let flat = vec![".".repeat(30); 16].join("\n");
    let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
    let mut t = ScenarioBuilder::new(&flat)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(1, 1))
        .spawn(ObjectKind::Barracks, Some(P1), tile(8, 4))
        .start();
    let barracks = ObjectId(2);
    let train = |kind| Command::Production {
        objects: vec![barracks],
        command: ProductionCommand::Train(kind),
    };
    granted(&mut t, &[P1]);
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 500,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    )
    .at(1, P1, train(PK))
    .run_until(1);
    let refused = PlayerCommand {
        player: P1,
        command: train(SHIELDED),
    };
    assert_eq!(t.sim().validate(&refused), Err(Reject::CannotProduce(SHIELDED)));
    t.run_until(224);
    let trained = t
        .events()
        .iter()
        .find_map(|(_, e)| match e {
            SimEvent::UnitProduced { unit, .. } => Some(unit.0),
            _ => None,
        })
        .expect("a unit trained");
    assert_eq!((kind(&t, trained), shield(&t, trained)), (PK, ShieldMode::Lowered));
    assert_eq!(t.sim().unit_control(P1), 1);
    t.ability_at(225, P1, &ids(&[trained]), RAISE).run_until(225);
    assert_eq!((kind(&t, trained), t.sim().unit_control(P1)), (SHIELDED, 1));
}
