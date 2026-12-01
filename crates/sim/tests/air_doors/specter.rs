//! The Specter (`factions/syndicate/units/specter.md`): its bomb's fixed fall (`systems/combat.md > DoublyDisjointed`),
//! its rearming in the network through a Tier 3 Tunnel's air doors
//! (`systems/mechanics/aircraft_landing.md > Network base`, `systems/mechanics/aircraft_landing.md > Vertical`), and
//! the Aerospace Assembly's W (`factions/syndicate/structures/aerospace_assembly.md`).

use super::*;

const SPECTER: ObjectKind = ObjectKind::Specter;
const SPECTER_PRICE: u32 = 200;
const SPECTER_FRAMES: Tick = 400;
/// Its bomb's fall, its time at an air door and its rearming, ticks.
const FALL: Tick = 24;
const AT_DOOR: u32 = 24;
const REARM: Tick = 160;
/// Player 1's Vault and Chemical Plant, in [`base`]'s Tunnel's Tier 3 area, clear of [`hangar_scenario`]'s buildings.
const VAULT_AT: TilePos = TilePos::new(16, 11);
const PLANT_AT: TilePos = TilePos::new(8, 11);
/// In [`bomb_run`]: player 1's Vault, Specter and player 2's Guard.
const VAULT: ObjectId = ObjectId(2);
const BOMBER: ObjectId = ObjectId(3);
const TARGET: ObjectId = ObjectId(4);
const GUARD_AT: Vec2 = Vec2::new(850.0, 300.0);

fn ammo(o: &Object) -> u32 {
    o.aircraft.expect("ammo").ammo
}

/// [`base`] at Tier 3 with player 1's Vault ([`VAULT`]); player 1's Specter ([`BOMBER`]) spawned at (500, 300) and
/// player 2's Guard ([`TARGET`]) at `guard`, in tick 2, which has run.
fn bomb_run(guard: Vec2) -> TestSim {
    bomb_run_at(3, guard)
}

/// [`bomb_run`] with the Tunnel at `tier`.
fn bomb_run_at(tier: u8, guard: Vec2) -> TestSim {
    bomb_run_on(tier, GUARD, SpawnAt::Point(guard))
}

/// [`bomb_run_at`] with player 2's `kind` at `at` in the Guard's place, as [`TARGET`].
fn bomb_run_on(tier: u8, kind: ObjectKind, at: SpawnAt) -> TestSim {
    let mut t = started(base().spawn(ObjectKind::Vault, Some(P1), SpawnAt::Tile(VAULT_AT)), tier);
    t.spawn_unit_at(2, SPECTER, P1, Vec2::new(500.0, 300.0));
    t.debug_at(
        2,
        DebugCommand::Spawn {
            kind,
            owner: Some(P2),
            at,
            orientation: Default::default(),
        },
    );
    run_checked(&mut t, 2);
    assert_eq!(
        [VAULT, BOMBER, TARGET].map(|id| object(&t, id).kind),
        [ObjectKind::Vault, SPECTER, kind]
    );
    assert_eq!(ammo(object(&t, BOMBER)), 1, "armed as it comes into the game");
    t
}

/// `shooter`'s launches so far: their ticks, where they leave from and land, and their landing ticks.
fn launches(t: &TestSim, shooter: ObjectId) -> Vec<(Tick, Vec2, Vec2, Tick)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::ProjectileLaunched {
                shooter: by,
                from,
                to,
                lands_at,
                ..
            } if by == shooter => Some((*tick, from, to, lands_at)),
            _ => None,
        })
        .collect()
}

/// The blasts so far: their ticks and centres.
fn blasts(t: &TestSim) -> Vec<(Tick, Vec2)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Blast { at, .. } => Some((*tick, at)),
            _ => None,
        })
        .collect()
}

/// [`BOMBER`], ordered in tick 3 to `kind`, flies at its target and drops its bomb: the launch, which has run.
fn drop_on(t: &mut TestSim, kind: OrderKind) -> (Tick, Vec2, Vec2, Tick) {
    t.at(3, P1, order(&[BOMBER], kind));
    while launches(t, BOMBER).is_empty() {
        assert!(t.sim().tick() < 800, "it drops its bomb");
        step_checked(t);
    }
    let [launch] = launches(t, BOMBER)[..] else {
        panic!("one bomb: {:?}", launches(t, BOMBER));
    };
    launch
}

/// Ordered to attack a Guard, the Specter flies over it and drops its one bomb, from within its Range of 1 grid
/// unit; the bomb lands 24 ticks after its release on the point locked, and hits the Guard there then, not before.
/// The Specter has no ammo left.
#[test]
fn its_bomb_lands_24_ticks_after_its_release() {
    let mut t = bomb_run(GUARD_AT);
    let (tick, from, to, lands_at) = drop_on(&mut t, OrderKind::Attack(TARGET));
    assert_eq!(lands_at, tick + FALL, "a fixed fall");
    assert!(from.distance(to) <= 2.0 * 64.0, "from nearly over it: {from} to {to}");
    assert!(to.distance(GUARD_AT) < 1.0, "locked on the Guard: {to}");
    assert_eq!(ammo(object(&t, BOMBER)), 0);
    run_checked(&mut t, lands_at - 1);
    assert!(hits_on(&t, TARGET).is_empty(), "not before its fall ends");
    run_checked(&mut t, lands_at);
    assert_eq!(blasts(&t), [(lands_at, to)]);
    let hits = hits_on(&t, TARGET);
    assert!(
        hits.len() == 1 && hits[0].0 == lands_at && hits[0].1 == BOMBER,
        "{hits:?}"
    );
}

/// A Guard that leaves the 80 su circle during the fall is missed: the bomb still lands on the locked point.
#[test]
fn a_target_that_leaves_the_circle_in_time_is_missed() {
    let mut t = bomb_run(GUARD_AT);
    let (tick, _, to, lands_at) = drop_on(&mut t, OrderKind::Attack(TARGET));
    let away = to + Vec2::new(0.0, 200.0);
    t.debug_at(tick + 1, DebugCommand::SetPosition { id: TARGET, pos: away });
    run_checked(&mut t, lands_at);
    assert_eq!(object(&t, TARGET).pos, away, "it left");
    assert_eq!(blasts(&t), [(lands_at, to)], "on the locked point");
    assert!(hits_on(&t, TARGET).is_empty(), "{:?}", hits_on(&t, TARGET));
}

/// Attack Ground: ordered at the Guard's point, it drops its bomb there, which lands 24 ticks later and hits the Guard
/// standing on it.
#[test]
fn it_bombs_the_ground() {
    let mut t = bomb_run(GUARD_AT);
    let (tick, _, to, lands_at) = drop_on(&mut t, OrderKind::AttackGround(GUARD_AT));
    assert_eq!((to, lands_at), (GUARD_AT, tick + FALL));
    run_checked(&mut t, lands_at);
    assert_eq!(hits_on(&t, TARGET).len(), 1);
}

/// Player 2's `kind`, spawned at `at` in [`bomb_run_on`] and bombed once: the bomb's damage, which it lives through.
fn bombed(kind: ObjectKind, at: SpawnAt) -> f32 {
    let mut t = bomb_run_on(3, kind, at);
    let (.., lands_at) = drop_on(&mut t, OrderKind::Attack(TARGET));
    run_checked(&mut t, lands_at + 1);
    let [(_, BOMBER, damage)] = hits_on(&t, TARGET)[..] else {
        panic!("{kind:?}, one hit: {:?}", hits_on(&t, TARGET));
    };
    let max = object(&t, TARGET).def().max_hp.expect("a target with HP");
    assert_eq!(object(&t, TARGET).hp, Some(max - damage), "{kind:?} lives");
    damage
}

/// One bomb takes about 10 HP off a lone Militant, which lives (`systems/combat.md > AoEDamage`,
/// `factions/syndicate/units/specter.md`).
#[test]
fn a_lone_militant_lives_through_its_bomb_about_10_hp_down() {
    let damage = bombed(ObjectKind::Militant, SpawnAt::Point(GUARD_AT));
    assert!((8.0..=14.0).contains(&damage), "about 10: {damage}");
}

/// One bomb takes far more off a 3 × 3 surface building under its circle, a Factory, than off a lone Militant
/// (`systems/combat.md > AoEDamage`, `factions/syndicate/units/specter.md`).
#[test]
fn a_building_under_its_circle_takes_far_more() {
    let damage = bombed(ObjectKind::Factory, SpawnAt::Tile(TilePos::new(12, 3)));
    assert!(damage > 100.0, "far more than a Militant's 10: {damage}");
}

/// Out of ammo after its bomb, it flies to its own Tier 3 Tunnel, holds still over the air entry door for its
/// 24-tick descent, an air unit on the map meanwhile, and goes in; there the Vault rearms it in 160 ticks. Ejected, it
/// comes out of the air exit door armed, rising for 24 ticks.
#[test]
fn out_of_ammo_it_lands_in_its_tier_3_tunnel_rearms_and_comes_out_armed() {
    let mut t = bomb_run(GUARD_AT);
    drop_on(&mut t, OrderKind::Attack(TARGET));
    let mut held = Vec::new();
    while entries(&t, T1).is_empty() {
        assert!(t.sim().tick() < 2000, "it goes home");
        step_checked(&mut t);
        if let Some(o) = t.sim().object(BOMBER).filter(|o| network::door_lift(o).is_some()) {
            held.push(o.pos);
        }
    }
    let [(went_in, BOMBER)] = entries(&t, T1)[..] else {
        panic!("{:?}", entries(&t, T1));
    };
    assert_eq!(held.len() as u32, AT_DOOR, "its descent's ticks on the map");
    assert!(
        held.iter().all(|&p| p == held[0] && network::over_door(AIR_ENTRY, p)),
        "still over the door: {held:?}"
    );
    let inside_ammo = |t: &TestSim| ammo(&t.sim().held_unit(BOMBER).expect("inside").object);
    assert_eq!(inside_ammo(&t), 0);
    while inside_ammo(&t) == 0 {
        assert!(t.sim().tick() < went_in + 400, "rearmed");
        step_checked(&mut t);
    }
    assert_eq!(
        t.sim().tick() - went_in + 1,
        REARM,
        "rearmed in 160 ticks from the tick it went in"
    );
    let out = t.sim().tick() + 1;
    t.at(out, P1, eject(T1, SPECTER));
    run_checked(&mut t, out);
    assert_eq!(exits(&t, T1), [(out, BOMBER)]);
    assert_eq!(ammo(object(&t, BOMBER)), 1, "armed");
    assert_eq!(object(&t, BOMBER).pos, AIR_EXIT, "over the air exit door");
    let mut rose = 0;
    while rising(&t, BOMBER).is_some() {
        assert!(rose <= AT_DOOR, "it rises for its time at the door");
        rose += 1;
        step_checked(&mut t);
    }
    assert_eq!(rose, AT_DOOR, "its rise's ticks");
}

/// An air target at the doors: player 2's Phantom, ordered to attack the Specter as its descent into the air entry
/// door begins, hits it during the descent; ordered again as it comes out of the exit door, it hits it during the rise.
#[test]
fn a_phantom_hits_it_while_it_lands_and_lifts_off() {
    let mut t = started(base(), 3);
    t.spawn_unit_at(2, SPECTER, P1, Vec2::new(500.0, 500.0));
    t.spawn_unit_at(2, PHANTOM, P2, Vec2::new(896.0, 500.0));
    run_checked(&mut t, 2);
    let (specter, phantom) = (id(2), id(3));
    t.at(3, P1, order(&[specter], OrderKind::Enter(T1)));
    while lift(&t, specter).is_none() {
        assert!(t.sim().tick() < 1000, "it reaches the door");
        step_checked(&mut t);
    }
    let down = t.sim().tick();
    t.at(down + 1, P2, order(&[phantom], OrderKind::Attack(specter)));
    while entries(&t, T1).is_empty() {
        assert!(t.sim().tick() < down + 100, "it goes in");
        step_checked(&mut t);
    }
    let went_in = entries(&t, T1)[0].0;
    assert_eq!(went_in - down, AT_DOOR, "its descent's ticks on the map");
    let landing = hits_on(&t, specter);
    assert!(
        !landing.is_empty() && landing.iter().all(|&(tick, by, _)| by == phantom && tick < went_in),
        "hit as it lands: {landing:?}"
    );
    // Past the transit delay of a unit that walked in.
    let out = went_in + REARM;
    t.at(out, P1, eject(T1, SPECTER));
    t.at(out + 1, P2, order(&[phantom], OrderKind::Attack(specter)));
    run_checked(&mut t, out);
    assert_eq!(exits(&t, T1), [(out, specter)]);
    run_checked(&mut t, out + AT_DOOR - 1);
    assert!(rising(&t, specter).is_some(), "still rising");
    let rising_hits: Vec<_> = hits_on(&t, specter)
        .into_iter()
        .filter(|&(tick, ..)| tick > out)
        .collect();
    assert!(
        !rising_hits.is_empty(),
        "hit as it lifts off: {:?}",
        hits_on(&t, specter)
    );
}

/// The Aerospace Assembly's W: refused without a Vault or without a Chemical Plant; with both, it trains a Specter in
/// 400 frames for 200 Space Crystals, into the network, armed.
#[test]
fn the_aerospace_assembly_trains_a_specter_behind_a_vault_and_a_chemical_plant() {
    let with = |vault: bool, plant: bool| {
        let mut scenario = hangar_scenario();
        if vault {
            scenario = scenario.spawn(ObjectKind::Vault, Some(P1), SpawnAt::Tile(VAULT_AT));
        }
        if plant {
            scenario = scenario.spawn(ObjectKind::ChemicalPlant, Some(P1), SpawnAt::Tile(PLANT_AT));
        }
        started(scenario, 3)
    };
    for (vault, plant, missing) in [
        (false, false, ObjectKind::Vault),
        (false, true, ObjectKind::Vault),
        (true, false, ObjectKind::ChemicalPlant),
    ] {
        let t = with(vault, plant);
        assert_eq!(
            gate(&t, P1, train(AA, SPECTER)),
            Err(Reject::Requires(missing)),
            "Vault {vault}, Chemical Plant {plant}"
        );
    }
    let mut t = with(true, true);
    assert_eq!(gate(&t, P1, train(AA, SPECTER)), Ok(()));
    let start = t.sim().tick() + 1;
    t.at(start, P1, train(AA, SPECTER));
    run_checked(&mut t, start);
    assert_eq!(bank(&t, P1), BANK - SPECTER_PRICE, "paid at the click");
    run_checked(&mut t, start + SPECTER_FRAMES - 2);
    assert!(produced(&t, AA).is_empty(), "not before its 400 frames");
    step_checked(&mut t);
    let [(tick, specter)] = produced(&t, AA)[..] else {
        panic!("one Specter: {:?}", produced(&t, AA));
    };
    assert_eq!(tick, start + SPECTER_FRAMES - 1);
    let held = t.sim().held_unit(specter).expect("in the network");
    assert_eq!((held.object.kind, ammo(&held.object)), (SPECTER, 1));
}

/// Where the Shift-queued Move after the Attack sends [`BOMBER`], and where it bombs the ground away from the Guard.
const MOVE_TO: Vec2 = Vec2::new(1500.0, 1000.0);
const GROUND: Vec2 = Vec2::new(500.0, 1000.0);

fn queued(units: &[ObjectId], kind: OrderKind) -> Command {
    Command::Order {
        units: units.to_vec(),
        kind,
        queue: true,
    }
}

fn move_to() -> OrderKind {
    OrderKind::Move(Target::Point(MOVE_TO))
}

/// [`BOMBER`]'s current order, if it is on the map with one.
fn current(t: &TestSim) -> Option<OrderKind> {
    let o = t.sim().object(BOMBER)?;
    Some(o.orders.as_ref()?.current.as_ref()?.order.kind)
}

/// The ticks run until `done` holds: [`BOMBER`]'s current orders on the way, each once in a row.
fn orders_until(t: &mut TestSim, done: impl Fn(&TestSim) -> bool) -> Vec<OrderKind> {
    let mut seen = Vec::new();
    while !done(t) {
        assert!(t.sim().tick() < 4000, "{seen:?}");
        step_checked(t);
        if let Some(kind) = current(t)
            && seen.last() != Some(&kind)
        {
            seen.push(kind);
        }
    }
    seen
}

/// In tick 3, [`BOMBER`] is ordered to `first` and Shift-queued `then`; it drops its bomb: the launch, which has run.
fn drop_then(t: &mut TestSim, first: OrderKind, then: &[OrderKind]) -> (Tick, Vec2, Vec2, Tick) {
    t.at(3, P1, order(&[BOMBER], first));
    for &kind in then {
        t.at(3, P1, queued(&[BOMBER], kind));
    }
    while launches(t, BOMBER).is_empty() {
        assert!(t.sim().tick() < 800, "it drops its bomb");
        step_checked(t);
    }
    launches(t, BOMBER)[0]
}

/// Player 1's Guard, spawned in tick 3 beside [`TARGET`], keeps it in its owner's sight while [`BOMBER`] is away.
fn spotted(t: &mut TestSim) {
    t.spawn_unit_at(3, GUARD, P1, GUARD_AT + Vec2::new(0.0, 100.0));
}

fn went_in(t: &TestSim) -> bool {
    entries(t, T1).iter().any(|&(_, unit)| unit == BOMBER)
}

/// [`BOMBER`] inside, as it is held: idle, its orders gone.
fn idle_inside(t: &TestSim) -> bool {
    let held = t.sim().held_unit(BOMBER).expect("inside");
    held.object
        .orders
        .as_ref()
        .is_some_and(|orders| orders.current.is_none() && orders.queue.is_empty())
}

/// The doc's example (`factions/syndicate/units/specter.md > Attack`), its bomb destroying the
/// target: an Attack, then a Shift-queued Move. The target destroyed during the fall, the Attack is done, and it
/// flies the Move unarmed, then home, idle and unarmed, where it goes in.
#[test]
fn its_target_destroyed_it_flies_the_queued_move_unarmed_then_home() {
    let mut t = bomb_run(GUARD_AT);
    let (tick, ..) = drop_then(&mut t, OrderKind::Attack(TARGET), &[move_to()]);
    t.debug_at(tick + 1, DebugCommand::Remove { id: TARGET });
    let seen = orders_until(&mut t, went_in);
    assert_eq!(
        seen,
        [move_to(), OrderKind::Enter(T1)],
        "the Attack done as its target is destroyed"
    );
    assert!(idle_inside(&t));
}

/// Its run along the Move: it gets to the Move's point unarmed before it heads home.
#[test]
fn it_flies_the_move_unarmed() {
    let mut t = bomb_run(GUARD_AT);
    let (tick, ..) = drop_then(&mut t, OrderKind::Attack(TARGET), &[move_to()]);
    t.debug_at(tick + 1, DebugCommand::Remove { id: TARGET });
    orders_until(&mut t, |t| current(t) == Some(OrderKind::Enter(T1)));
    let o = object(&t, BOMBER);
    assert!(o.pos.distance(MOVE_TO) < 400.0, "at the Move's point: {}", o.pos);
    assert_eq!(ammo(o), 0, "unarmed");
}

/// The doc's example, its target surviving (the bomb missed): the Attack still stands, so it flies home with it,
/// never flying the Move, and goes in, its orders wiped. Rearmed, it stays inside: rearming never resumes the attack.
#[test]
fn its_target_surviving_it_never_flies_the_move_and_stays_inside_rearmed() {
    let mut t = bomb_run(GUARD_AT);
    let (tick, _, to, _) = drop_then(&mut t, OrderKind::Attack(TARGET), &[move_to()]);
    t.debug_at(
        tick + 1,
        DebugCommand::SetPosition {
            id: TARGET,
            pos: to + Vec2::new(0.0, 200.0),
        },
    );
    let seen = orders_until(&mut t, went_in);
    assert_eq!(seen, [OrderKind::Attack(TARGET)], "home with its Attack");
    assert!(t.sim().object(TARGET).is_some(), "it survived");
    assert!(idle_inside(&t), "its orders wiped");
    let inside = t.sim().tick();
    run_checked(&mut t, inside + REARM + 200);
    assert!(exits(&t, T1).is_empty(), "it stays inside");
    assert_eq!(ammo(&t.sim().held_unit(BOMBER).expect("inside").object), 1, "rearmed");
    assert!(idle_inside(&t));
}

/// Ordered to attack while unarmed, with a Tier 3 Tunnel: the gate takes the Attack, and it flies home to rearm with
/// it standing; going in wipes the Attack and the Move queued after it.
#[test]
fn ordered_to_attack_unarmed_it_flies_home_and_going_in_wipes_its_orders() {
    let mut t = bomb_run(GUARD_AT);
    spotted(&mut t);
    let (_, _, _, lands_at) = drop_then(&mut t, OrderKind::AttackGround(GROUND), &[]);
    run_checked(&mut t, lands_at);
    assert_eq!(ammo(object(&t, BOMBER)), 0);
    assert_eq!(gate(&t, P1, order(&[BOMBER], OrderKind::Attack(TARGET))), Ok(()));
    let at = lands_at + 1;
    t.at(at, P1, order(&[BOMBER], OrderKind::Attack(TARGET)));
    t.at(at, P1, queued(&[BOMBER], move_to()));
    let seen = orders_until(&mut t, went_in);
    assert_eq!(seen, [OrderKind::Attack(TARGET)], "home with its Attack");
    assert!(t.sim().object(TARGET).is_some());
    assert!(idle_inside(&t), "the Attack and the Move wiped");
}

/// Ordered to Attack Ground while unarmed, with a Tier 3 Tunnel: as an Attack, the gate takes it, and it flies home to
/// rearm first; going in wipes its orders, the Move queued after it among them.
#[test]
fn ordered_to_attack_ground_unarmed_it_flies_home_and_going_in_wipes_its_orders() {
    let mut t = bomb_run(GUARD_AT);
    spotted(&mut t);
    let (_, _, _, lands_at) = drop_then(&mut t, OrderKind::AttackGround(GROUND), &[]);
    run_checked(&mut t, lands_at);
    assert_eq!(ammo(object(&t, BOMBER)), 0);
    assert_eq!(gate(&t, P1, order(&[BOMBER], OrderKind::AttackGround(GROUND))), Ok(()));
    let at = lands_at + 1;
    t.at(at, P1, order(&[BOMBER], OrderKind::AttackGround(GROUND)));
    t.at(at, P1, queued(&[BOMBER], move_to()));
    let seen = orders_until(&mut t, went_in);
    assert!(
        matches!(seen.last(), Some(OrderKind::Enter(_))) && !seen.contains(&move_to()),
        "home to rearm first: {seen:?}"
    );
    assert_eq!(blasts(&t).len(), 1, "no second bomb");
    assert!(idle_inside(&t), "its orders wiped");
}

/// Unarmed with no Tier 3 Tunnel (the Tunnel at Tier 2): an Attack queued behind its bomb is dropped as it would
/// start, with its feedback; the Move queued after it runs, and then it circles where it is, idle. The gate still
/// takes an Attack and an Attack Ground.
#[test]
fn unarmed_with_no_tier_3_tunnel_it_drops_an_attack_and_flies_the_next_order() {
    let mut t = bomb_run_at(2, GUARD_AT);
    spotted(&mut t);
    let (_, _, _, lands_at) = drop_then(
        &mut t,
        OrderKind::AttackGround(GROUND),
        &[OrderKind::Attack(TARGET), move_to()],
    );
    let seen = orders_until(&mut t, |t| t.sim().tick() > lands_at + 600);
    assert_eq!(seen, [move_to()], "the Attack dropped as it would start");
    let dropped: Vec<SimEvent> = (t.events().iter())
        .filter(|(_, e)| matches!(e, SimEvent::OrderDropped { .. }))
        .map(|(_, e)| e.clone())
        .collect();
    assert_eq!(
        dropped,
        [SimEvent::OrderDropped {
            unit: BOMBER,
            order: OrderKind::Attack(TARGET)
        }]
    );
    assert_eq!(current(&t), None, "idle, circling");
    assert!(object(&t, BOMBER).pos.distance(MOVE_TO) < 400.0);
    assert_eq!(gate(&t, P1, order(&[BOMBER], OrderKind::Attack(TARGET))), Ok(()));
    assert_eq!(gate(&t, P1, queued(&[BOMBER], OrderKind::Attack(TARGET))), Ok(()));
    // An Attack Ground, as an Attack.
    assert_eq!(gate(&t, P1, order(&[BOMBER], OrderKind::AttackGround(GROUND))), Ok(()));
}

/// [`bomb_run_at`] Tier 2, no Tier 3 Tunnel, [`BOMBER`] bombing the ground in tick 3; run to its bomb's landing, the
/// tick returned, when it is unarmed.
fn unarmed_with_no_tier_3() -> (TestSim, Tick) {
    let mut t = bomb_run_at(2, GUARD_AT);
    spotted(&mut t);
    let (_, _, _, lands_at) = drop_then(&mut t, OrderKind::AttackGround(GROUND), &[]);
    run_checked(&mut t, lands_at);
    assert_eq!(ammo(object(&t, BOMBER)), 0);
    (t, lands_at)
}

/// [`BOMBER`]'s dropped orders (`SimEvent::OrderDropped`), each with its tick.
fn dropped(t: &TestSim) -> Vec<(Tick, OrderKind)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match e {
            SimEvent::OrderDropped { unit: BOMBER, order } => Some((*tick, *order)),
            _ => None,
        })
        .collect()
}

/// [`BOMBER`] idle: no order, none queued.
fn idle(t: &TestSim) -> bool {
    (object(t, BOMBER).orders.as_ref()).is_some_and(|orders| orders.current.is_none() && orders.queue.is_empty())
}

/// Unarmed with no Tier 3 Tunnel, on a Move: the gate takes an Attack, which replaces the Move and is dropped as it
/// starts, with its feedback then; it circles where it is, idle (`factions/syndicate/units/specter.md > Attack orders
/// and ammo`).
#[test]
fn unarmed_with_no_tier_3_tunnel_a_plain_attack_stops_its_move_and_is_dropped_and_it_circles() {
    let (mut t, lands_at) = unarmed_with_no_tier_3();
    t.at(lands_at + 1, P1, order(&[BOMBER], move_to()));
    let at = lands_at + 40;
    run_checked(&mut t, at - 1);
    assert_eq!(current(&t), Some(move_to()), "on its Move");
    assert_eq!(gate(&t, P1, order(&[BOMBER], OrderKind::Attack(TARGET))), Ok(()));
    t.at(at, P1, order(&[BOMBER], OrderKind::Attack(TARGET)));
    run_checked(&mut t, at + 1);
    let feedback = dropped(&t);
    assert_eq!(feedback.len(), 1, "{feedback:?}");
    assert_eq!(feedback[0].1, OrderKind::Attack(TARGET));
    assert!((at..=at + 1).contains(&feedback[0].0), "as it starts: {feedback:?}");
    assert!(idle(&t), "the Move gone with it");
    let there = object(&t, BOMBER).pos;
    run_checked(&mut t, at + 400);
    assert!(idle(&t));
    let o = object(&t, BOMBER);
    assert!(
        o.pos.distance(there) < 500.0,
        "circling where it was: {} from {there}",
        o.pos
    );
    assert!(o.pos.distance(MOVE_TO) > 300.0, "not on to the Move's point: {}", o.pos);
}

/// Unarmed with no Tier 3 Tunnel, an Attack Shift-queued behind a Move: it flies the Move to its end, then the Attack
/// is dropped as its turn comes, with its feedback then, and it circles there, idle.
#[test]
fn unarmed_with_no_tier_3_tunnel_an_attack_queued_behind_a_move_is_dropped_as_its_turn_comes() {
    let (mut t, lands_at) = unarmed_with_no_tier_3();
    t.at(lands_at + 1, P1, order(&[BOMBER], move_to()));
    t.at(lands_at + 1, P1, queued(&[BOMBER], OrderKind::Attack(TARGET)));
    let seen = orders_until(&mut t, |t| !dropped(t).is_empty());
    assert_eq!(seen, [move_to()], "the Move, then the Attack dropped as it would start");
    assert_eq!(dropped(&t), [(t.sim().tick(), OrderKind::Attack(TARGET))]);
    assert!(object(&t, BOMBER).pos.distance(MOVE_TO) < 400.0, "at the Move's end");
    assert!(idle(&t));
}

/// A Guard inside the Specter's turning circle at full speed, 230 su from it and well off its heading: ordered to
/// attack it, the Specter flies on until the Guard lies outside its turning circle, then turns in. That loop carries it
/// beyond its sight of the Guard, which no unit of its owner sees, so its Attack ends there, unfinished, and no bomb is
/// dropped (`systems/controls/command_behaviors.md > AttackingObject`, `systems/units.md > GliderMovement`).
#[test]
fn a_lone_specter_loses_a_target_inside_its_turning_circle_during_its_loop_and_drops_no_bomb() {
    let guard = Vec2::new(574.0, 520.0);
    let mut t = bomb_run(guard);
    t.at(3, P1, order(&[BOMBER], OrderKind::Attack(TARGET)));
    run_checked(&mut t, 200);
    assert!(launches(&t, BOMBER).is_empty(), "no bomb: {:?}", launches(&t, BOMBER));
    assert_eq!(ammo(object(&t, BOMBER)), 1, "still armed");
    let orders = object(&t, BOMBER).orders.as_ref().expect("a unit has orders");
    assert!(
        !matches!(
            orders.current.as_ref().map(|c| c.order.kind),
            Some(OrderKind::Attack(_))
        ),
        "its Attack has ended: {orders:?}"
    );
}

/// The same run with a Militant of the Specter's owner standing near the Guard, out of the bomb's reach, keeps the
/// Guard in its owner's vision: the Specter completes its loop and bombs the Guard
/// (`systems/controls/command_behaviors.md > AttackingObject`, `systems/units.md > GliderMovement`).
#[test]
fn a_specter_whose_target_an_ally_spots_completes_its_loop_and_bombs_it() {
    let guard = Vec2::new(574.0, 520.0);
    let mut t = bomb_run(guard);
    t.spawn_unit_at(3, ObjectKind::Militant, P1, guard + Vec2::new(0.0, 160.0));
    let (_, _, to, lands_at) = drop_on(&mut t, OrderKind::Attack(TARGET));
    assert!(to.distance(guard) < 1.0, "locked on the Guard: {to}");
    run_checked(&mut t, lands_at);
    assert_eq!(hits_on(&t, TARGET).len(), 1, "{:?}", hits_on(&t, TARGET));
}

/// Return to Base (F, `systems/mechanics/aircraft_landing.md > Network base`): [`base`] with a second Tunnel of
/// player 1's (2) on tiles (28, 10) to (31, 13), both at Tier 3, and player 1's Specter (3) spawned north of the
/// second, in tick 2, which has run.
fn two_tunnels() -> (TestSim, ObjectId, ObjectId) {
    let (t2, specter) = (id(2), id(3));
    let mut t = started(base().spawn(TUNNEL, Some(P1), tile(28, 10)), 3);
    t.debug_at(2, DebugCommand::SetTier { id: t2, tier: 3 });
    t.spawn_unit_at(2, SPECTER, P1, Vec2::new(2000.0, 300.0));
    run_checked(&mut t, 2);
    assert_eq!(
        [T1, t2, specter].map(|id| object(&t, id).kind),
        [TUNNEL, TUNNEL, SPECTER]
    );
    (t, t2, specter)
}

/// With two Tier 3 Tunnels, F sends the Specter to the nearer one, the second, and it descends through its air entry
/// door into the network. A right-click on either sends it to that one.
#[test]
fn return_to_base_flies_it_to_the_nearer_tier_3_tunnel_and_down_its_air_door() {
    let (mut t, t2, specter) = two_tunnels();
    assert_eq!(
        t.sim().default_order(specter, Target::Object(T1)),
        Some(OrderKind::Enter(T1))
    );
    assert_eq!(
        t.sim().default_order(specter, Target::Object(t2)),
        Some(OrderKind::Enter(t2))
    );
    t.at(3, P1, order(&[specter], OrderKind::ReturnToBase));
    run_checked(&mut t, 3);
    let now = object(&t, specter)
        .orders
        .as_ref()
        .and_then(|orders| Some(orders.current.as_ref()?.order.kind));
    assert_eq!(now, Some(OrderKind::Enter(t2)), "an Enter on the nearer Tunnel");
    let door = paths(&t, t2).air_entry;
    let mut held = Vec::new();
    while entries(&t, t2).is_empty() {
        assert!(t.sim().tick() < 2000, "it goes in");
        step_checked(&mut t);
        if let Some(o) = t.sim().object(specter).filter(|o| network::door_lift(o).is_some()) {
            held.push(o.pos);
        }
    }
    assert_eq!(entries(&t, t2)[..], [(t.sim().tick(), specter)]);
    assert!(entries(&t, T1).is_empty());
    assert_eq!(held.len() as u32, AT_DOOR, "its descent's ticks on the map");
    assert!(
        held.iter().all(|&p| network::over_door(door, p)),
        "over the door: {held:?}"
    );
}

/// Unarmed on its way to a queued Move, F sends the Specter home at once: it goes in, the network's Vault rearms it,
/// and it comes out armed.
#[test]
fn return_to_base_with_a_vault_it_comes_back_out_armed() {
    let mut t = bomb_run(GUARD_AT);
    let (tick, ..) = drop_then(&mut t, OrderKind::Attack(TARGET), &[move_to()]);
    t.debug_at(tick + 1, DebugCommand::Remove { id: TARGET });
    orders_until(&mut t, |t| current(t) == Some(move_to()));
    assert_eq!(ammo(object(&t, BOMBER)), 0);
    let press = t.sim().tick() + 1;
    t.at(press, P1, order(&[BOMBER], OrderKind::ReturnToBase));
    run_checked(&mut t, press);
    assert_eq!(current(&t), Some(OrderKind::Enter(T1)));
    while !went_in(&t) {
        assert!(t.sim().tick() < press + 2000, "it goes in");
        step_checked(&mut t);
    }
    let inside_ammo = |t: &TestSim| ammo(&t.sim().held_unit(BOMBER).expect("inside").object);
    while inside_ammo(&t) == 0 {
        assert!(t.sim().tick() < press + 2400, "rearmed");
        step_checked(&mut t);
    }
    let out = t.sim().tick() + 1;
    t.at(out, P1, eject(T1, SPECTER));
    run_checked(&mut t, out);
    assert_eq!(exits(&t, T1), [(out, BOMBER)]);
    assert_eq!(ammo(object(&t, BOMBER)), 1, "armed");
}

/// With no Tier 3 Tunnel (its one Tunnel at Tier 2), the gate refuses the Specter's F.
#[test]
fn return_to_base_with_no_tier_3_tunnel_is_refused() {
    let t = bomb_run_at(2, GUARD_AT);
    let f = order(&[BOMBER], OrderKind::ReturnToBase);
    assert_eq!(gate(&t, P1, f), Err(Reject::NoNetworkBase));
}
