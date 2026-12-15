//! The teleport to the anchor (`Ability::PhaseShift`, `Sim::phase_shift`), on the game of `super`: where it arrives,
//! when it may, the orders it keeps and the Disable it leaves behind.

use super::*;
use crate::disable::DisableEnd;
use crate::elevation::Elevation;
use crate::testing::invariants::Invariants;
use crate::units::TilePos;

fn shift() -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![CASTER],
            ability: Ability::PhaseShift,
        },
    }
}

fn shifts(events: &[SimEvent]) -> Vec<(ObjectId, Vec2, Vec2)> {
    (events.iter())
        .filter_map(|e| match *e {
            SimEvent::PhaseShifted { unit, from, to } => Some((unit, from, to)),
            _ => None,
        })
        .collect()
}

fn pos(sim: &Sim) -> Vec2 {
    sim.object(CASTER).unwrap().pos
}

/// Whether the caster fits at `at`, as the gate judges a debug move there.
fn fits(sim: &Sim, at: Vec2) -> bool {
    let to = PlayerCommand {
        player: P1,
        command: Command::Debug(DebugCommand::SetPosition { id: CASTER, pos: at }),
    };
    sim.validate(&to).is_ok()
}

/// Steps on until the tick before `tick`, so that the next step is `tick`'s.
fn until_before(sim: &mut Sim, tick: u32) {
    while sim.tick() + 1 < tick {
        step(sim, Vec::new());
    }
}

/// Launched toward a point 320 SU east, shifted 5 ticks in: the caster stands a quarter of the way, where the anchor
/// was in that tick, which is gone, with its event, the cooldown still running and no fizzle after.
#[test]
fn a_shift_mid_flight_lands_where_the_anchor_is_and_ends_it() {
    let (_defs, mut sim) = game();
    let point = FROM + Vec2::new(320.0, 0.0);
    step(&mut sim, vec![press(point)]);
    for _ in 0..4 {
        step(&mut sim, Vec::new());
    }
    let events = step(&mut sim, vec![shift()]);
    let there = FROM + Vec2::new(80.0, 0.0);
    assert!(near(pos(&sim), there), "a quarter of the way: {}", pos(&sim));
    assert_eq!(sim.object(CASTER).unwrap().prev_pos, pos(&sim), "no slide drawn");
    assert_eq!(shifts(&events), vec![(CASTER, FROM, pos(&sim))], "its event, once");
    assert_eq!(sim.anchor_of(CASTER), None, "the anchor gone");
    let o = sim.object(CASTER).unwrap();
    assert_eq!(crate::ability_cooldown::ready(o, KEY), Err(Reject::CoolingDown));
    assert_eq!(refused(&sim, &shift()), Some(Reject::NoAnchor));
    for _ in 0..30 {
        let events = step(&mut sim, Vec::new());
        assert_eq!(fizzles(&events), Vec::new());
        assert_eq!(shifts(&events), Vec::new());
    }
}

/// High ground east of x = 704 behind a column of cliff tiles (corner heights 0 then 2): the anchor flown over it, the caster
/// shifts onto it, where the anchor is.
#[test]
fn a_shift_lands_on_high_ground_past_a_cliff() {
    let tiles = format!("{}c{}\n", ".".repeat(10), ".".repeat(49)).repeat(22);
    let corners = format!("{}{}\n", "0".repeat(11), "2".repeat(50)).repeat(23);
    let map = format!("{tiles}\n{corners}");
    let (_defs, mut sim) = game_on(&map, vec![SpellDef::Anchor(anchor(SPEED, COOLDOWN))], |builder| builder);
    step(&mut sim, vec![press(FROM + Vec2::new(700.0, 0.0))]);
    for _ in 0..29 {
        step(&mut sim, Vec::new());
    }
    let at = sim.anchor_of(CASTER).unwrap().1.at(sim.tick() + 1);
    assert!(at.x > 704.0, "over the high ground: {at}");
    step(&mut sim, vec![shift()]);
    assert!(near(pos(&sim), at), "{} at {at}", pos(&sim));
    assert_eq!(
        Elevation::ground(sim.map(), pos(&sim)),
        Elevation::ground(sim.map(), at)
    );
    assert_ne!(
        Elevation::ground(sim.map(), pos(&sim)),
        Elevation::ground(sim.map(), FROM)
    );
}

/// The anchor ends over a 2 × 2 building, or over water: the caster arrives at the nearest spot where it fits.
#[test]
fn over_a_building_or_water_it_arrives_at_the_nearest_spot_where_it_fits() {
    let station = |builder: ScenarioBuilder| {
        builder.spawn(
            ObjectKind::SupplyDeliveryStation,
            None,
            SpawnAt::Tile(TilePos::new(10, 10)),
        )
    };
    let water_row = |y: usize| match y {
        9..13 => format!("{}{}{}\n", ".".repeat(10), "~".repeat(4), ".".repeat(46)),
        _ => format!("{}\n", ".".repeat(60)),
    };
    let water: String = (0..22).map(water_row).collect();
    let spells = || vec![SpellDef::Anchor(anchor(SPEED, COOLDOWN))];
    // The station's edge 64 SU off the end, the pond's shore 128 SU off: within a tile beyond either.
    arrives_beside(game_on(&open_map(), spells(), station), Vec2::new(704.0, 704.0), 128.0);
    arrives_beside(
        game_on(&water, spells(), |builder| builder),
        Vec2::new(768.0, 704.0),
        192.0,
    );
}

/// In `game`, the caster launches its anchor to `end`, where it can't stand, and shifts in the anchor's last tick: it
/// arrives at the nearest spot where it fits, within `within` SU of `end`.
fn arrives_beside((_defs, mut sim): (Vec<TestDef>, Sim), end: Vec2, within: f32) {
    assert_eq!(refused(&sim, &press(end)), None);
    step(&mut sim, vec![press(end)]);
    let (_, flying) = sim.anchor_of(CASTER).unwrap();
    assert_eq!(flying.to, end);
    until_before(&mut sim, flying.lands_at);
    assert!(!fits(&sim, end), "nowhere to stand at {end}");
    let events = step(&mut sim, vec![shift()]);
    let at = pos(&sim);
    assert_eq!(shifts(&events), vec![(CASTER, FROM, at)]);
    assert!(fits(&sim, at), "free: {at}");
    assert!(at.distance(end) <= within, "the nearest: {at} from {end}");
}

/// A shift in the commands phase of the anchor's last tick finds it; a tick later it has fizzled: refused. Refused
/// with none launched.
#[test]
fn a_shift_works_through_the_anchor_s_last_tick_only() {
    let point = FROM + Vec2::new(320.0, 0.0);
    let (_defs, mut sim) = game();
    assert_eq!(refused(&sim, &shift()), Some(Reject::NoAnchor), "none launched");
    step(&mut sim, vec![press(point)]);
    let lands_at = sim.anchor_of(CASTER).unwrap().1.lands_at;
    until_before(&mut sim, lands_at);
    assert_eq!(refused(&sim, &shift()), None);
    let events = step(&mut sim, vec![shift()]);
    assert_eq!(sim.tick(), lands_at);
    assert!(near(pos(&sim), point), "at its end");
    assert_eq!(shifts(&events).len(), 1);
    assert_eq!(fizzles(&events), Vec::new(), "used, not fizzled");

    let (_defs, mut sim) = game();
    step(&mut sim, vec![press(point)]);
    until_before(&mut sim, lands_at);
    assert_eq!(
        fizzles(&step(&mut sim, Vec::new())).len(),
        1,
        "fizzled in tick {lands_at}"
    );
    assert_eq!(refused(&sim, &shift()), Some(Reject::NoAnchor));
    let events = step(&mut sim, vec![shift()]);
    assert_eq!(shifts(&events), Vec::new());
    assert_eq!(pos(&sim), FROM);
}

/// With its anchor flying, a caster in stasis, disabled or in a Transport's delay can't shift.
#[test]
fn a_shift_is_refused_while_the_caster_cant_act() {
    let refused_with = |change: fn(&mut crate::object::Object, u32)| {
        let (_defs, mut sim) = game();
        step(&mut sim, vec![press(FROM + Vec2::new(320.0, 0.0))]);
        let until = sim.tick() + 50;
        change(sim.object_mut(CASTER).unwrap(), until);
        refused(&sim, &shift())
    };
    assert_eq!(refused_with(|o, until| o.stasis = Some(until)), Some(Reject::InStasis));
    assert_eq!(
        refused_with(|o, until| o.disabled = Some(crate::disable::Tether { caster: ENEMY, until }.into())),
        Some(Reject::Disabled)
    );
    assert_eq!(
        refused_with(|o, arrives| {
            o.transport = Some(crate::transport::Transport {
                caster: HORNET,
                arrives,
            })
        }),
        Some(Reject::LacksAbility)
    );
    assert_eq!(refused_with(|_, _| {}), None);
}

/// Transported mid-flight, the caster shifts after it arrives, while the anchor still flies: back onto the anchor's
/// line.
#[test]
fn a_transported_caster_shifts_after_it_arrives() {
    let (_defs, mut sim) = game_with(anchor(4.0, COOLDOWN));
    step(&mut sim, vec![press(FROM + Vec2::new(0.0, 400.0))]);
    let (_, flying) = sim.anchor_of(CASTER).unwrap();
    let transport = PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![HORNET],
            ability: Ability::CastOn {
                spell: OnUnitEffect::Transport,
                target: CASTER,
            },
        },
    };
    step(&mut sim, vec![transport]);
    for _ in 0..DELAY + 2 {
        step(&mut sim, Vec::new());
    }
    assert!(pos(&sim).distance(FROM) > 1000.0, "brought far off");
    let at = flying.at(sim.tick() + 1);
    let events = step(&mut sim, vec![shift()]);
    assert_eq!(shifts(&events).len(), 1);
    assert!(near(pos(&sim), at), "{} at {at}", pos(&sim));
}

/// An attack-move under way goes on from where the caster arrives: its orders and its goal kept, it walks on toward
/// the goal from there; the movement invariants hold over the shift's tick.
#[test]
fn an_attack_move_goes_on_from_where_the_caster_arrives() {
    let (_defs, mut sim) = game();
    let remove = PlayerCommand {
        player: P1,
        command: Command::Debug(DebugCommand::Remove { id: ENEMY }),
    };
    step(&mut sim, vec![remove]);
    let goal = Vec2::new(1500.0, 300.0);
    let order = PlayerCommand {
        player: P1,
        command: Command::Order {
            units: vec![CASTER],
            kind: OrderKind::AttackMove(goal),
            queue: false,
        },
    };
    step(&mut sim, vec![order]);
    let north = pos(&sim) + Vec2::new(0.0, -400.0);
    step(&mut sim, vec![press(north)]);
    for _ in 0..10 {
        step(&mut sim, Vec::new());
    }
    let (orders, aim) = {
        let o = sim.object(CASTER).unwrap();
        (o.orders.clone(), o.mover.as_ref().unwrap().goal)
    };
    let mut invariants = Invariants::new(&sim);
    let inputs = TickInputs {
        commands: vec![shift()],
    };
    sim.step(&inputs);
    invariants
        .check(&sim, &inputs)
        .expect("the invariants hold over a shift");
    assert_eq!(shifts(sim.events()).len(), 1);
    let arrived = pos(&sim);
    let o = sim.object(CASTER).unwrap();
    assert_eq!(o.orders, orders, "its orders kept");
    assert_eq!(o.mover.as_ref().unwrap().goal, aim, "its goal kept");
    let quiet = TickInputs { commands: Vec::new() };
    for _ in 0..10 {
        sim.step(&quiet);
        invariants.check(&sim, &quiet).expect("and after it");
    }
    assert!(
        pos(&sim).distance(goal) < arrived.distance(goal) - 20.0,
        "walking on toward {goal} from {arrived}: {}",
        pos(&sim)
    );
}

/// A caster that disabled an enemy shifts past the Disable's leash: the Disable ends in that tick, for its leash.
#[test]
fn a_shift_past_the_leash_ends_the_caster_s_disable() {
    let disable = SpellDef::OnUnit(OnUnitDef {
        effect: OnUnitEffect::Disable,
        cost: CastCost::Free,
        range: Some(8.0),
        targets: CastTargets::Enemy,
        time: 400,
        amount: 0.0,
        cooldown: 0,
        bases: &[],
        gate: None,
        leash: Some(10.0),
        queueable: false,
    });
    let spells = vec![SpellDef::Anchor(anchor(SPEED, COOLDOWN)), disable];
    let (_defs, mut sim) = game_on(&open_map(), spells, |builder| builder);
    let until = sim.tick() + 400;
    sim.object_mut(ENEMY).unwrap().disabled = Some(crate::disable::Tether { caster: CASTER, until }.into());
    step(&mut sim, vec![press(FROM + Vec2::new(0.0, -600.0))]);
    let lands_at = sim.anchor_of(CASTER).unwrap().1.lands_at;
    until_before(&mut sim, lands_at);
    assert!(
        crate::disabled::holds(sim.object(ENEMY).unwrap()),
        "held within the leash"
    );
    let events = step(&mut sim, vec![shift()]);
    assert_eq!(shifts(&events).len(), 1);
    assert!(events.contains(&SimEvent::DisableEnded {
        unit: ENEMY,
        why: DisableEnd::Leash,
    }));
    assert!(!crate::disabled::holds(sim.object(ENEMY).unwrap()));
}
