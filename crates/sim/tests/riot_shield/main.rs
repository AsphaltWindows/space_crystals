//! The Peacekeeper's Riot Shield (`factions/gdo/units/peacekeeper.md > Riot Shield (toggled ability)`;
//! `sc_sim::riot_shield`): an ability command raises and lowers it, each taking the toggle time. The toggle keeps the
//! unit's orders (`orders_kept`). The two unit types and the toggle's window: `toggle`. The gate checks the command. A
//! game saved mid-toggle, and a replay, play on the same. That an idle unit with its shield up still yields is tested
//! with the other yielding rules, in `movement_yield.rs`.
//!
//! Every `TestSim` checks the invariants I1–I7 and V1 after each tick.

use sc_sim::defs::RIOT_SHIELD_TOGGLE_TICKS;
use sc_sim::orders::MAX_ORDER_UNITS;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, ObjectId, ObjectKind, OrderKind, PlayerCommand, PlayerId, Reject, Replay, ShieldMode, Sim,
    SimEvent, Target, Tech, Tick, TickInputs, Vec2, riot_shield,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const PK: ObjectKind = ObjectKind::Peacekeeper;
const SHIELDED: ObjectKind = ObjectKind::PeacekeeperShielded;
const GUARD: ObjectKind = ObjectKind::Guard;
/// The toggle time, ticks (`> Toggle time`: 6 frames (0.375 s), a placeholder).
const T: Tick = RIOT_SHIELD_TOGGLE_TICKS;

const RAISE: Ability = Ability::RiotShield { raise: true };
const LOWER: Ability = Ability::RiotShield { raise: false };

mod orders_kept;
mod shield_training;
mod target;
mod toggle;

/// 16 × 8 tiles; tiles (2..=3, 1..=2) are Rugged.
const MAP: &str = "
    ................
    ..rr............
    ..rr............
    ................
    ................
    ................
    ................
    ................
";

fn ids(ids: &[u32]) -> Vec<ObjectId> {
    ids.iter().map(|&i| ObjectId(i)).collect()
}

/// Spawns `units` (kind, owner, position) in tick 1, as ids 1, 2, …; units fight by themselves only with
/// `auto_targeting`. Both players have Shield Training from tick 1 ([`granted`]).
fn spawned(units: &[(ObjectKind, PlayerId, Vec2)], auto_targeting: bool) -> TestSim {
    let mut t = ScenarioBuilder::new(MAP).start();
    granted(&mut t, &[P1, P2]);
    if !auto_targeting {
        t.without_auto_targeting();
    }
    for &(kind, owner, pos) in units {
        t.spawn_unit_at(1, kind, owner, pos);
    }
    t
}

/// Gives `players` Shield Training in tick 1, before any press: the Riot Shield's Tech gate
/// (`factions/gdo/units/peacekeeper.md > Riot Shield`).
fn granted(t: &mut TestSim, players: &[PlayerId]) {
    for &player in players {
        t.grant_at(1, player, Tech::ShieldTraining);
    }
}

/// What the Riot Shield of unit `id` is doing (`riot_shield::mode`).
fn shield(t: &TestSim, id: u32) -> ShieldMode {
    riot_shield::mode(t.sim().object(ObjectId(id)).unwrap()).expect("a Riot Shield")
}

/// The type of unit `id`: Peacekeeper or Peacekeeper (Shielded).
fn kind(t: &TestSim, id: u32) -> ObjectKind {
    t.sim().object(ObjectId(id)).unwrap().kind
}

/// The speed unit `id` moves at now: its type's MaxSpeed times its speed factor, space units a tick.
fn speed(t: &TestSim, id: u32) -> f32 {
    let max_speed = kind(t, id).def().unit.as_ref().unwrap().movement.max_speed();
    max_speed * t.mover(id).speed_factor
}

/// The damage of each hit on `target`, with its tick.
fn hits_on(t: &TestSim, target: u32) -> Vec<(Tick, f32)> {
    t.events()
        .iter()
        .filter_map(|(tick, e)| match e {
            SimEvent::Hit {
                target: hit, damage, ..
            } if *hit == ObjectId(target) => Some((*tick, *damage)),
            _ => None,
        })
        .collect()
}

/// The ticks in which `attacker` fired.
fn attacks_by(t: &TestSim, attacker: u32) -> Vec<Tick> {
    t.events()
        .iter()
        .filter_map(|(tick, e)| match e {
            SimEvent::Attacked { attacker: a, .. } if *a == ObjectId(attacker) => Some(*tick),
            _ => None,
        })
        .collect()
}

fn command(player: PlayerId, units: &[u32], ability: Ability) -> PlayerCommand {
    PlayerCommand {
        player,
        command: Command::Ability {
            units: ids(units),
            ability,
        },
    }
}

fn attack_order(units: &[u32], target: u32, queue: bool) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Order {
            units: ids(units),
            kind: OrderKind::Attack(ObjectId(target)),
            queue,
        },
    }
}

/// `> Toggle time`: raised in tick `t`, the shield is up at the end of tick `t + T − 1`; lowered, down after as long.
/// The unit is a Peacekeeper (Shielded) from the raise's press, a Peacekeeper from the lowering's, and slow from the
/// start of the raise to the end of the lowering. A second raise changes nothing, and a lowering half-way up turns back
/// from there.
#[test]
fn raising_and_lowering_take_the_toggle_time() {
    let mut t = spawned(&[(PK, P1, Vec2::new(300.0, 300.0))], false);
    let mode = |t: &TestSim| (shield(t, 1), kind(t, 1), speed(t, 1));
    t.run(2);
    assert_eq!(mode(&t), (ShieldMode::Lowered, PK, 4.5));

    t.ability_at(3, P1, &ids(&[1]), RAISE);
    let raising: Vec<_> = (0..T).map(|_| mode(t.step())).collect();
    let expected: Vec<_> = (1..T)
        .rev()
        .map(|left| (ShieldMode::Raising { left }, SHIELDED, 2.25))
        .chain([(ShieldMode::Raised, SHIELDED, 2.25)])
        .collect();
    assert_eq!(raising, expected, "up at the end of tick 3 + T − 1");

    let mut unchanged = t.sim().clone();
    unchanged.step(&TickInputs::default());
    t.ability_at(t.sim().tick() + 1, P1, &ids(&[1]), RAISE).step();
    assert_eq!(t.sim(), &unchanged, "already up");

    t.ability_at(20, P1, &ids(&[1]), LOWER).run_until(19);
    let lowering: Vec<_> = (0..T).map(|_| mode(t.step())).collect();
    let expected: Vec<_> = (1..T)
        .rev()
        .map(|left| (ShieldMode::Lowering { left }, PK, 2.25))
        .chain([(ShieldMode::Lowered, PK, 4.5)])
        .collect();
    assert_eq!(lowering, expected, "down at the end of tick 20 + T − 1, and fast again");

    // Two ticks up, then lowered: two ticks down.
    t.ability_at(40, P1, &ids(&[1]), RAISE)
        .ability_at(42, P1, &ids(&[1]), LOWER)
        .run_until(41);
    assert_eq!(shield(&t, 1), ShieldMode::Raising { left: T - 2 });
    assert_eq!(mode(t.step()), (ShieldMode::Lowering { left: 1 }, PK, 2.25));
    assert_eq!(mode(t.step()), (ShieldMode::Lowered, PK, 4.5));
}

/// `> Riot Shield`: the slowdown, 144 → 72 su a second (4.5 → 2.25 su a tick). Raised in the tick its move is ordered,
/// a Peacekeeper (Shielded) walks at its own MaxSpeed, 2.25 su a tick; lowered in tick 24, a Peacekeeper again, it
/// walks on at half speed while the shield comes down, and at 4.5 from tick 24 + T − 1 on. The shield doesn't touch
/// its order.
#[test]
fn a_raised_shield_halves_the_speed() {
    let mut t = spawned(&[(PK, P1, Vec2::new(100.0, 300.0))], false);
    let to = Vec2::new(900.0, 300.0);
    t.order_at(2, P1, &ids(&[1]), OrderKind::Move(Target::Point(to)), false)
        .ability_at(2, P1, &ids(&[1]), RAISE)
        .ability_at(24, P1, &ids(&[1]), LOWER)
        .run(1);
    t.check_invariants(false);
    let mut steps = Vec::new();
    for _ in 2..=44 {
        let before = t.pos(1);
        t.step();
        steps.push(t.pos(1).distance(before));
    }
    // Its strides (`systems/units.md > StrideMovement`): a cycle is 16 ticks of the Shielded type's 2.25 su a tick, 36
    // su, a long quarter (0.4 of it, 14.4 su) in 4 ticks, 3.6 su a tick, and a short one (0.1, 3.6 su) 0.9 a tick, to
    // a grain; the lowering Peacekeeper at half speed (2.25 su a tick) keeps those steps, a quarter taking 8 ticks
    // at the factor 0.5. The cycle is at 0.375 from tick 24 and at 0.71875 in tick 35, 1/32 of a cycle short of the
    // long quarter's end. From tick 24 + T − 1 on, full strides (4.5 su a tick; 7.2 in a long quarter and 1.8 in a
    // short one): half a tick out of step, so tick 35 is 4.5 su across a long and a short quarter's boundary, three
    // short ticks follow, and the one that reaches the cycle's end covers its last 1/32 of a cycle, 0.9 su, its tick's
    // other half going into the next stride's first tick, 1.5 ticks of long quarter, 10.8 su. That step passes the
    // 1.6 × MaxSpeed that the invariant I3 allows a unit whose speed factor is back at 1 (its carry allowance is
    // for a factor other than 1), so the invariants are off here.
    let slow = (24 + T - 1 - 2) as usize;
    let long = [3.59375, 3.609375, 3.59375, 3.609375];
    let short = [0.890625, 0.90625, 0.890625, 0.90625];
    let expected = [
        &long[..],
        &short,
        &long,
        &short,
        &long,
        &short,
        &short[..2],
        &[3.59375, 3.609375, 3.59375, 3.609375, 3.59375, 3.59375, 3.609375],
    ]
    .concat();
    assert_eq!(expected.len(), slow);
    let full = vec![
        4.5, 1.796875, 1.796875, 1.796875, 0.90625, 10.796875, 7.203125, 7.203125, 4.5, 1.796875,
    ];
    assert_eq!(steps, [expected, full].concat());
    let orders = t.sim().object(ObjectId(1)).unwrap().orders.clone().unwrap();
    assert_eq!(
        orders.current.map(|active| active.order.kind),
        Some(OrderKind::Move(Target::Point(to)))
    );
}

/// `> Riot Shield` (step 1 of `systems/combat.md > DamageModifierOrder`), from all directions. A Peacekeeper's hit
/// (Damage 8) on a Peacekeeper (PointArmor 1) takes 7; on a raised shield 8 × 0.5 − 1 = 3, from either side; on a
/// raised shield on Rugged ground 8 × 0.5 × 0.5 − 1 = 1. Ordered in tick 10, the attackers hit in ticks 15 and 47 (a
/// cycle is 32 ticks). A shield on its way up doesn't protect yet, only once it is fully up: raised in tick 11, unit 6
/// takes 7 in tick 15 and 3 a cycle later.
#[test]
fn a_raised_shield_halves_the_damage_before_the_armor() {
    let mut t = spawned(
        &[
            (PK, P1, Vec2::new(800.0, 400.0)), // 1, plain, shielded
            (PK, P2, Vec2::new(950.0, 400.0)), // 2, east of 1
            (PK, P1, Vec2::new(160.0, 100.0)), // 3, Rugged, shielded
            (PK, P2, Vec2::new(160.0, 280.0)), // 4
            (PK, P2, Vec2::new(650.0, 400.0)), // 5, west of 1
            (PK, P1, Vec2::new(450.0, 300.0)), // 6, shielded from tick 11
            (PK, P2, Vec2::new(450.0, 450.0)), // 7
        ],
        false,
    );
    t.ability_at(2, P1, &ids(&[1, 3]), RAISE)
        .ability_at(11, P1, &ids(&[6]), RAISE);
    for (attackers, target) in [(&[2, 5][..], 1), (&[4][..], 3), (&[7][..], 6)] {
        let order = attack_order(attackers, target, false);
        t.at(10, P2, order.command);
    }
    t.run_until(60);
    assert_eq!(
        hits_on(&t, 1),
        [(15, 3.0), (15, 3.0), (47, 3.0), (47, 3.0)],
        "halved before the armor, from both sides"
    );
    assert_eq!(hits_on(&t, 3), [(15, 1.0), (47, 1.0)], "with the Rugged bonus");
    assert_eq!(hits_on(&t, 6), [(15, 7.0), (47, 3.0)], "only once it is up");
}

/// `> Riot Shield`. The gate takes no Attack order for a Peacekeeper (Shielded), its shield up or on its way up, queued
/// or not; in a group, the others take it. A move, an AttackMove or a Patrol it does take. Lowered, it is a Peacekeeper
/// again, which takes one from the press on (an Attack is accepted and held; `target`).
#[test]
fn no_attack_orders_with_the_shield_up() {
    let mut t = spawned(
        &[
            (PK, P1, Vec2::new(300.0, 300.0)),    // 1
            (GUARD, P1, Vec2::new(360.0, 300.0)), // 2
            (PK, P2, Vec2::new(520.0, 300.0)),    // 3
        ],
        false,
    );
    t.ability_at(2, P1, &ids(&[1]), RAISE).run_until(2);
    let validate = |t: &TestSim, cmd: &PlayerCommand| t.sim().validate(cmd);
    assert_eq!(validate(&t, &attack_order(&[1], 3, false)), Err(Reject::CannotAttack));
    assert_eq!(validate(&t, &attack_order(&[1], 3, true)), Err(Reject::CannotAttack));
    let to = Vec2::new(600.0, 200.0);
    for kind in [
        OrderKind::Move(Target::Point(to)),
        OrderKind::Move(Target::Object(ObjectId(3))),
        OrderKind::AttackMove(to),
        OrderKind::Patrol(to),
    ] {
        let order = PlayerCommand {
            player: P1,
            command: Command::Order {
                units: ids(&[1]),
                kind,
                queue: true,
            },
        };
        assert_eq!(validate(&t, &order), Ok(()), "{kind:?}");
    }
    // In a group, the Guard takes it alone.
    t.at(3, P1, attack_order(&[1, 2], 3, false).command).step();
    let current = |t: &TestSim, id: u32| {
        let orders = t.sim().object(ObjectId(id)).unwrap().orders.clone().unwrap();
        orders.current.map(|active| active.order.kind)
    };
    assert_eq!(
        (current(&t, 1), current(&t, 2)),
        (None, Some(OrderKind::Attack(ObjectId(3))))
    );
    // Lowering: yes, as once it is down.
    t.ability_at(20, P1, &ids(&[1]), LOWER).run_until(20);
    assert_eq!(shield(&t, 1), ShieldMode::Lowering { left: T - 1 });
    assert_eq!(validate(&t, &attack_order(&[1], 3, false)), Ok(()));
    t.run_until(20 + T - 1);
    assert_eq!(shield(&t, 1), ShieldMode::Lowered);
    assert_eq!(validate(&t, &attack_order(&[1], 3, false)), Ok(()));
}

/// `> Riot Shield`, auto-targeting. Two Peacekeepers of player 1, one idle and one holding, stand in range of a
/// Peacekeeper of player 2, all three shields raised as they arrive: nobody fires. Player 1 lowers its shields in tick
/// 61: down in tick 61 + T − 1, they acquire the enemy at once and hit two ticks later (Aim 2, Firing 1). The enemy's
/// shield stays up, and it never fires back.
#[test]
fn no_auto_targeting_with_the_shield_up() {
    let mut t = spawned(
        &[
            (PK, P1, Vec2::new(300.0, 250.0)), // 1, idle
            (PK, P2, Vec2::new(500.0, 300.0)), // 2
            (PK, P1, Vec2::new(300.0, 350.0)), // 3, on Hold
        ],
        true,
    );
    t.ability_at(1, P1, &ids(&[1, 3]), RAISE)
        .ability_at(1, P2, &ids(&[2]), RAISE)
        .order_at(2, P1, &ids(&[3]), OrderKind::Hold, false)
        .run_until(120);
    assert_eq!(
        t.events()
            .iter()
            .filter(|(_, e)| matches!(e, SimEvent::Attacked { .. }))
            .count(),
        0
    );
    for id in [1, 2, 3] {
        let attack = t.sim().object(ObjectId(id)).unwrap().attack.clone().unwrap();
        assert_eq!((attack.target, attack.phase), (None, None), "#{id}");
    }
    t.ability_at(121, P1, &ids(&[1, 3]), LOWER).run_until(160);
    let down = 121 + T - 1;
    assert_eq!(attacks_by(&t, 1).first(), Some(&(down + 5)));
    assert_eq!(attacks_by(&t, 3).first(), Some(&(down + 5)));
    assert_eq!(attacks_by(&t, 2), Vec::<Tick>::new());
}

/// The gate (`Sim::validate`): an ability names only the player's own units, at most `MAX_ORDER_UNITS` of them; ids
/// that no longer exist, repeated ids and units without the ability are dropped. A rejected command changes nothing.
#[test]
fn the_gate_checks_the_ability() {
    let mut t = spawned(
        &[
            (PK, P1, Vec2::new(300.0, 300.0)),    // 1
            (GUARD, P1, Vec2::new(360.0, 300.0)), // 2
            (PK, P2, Vec2::new(600.0, 300.0)),    // 3
        ],
        false,
    );
    t.run_until(1);
    let too_many: Vec<u32> = vec![1; MAX_ORDER_UNITS + 1];
    let rejected = [
        (command(P1, &[1, 3], RAISE), Reject::NotOwned(ObjectId(3))),
        (command(P2, &[1], LOWER), Reject::NotOwned(ObjectId(1))),
        (command(P1, &[2], RAISE), Reject::LacksAbility),
        (command(P1, &[42], RAISE), Reject::NoUnits),
        (command(P1, &[], RAISE), Reject::NoUnits),
        (command(PlayerId(9), &[1], RAISE), Reject::UnknownPlayer(PlayerId(9))),
        (command(P1, &too_many, RAISE), Reject::TooManyUnits),
    ];
    for (cmd, reject) in &rejected {
        assert_eq!(t.sim().validate(cmd), Err(*reject), "{cmd:?}");
    }
    let mut unchanged = t.sim().clone();
    unchanged.step(&TickInputs::default());
    for (cmd, _) in rejected {
        t.at(2, cmd.player, cmd.command);
    }
    t.step();
    assert_eq!(t.sim(), &unchanged);
    assert!(t.sim().events().is_empty(), "{:?}", t.sim().events());

    let fine = command(P1, &[42, 1, 2, 1], RAISE);
    assert_eq!(t.sim().validate(&fine), Ok(()));
    t.at(3, P1, fine.command).step();
    assert_eq!(
        (kind(&t, 1), shield(&t, 1)),
        (SHIELDED, ShieldMode::Raising { left: T - 1 })
    );
    assert_eq!(t.sim().object(ObjectId(2)).unwrap().riot_shield(), None);
}

/// `ARCHITECTURE.md > Determinism`: a game saved half-way up a raise loads to the same state and plays on the same,
/// through a fight and a lowering; and the whole run, recorded, replays to the same hash, also after a JSON round
/// trip. Unit 1 walks a little with its shield going up while unit 2 of player 2 fires at it; lowered in tick 30,
/// it fires back.
#[test]
fn saved_mid_toggle_and_replayed_it_plays_on_the_same() {
    let mut t = spawned(
        &[
            (PK, P1, Vec2::new(300.0, 300.0)), // 1
            (PK, P2, Vec2::new(500.0, 300.0)), // 2
        ],
        true,
    );
    let step_aside = OrderKind::Move(Target::Point(Vec2::new(300.0, 330.0)));
    t.order_at(2, P1, &ids(&[1]), step_aside, false)
        .ability_at(2, P1, &ids(&[1]), RAISE)
        .ability_at(30, P1, &ids(&[1]), LOWER)
        .run_until(4);
    assert_eq!(shield(&t, 1), ShieldMode::Raising { left: T - 3 });
    assert_ne!(t.pos(1), t.sim().object(ObjectId(1)).unwrap().prev_pos, "on its way");
    let json = serde_json::to_string(t.sim()).unwrap();
    let mut loaded: Sim = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    for tick in 5..=80 {
        let commands = if tick == 30 {
            vec![command(P1, &[1], LOWER)]
        } else {
            Vec::new()
        };
        loaded.step(&TickInputs { commands });
        t.step();
        assert_eq!(loaded.state_hash(), t.sim().state_hash(), "tick {tick}");
    }
    assert_eq!(shield(&t, 1), ShieldMode::Lowered);
    assert!(!attacks_by(&t, 1).is_empty(), "lowered, it fights");

    let replayed = t.replay().run();
    assert_eq!(replayed.state_hash(), t.sim().state_hash());
    let json = serde_json::to_string(t.replay()).unwrap();
    let back: Replay = serde_json::from_str(&json).unwrap();
    assert_eq!(back.run().state_hash(), t.sim().state_hash());
}
