//! Suppress (`factions/cults/units/prayer_mobile.md > Placeholder stats`, `> Abilities`). A suppressed unit's attack
//! under way: its aim is cancelled, a Firing begun lands (`sc_sim::suppress`, **Placeholder (not in the design)**).

use sc_sim::combat::target_lock::TargetLock;
use sc_sim::defs::PatchKind;
use sc_sim::{OrderKind, SpawnAt, TilePos};

use super::*;

const PEACEKEEPER: ObjectKind = ObjectKind::Peacekeeper;
/// The vehicle of every game below, player 1's, facing east, as it came into the game.
const VEHICLE: Vec2 = Vec2::new(400.0, 640.0);

/// The point `distance` su from [`VEHICLE`], `degrees` off its facing (positive clockwise, toward +y).
fn off_its_facing(degrees: f32, distance: f32) -> Vec2 {
    VEHICLE + distance * sc_sim::math::facing_vector(sc_sim::math::degrees_to_radians(degrees))
}

/// A game of `w` × `h` tiles in which player 1's Prayer-mobile (1) stands at [`VEHICLE`] and player 2 plays `faction`,
/// with `more` in it; auto-targeting on.
fn vehicle(faction: Faction, more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    more(versus(faction, 30, 20).spawn(PRAYER_MOBILE, Some(P1), SpawnAt::Point(VEHICLE))).start()
}

/// The ticks in which any of `units` attacked so far, in order.
fn attacks(t: &TestSim, units: &[ObjectId]) -> Vec<Tick> {
    let mut ticks: Vec<Tick> = units.iter().flat_map(|&unit| attacks_by(t, unit)).collect();
    ticks.sort_unstable();
    ticks
}

/// Suppress facing a group of Peacekeepers and your own Militants: neither side fires for 4 s. Player 1's Prayer-mobile
/// (1), facing east, charges its 100 in about 67 s; then three of player 1's Militants (2–4) and, 120 su beyond them,
/// three of player 2's Peacekeepers (5–7) come into the game ahead of it, all within 5 grid units and 17° of its
/// facing, and they fight. Once both sides have fired, it casts Suppress: all six can't attack until 4 s on, and the
/// vehicle itself has nothing. No shot of theirs takes effect from 4 ticks after the cast (a Firing begun before it
/// lands, its 4 ticks at most) to the end of the 4 s; then both sides fire again within a cycle.
#[test]
fn suppress_facing_peacekeepers_and_your_own_militants_neither_side_fires_for_4_s() {
    let mut t = vehicle(Faction::Gdo, |b| b);
    let pm = id(1);
    charge(&mut t, pm, 100);
    let militants: Vec<ObjectId> = [590.0, 640.0, 690.0]
        .map(|y| spawn(&mut t, MILITANT, P1, Vec2::new(560.0, y)))
        .to_vec();
    let peacekeepers: Vec<ObjectId> = [590.0, 640.0, 690.0]
        .map(|y| spawn(&mut t, PEACEKEEPER, P2, Vec2::new(680.0, y)))
        .to_vec();
    let start = t.sim().tick();
    while attacks(&t, &militants).is_empty() || attacks(&t, &peacekeepers).is_empty() {
        assert!(t.sim().tick() < start + 80, "they fight");
        t.step();
    }
    let c = cast_now(&mut t, pm, SUPPRESS);
    for &unit in militants.iter().chain(&peacekeepers) {
        assert_eq!(buffs(&t, unit), buff(SUPPRESS, c, SUPPRESS_TICKS), "{unit:?}");
    }
    assert_eq!(buffs(&t, pm), [], "not the vehicle");
    t.run_until(c + SUPPRESS_TICKS + 48);
    let silent = c + 4..c + SUPPRESS_TICKS;
    for side in [&militants, &peacekeepers] {
        let fired = attacks(&t, side);
        assert!(fired.iter().all(|tick| !silent.contains(tick)), "{side:?}: {fired:?}");
        let again = fired.iter().find(|&&tick| tick >= c + SUPPRESS_TICKS);
        assert!(again.is_some(), "{side:?} fires again: {fired:?}");
    }
}

/// Who the arc takes in, player 2 the Cults': its Sparrow (2), circling ahead of the vehicle, and its Recruits 44° off
/// the facing 250 su out (4) and 30° off it 316 su out (6) are suppressed, as is player 1's own Recruit 40° off it
/// (8); player 2's Storage (3), its centre 144 su straight ahead, isn't ("Not buildings"), nor its Recruits 46° off the
/// facing (5) or 324 su straight ahead (7), outside the 90° and the 5 grid units (320 su).
#[test]
fn a_sparrow_in_the_arc_is_suppressed_and_a_building_or_a_unit_outside_it_isn_t() {
    let mut t = vehicle(Faction::Cults, |b| {
        b.spawn(ObjectKind::Sparrow, Some(P2), SpawnAt::Point(Vec2::new(560.0, 640.0)))
            .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(7, 9)))
            .spawn(RECRUIT, Some(P2), SpawnAt::Point(off_its_facing(-44.0, 250.0)))
            .spawn(RECRUIT, Some(P2), SpawnAt::Point(off_its_facing(46.0, 250.0)))
            .spawn(RECRUIT, Some(P2), SpawnAt::Point(off_its_facing(-30.0, 316.0)))
            .spawn(RECRUIT, Some(P2), SpawnAt::Point(off_its_facing(0.0, 324.0)))
            .spawn(RECRUIT, Some(P1), SpawnAt::Point(off_its_facing(-40.0, 156.0)))
    });
    t.without_auto_targeting();
    let pm = id(1);
    charge(&mut t, pm, 100);
    let o = t.sim().object(pm).expect("the vehicle");
    assert_eq!((o.pos, o.facing), (VEHICLE, 0.0), "as it came in");
    let sparrow = t.sim().object(id(2)).expect("circling").pos;
    assert!(
        sc_sim::suppress::in_arc(VEHICLE, 0.0, std::f32::consts::FRAC_PI_2, 320.0, sparrow),
        "{sparrow}"
    );
    let c = cast_now(&mut t, pm, SUPPRESS);
    for n in [2, 4, 6, 8] {
        assert_eq!(buffs(&t, id(n)), buff(SUPPRESS, c, SUPPRESS_TICKS), "#{n}");
    }
    for n in [3, 5, 7] {
        assert_eq!(buffs(&t, id(n)), [], "#{n}");
    }
}

/// Player 2's Target Lock now, on Rocketman `rocketman`.
fn lock(t: &TestSim, rocketman: ObjectId) -> Option<TargetLock> {
    t.sim().object(rocketman)?.attack.as_ref()?.target_lock
}

/// The ticks of `shooter`'s missiles launched so far.
fn launches(t: &TestSim, shooter: ObjectId) -> Vec<Tick> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::ProjectileLaunched { shooter: by, .. } if by == shooter => Some(*tick),
            _ => None,
        })
        .collect()
}

/// A Rocketman's Target Lock under Suppress. Player 2's Rocketman (2), 200 su ahead of player 1's vehicle, locks onto
/// player 1's Recruit (3) 300 su beyond it, in its LockRange of 7 grid units and in sight; auto-targeting off.
/// Unsuppressed, it is locked LockOnDuration (96 ticks) after the order and fires its first missile soon after.
/// Suppressed 20 ticks into the locking, it locks in the same tick, its lock on the Recruit all the while, and fires
/// nothing until the 4 s are over: its first missile leaves once they are, its aim's 12 ticks and its Firing's 4 later.
#[test]
fn a_suppressed_rocketman_keeps_its_lock_and_fires_once_the_4_s_are_over() {
    let game = |suppressed: bool| {
        let mut t = vehicle(Faction::Gdo, |b| {
            b.spawn(ObjectKind::Rocketman, Some(P2), SpawnAt::Point(Vec2::new(600.0, 640.0)))
                .spawn(RECRUIT, Some(P1), SpawnAt::Point(Vec2::new(900.0, 640.0)))
        });
        t.without_auto_targeting();
        let (pm, rocketman, recruit) = (id(1), id(2), id(3));
        charge(&mut t, pm, 100);
        let ordered = t.sim().tick() + 1;
        t.order_at(ordered, P2, &[rocketman], OrderKind::TargetLock(recruit), false);
        t.run_until(ordered + 19);
        let c = suppressed.then(|| cast_now(&mut t, pm, SUPPRESS));
        let mut locked = None;
        while launches(&t, rocketman).is_empty() {
            assert!(t.sim().tick() < ordered + 400, "it fires");
            t.step();
            let now = lock(&t, rocketman).expect("its lock holds");
            assert_eq!(now.target, recruit);
            if now.locked && locked.is_none() {
                locked = Some(t.sim().tick() - ordered);
            }
        }
        let fired = launches(&t, rocketman)[0];
        (c.map(|c| c - ordered), locked.expect("locked"), fired - ordered)
    };
    let (_, locked, fired) = game(false);
    assert!(locked >= 95 && fired > locked, "locked in {locked}, fired {fired}");
    let (c, locked_suppressed, fired_suppressed) = game(true);
    let c = c.expect("cast");
    assert_eq!(c, 20);
    assert_eq!(locked_suppressed, locked, "the locking goes on as it would");
    assert_eq!(
        fired_suppressed,
        c + SUPPRESS_TICKS + 8 + 3 - 1,
        "aimed and fired once the 4 s are over"
    );
}

/// A game in which player 1's Disciple (2) stands 160 su ahead of the vehicle, within its arc, the vehicle charged to
/// 100 and the Disciple with as much (both start at 50 and regenerate 0.75 a second); auto-targeting off.
fn disciple_ahead() -> TestSim {
    let mut t = vehicle(Faction::Cults, |b| {
        b.spawn(ObjectKind::Disciple, Some(P1), SpawnAt::Point(Vec2::new(560.0, 640.0)))
    });
    t.without_auto_targeting();
    charge(&mut t, id(1), 100);
    t
}

/// Disciple `disciple`'s Shroud, without Shift.
fn shroud(disciple: ObjectId) -> Command {
    Command::Order {
        units: vec![disciple],
        kind: OrderKind::Shroud,
        queue: false,
    }
}

/// Unit `id`'s current order, if any.
fn current(t: &TestSim, id: ObjectId) -> Option<OrderKind> {
    let o = t.sim().object(id)?;
    Some(o.orders.as_ref()?.current.as_ref()?.order.kind)
}

/// A suppressed unit casts no ability (`sc_sim::suppress`): player 1's Disciple (2), with the energy for both, is
/// suppressed; in every tick of the 4 s the gate refuses its Shroud and its Mirage (`Reject::Suppressed`), and the two
/// sent in the middle of them do nothing: no channel, no illusion, nothing spent, its energy rising by its own 0.75 a
/// second (`A_TICK`, as the vehicle's) every tick. It has no weapon (`factions/cults/units/disciple.md >
/// AttackAttributes`), so it attacks nothing, suppressed or not. Once the 4 s are over, the gate takes both.
#[test]
fn a_suppressed_disciple_can_t_start_shroud_or_mirage_for_4_s() {
    let mut t = disciple_ahead();
    let (pm, disciple) = (id(1), id(2));
    assert!(energy(&t, disciple) >= 25 * ONE, "Mirage's 25, more than Shroud's 10");
    assert!(
        t.sim().object(disciple).is_some_and(|o| o.attack.is_none()),
        "no weapon"
    );
    let c = cast_now(&mut t, pm, SUPPRESS);
    assert_eq!(buffs(&t, disciple), buff(SUPPRESS, c, SUPPRESS_TICKS));
    let mirage = Command::Ability {
        units: vec![disciple],
        ability: sc_sim::Ability::Mirage,
    };
    t.at(c + 64, P1, shroud(disciple));
    t.at(c + 64, P1, mirage.clone());
    while t.sim().tick() < c + SUPPRESS_TICKS - 1 {
        for command in [shroud(disciple), mirage.clone()] {
            assert_eq!(
                validate(&t, command),
                Err(Reject::Suppressed),
                "tick {}",
                t.sim().tick()
            );
        }
        let before = energy(&t, disciple);
        t.step();
        assert_eq!(
            energy(&t, disciple),
            before + A_TICK,
            "tick {}: nothing spent",
            t.sim().tick()
        );
    }
    let cast = |e: &SimEvent| matches!(e, SimEvent::ShroudStarted { .. } | SimEvent::Mirage { .. });
    assert!(!t.events().iter().any(|(_, e)| cast(e)), "no channel, no illusion");
    assert_eq!(current(&t, disciple), None);
    assert_eq!(buffs(&t, disciple), [], "over");
    for command in [shroud(disciple), mirage] {
        assert_eq!(validate(&t, command), Ok(()), "once the 4 s are over");
    }
}

/// A channel under way ends as Suppress lands (`sc_sim::suppress`): player 1's Disciple (2) channels Shroud; the
/// vehicle's Suppress takes it in, and its channel ends in the cast's tick, its order gone, with a
/// `SimEvent::ShroudEnded`, as any channel's end: its circle lingers (`sc_sim::shroud::linger`, 1.5 s), then the cloud
/// is gone. Its energy drains no more: it rises by its own 0.75 a second (`A_TICK`) every tick. In every tick of the 4
/// s the gate refuses a new Shroud (`Reject::Suppressed`); once they are over, it takes one.
#[test]
fn a_disciple_channelling_shroud_stops_at_once_when_suppressed_and_can_t_restart_it_for_4_s() {
    let mut t = disciple_ahead();
    let (pm, disciple) = (id(1), id(2));
    let channel = t.sim().tick() + 1;
    t.at(channel, P1, shroud(disciple));
    t.run_until(channel + 19);
    let members = |t: &TestSim| -> Vec<(ObjectId, bool)> {
        (t.sim().clouds().list().iter())
            .flat_map(|cloud| cloud.members.iter().map(|m| (m.id, m.lingers())))
            .collect()
    };
    assert_eq!(members(&t), [(disciple, false)], "it channels");
    let c = cast_now(&mut t, pm, SUPPRESS);
    assert_eq!(buffs(&t, disciple), buff(SUPPRESS, c, SUPPRESS_TICKS));
    assert_eq!(current(&t, disciple), None, "its channel over in the cast's tick");
    let ended: Vec<Tick> = (t.events().iter())
        .filter(|(_, e)| *e == SimEvent::ShroudEnded { disciple })
        .map(|(tick, _)| *tick)
        .collect();
    assert_eq!(ended, [c]);
    assert_eq!(members(&t), [(disciple, true)], "its circle lingering");
    while t.sim().tick() < c + SUPPRESS_TICKS - 1 {
        assert_eq!(
            validate(&t, shroud(disciple)),
            Err(Reject::Suppressed),
            "tick {}",
            t.sim().tick()
        );
        let before = energy(&t, disciple);
        t.step();
        assert_eq!(
            energy(&t, disciple),
            before + A_TICK,
            "tick {}: no drain",
            t.sim().tick()
        );
    }
    assert!(c + sc_sim::shroud::linger() < t.sim().tick());
    assert_eq!(members(&t), [], "the cloud gone after its linger");
    assert_eq!(buffs(&t, disciple), [], "over");
    assert_eq!(validate(&t, shroud(disciple)), Ok(()), "once the 4 s are over");
}

/// A cast that comes at its turn is judged then (`sc_sim::suppress`, as its energy is, `orders::shroud`): player 1's
/// Disciple (2) walks 64 su west, a Shroud Shift-queued behind; Suppress takes it in as it starts, and the Shroud's
/// turn comes within the 4 s: it is dropped then, with a `SimEvent::OrderDropped`, no channel and nothing spent.
#[test]
fn a_queued_shroud_whose_turn_comes_while_suppressed_is_dropped() {
    let mut t = disciple_ahead();
    let (pm, disciple) = (id(1), id(2));
    let c = t.sim().tick() + 1;
    let to = sc_sim::Target::Point(Vec2::new(496.0, 640.0));
    t.order_at(c, P1, &[disciple], OrderKind::Move(to), false);
    t.order_at(c, P1, &[disciple], OrderKind::Shroud, true);
    t.at(c, P1, cast(&t, pm, SUPPRESS));
    t.run_until(c);
    assert_eq!(buffs(&t, disciple), buff(SUPPRESS, c, SUPPRESS_TICKS));
    let dropped = |t: &TestSim| {
        (t.events().iter())
            .filter(|(_, e)| {
                *e == SimEvent::OrderDropped {
                    unit: disciple,
                    order: OrderKind::Shroud,
                }
            })
            .map(|(tick, _)| *tick)
            .collect::<Vec<_>>()
    };
    while dropped(&t).is_empty() {
        assert!(t.sim().tick() < c + SUPPRESS_TICKS - 1, "its turn within the 4 s");
        t.step();
    }
    assert!(
        !t.events()
            .iter()
            .any(|(_, e)| matches!(e, SimEvent::ShroudStarted { .. })),
        "no channel"
    );
    assert_eq!(current(&t, disciple), None);
    assert_eq!(t.sim().clouds().list().len(), 0);
}

/// A suppressed Prayer-mobile casts neither Inspire nor Suppress (`Sim::can_cast`, what greys its R and F): player 2's
/// vehicle (2), 200 su ahead of player 1's, both charged to 100, is suppressed by it; the gate refuses both of its
/// casts through the 4 s (`Reject::Suppressed`), and takes them once they are over.
#[test]
fn a_suppressed_prayer_mobile_casts_neither_inspire_nor_suppress() {
    let mut t = vehicle(Faction::Cults, |b| {
        b.spawn(PRAYER_MOBILE, Some(P2), SpawnAt::Point(off_its_facing(0.0, 200.0)))
    });
    t.without_auto_targeting();
    let (pm, theirs) = (id(1), id(2));
    charge(&mut t, pm, 100);
    assert!(energy(&t, theirs) >= 100 * ONE);
    let c = cast_now(&mut t, pm, SUPPRESS);
    assert_eq!(buffs(&t, theirs), buff(SUPPRESS, c, SUPPRESS_TICKS));
    let refusal = |t: &TestSim, ability| {
        let command = cast(t, theirs, ability);
        t.sim().validate(&PlayerCommand { player: P2, command }).err()
    };
    t.run_until(c + SUPPRESS_TICKS - 2);
    for ability in [INSPIRE, SUPPRESS] {
        assert_eq!(
            refusal(&t, ability),
            Some(Reject::Suppressed),
            "{ability:?}: its last tick to come"
        );
    }
    t.step();
    for ability in [INSPIRE, SUPPRESS] {
        assert_eq!(refusal(&t, ability), None, "{ability:?}: over");
    }
}

/// Of what runs as Suppress lands, only a channel ends (`sc_sim::suppress`): player 2's Shadebringer (2), 200 su ahead
/// of player 1's vehicle, has its Cover on, and suppressed, it stays on: in every tick of the 4 s it lays its smoke
/// again where it stands, the piece there lasting longer each tick, and its tank drains, as before the cast.
#[test]
fn a_suppressed_shadebringer_s_cover_keeps_laying_smoke() {
    let mut t = vehicle(Faction::Syndicate, |b| {
        b.spawn(
            ObjectKind::Shadebringer,
            Some(P2),
            SpawnAt::Point(off_its_facing(0.0, 200.0)),
        )
    });
    t.without_auto_targeting();
    let (pm, layer) = (id(1), id(2));
    charge(&mut t, pm, 100);
    let on = t.sim().tick() + 1;
    let cover = Command::Ability {
        units: vec![layer],
        ability: sc_sim::Ability::Cover { on: true },
    };
    t.at(on, P2, cover);
    t.run_until(on + 8);
    // The end of the piece at its trail's head, while its Cover is on, and what its tank has drained.
    let smoke = |t: &TestSim| {
        let tank = t.sim().object(layer).and_then(|o| o.tanks).expect("its tank");
        let head = tank.smoke.laid.filter(|_| tank.smoke.on);
        let piece =
            head.and_then(|at| (t.sim().patches().iter()).find(|p| p.kind == PatchKind::Smoke && p.centre == at));
        (piece.map(|p| p.until), tank.used)
    };
    let (mut until, mut used) = smoke(&t);
    assert!(until.is_some(), "laying");
    let c = cast_now(&mut t, pm, SUPPRESS);
    assert_eq!(buffs(&t, layer), buff(SUPPRESS, c, SUPPRESS_TICKS));
    while t.sim().tick() < c + SUPPRESS_TICKS {
        let (now_until, now_used) = smoke(&t);
        assert!(now_until > until, "tick {}: laid again, {now_until:?}", t.sim().tick());
        assert!(now_used > used, "tick {}: draining", t.sim().tick());
        (until, used) = (now_until, now_used);
        t.step();
    }
}

/// Player `player`'s `command`, as the gate judges it in the current tick.
fn validate_as(t: &TestSim, player: PlayerId, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player, command })
}

/// A mode is no cast (`factions/cults/units/prayer_mobile.md > Abilities`, Suppress's edge cases;
/// `systems/mechanics/energy_and_effects.md > Timed effects`): player 2's Peacekeeper (2), 200 su ahead of player 1's
/// vehicle with Shield Training, is suppressed; the gate takes its Riot Shield's raise, and sent in the middle of the 4
/// s, it goes up: a Peacekeeper (Shielded) at the press, its shield all the way up one toggle time on, the Suppress
/// buff on it all along.
#[test]
fn a_suppressed_peacekeeper_raises_its_riot_shield() {
    let mut t = vehicle(Faction::Gdo, |b| {
        b.spawn(PEACEKEEPER, Some(P2), SpawnAt::Point(off_its_facing(0.0, 200.0)))
    });
    t.without_auto_targeting();
    t.grant_at(1, P2, sc_sim::Tech::ShieldTraining);
    let (pm, keeper) = (id(1), id(2));
    charge(&mut t, pm, 100);
    let c = cast_now(&mut t, pm, SUPPRESS);
    assert_eq!(buffs(&t, keeper), buff(SUPPRESS, c, SUPPRESS_TICKS));
    let shield = |t: &TestSim| sc_sim::riot_shield::mode(t.sim().object(keeper).expect("on the map"));
    assert_eq!(shield(&t), Some(sc_sim::ShieldMode::Lowered));
    let raise = Command::Ability {
        units: vec![keeper],
        ability: sc_sim::Ability::RiotShield { raise: true },
    };
    assert_eq!(validate_as(&t, P2, raise.clone()), Ok(()), "no cast, so not refused");
    let press = c + 8;
    t.at(press, P2, raise);
    t.run_until(press);
    assert_eq!(
        t.sim().object(keeper).map(|o| o.kind),
        Some(ObjectKind::PeacekeeperShielded)
    );
    let up = press + sc_sim::defs::RIOT_SHIELD_TOGGLE_TICKS;
    assert!(up < c + SUPPRESS_TICKS, "the shield is up within the 4 s");
    t.run_until(up + 1);
    assert_eq!(shield(&t), Some(sc_sim::ShieldMode::Raised));
    assert_eq!(
        buffs(&t, keeper),
        buff(SUPPRESS, c, SUPPRESS_TICKS),
        "suppressed all along"
    );
}

/// A drain toggle goes off, never on, while suppressed (`factions/cults/units/prayer_mobile.md > Abilities`, Suppress's
/// edge cases; `systems/mechanics/energy_and_effects.md > Drain toggle`): player 2's Shadebringer (2), 200 su ahead of
/// player 1's vehicle, has its Sludge on and lays its patch every tick. Suppressed, it switches the Sludge off; the
/// gate refuses a press to switch it on (`Reject::Suppressed`), and sent anyway, it changes nothing: the toggle stays
/// off and no patch is laid. Once the 4 s are over, the gate takes the press, and it switches the Sludge on, laying
/// its patch again.
#[test]
fn a_suppressed_shadebringer_switches_its_sludge_off_but_not_on_until_suppress_ends() {
    let mut t = vehicle(Faction::Syndicate, |b| {
        b.spawn(
            ObjectKind::Shadebringer,
            Some(P2),
            SpawnAt::Point(off_its_facing(0.0, 200.0)),
        )
    });
    t.without_auto_targeting();
    let (pm, layer) = (id(1), id(2));
    charge(&mut t, pm, 100);
    let sludge = |on: bool| Command::Ability {
        units: vec![layer],
        ability: sc_sim::Ability::Sludge { on },
    };
    let on = t.sim().tick() + 1;
    t.at(on, P2, sludge(true));
    t.run_until(on + 8);
    // Whether its Sludge is on, and the end of the last of its patches, if any.
    let state = |t: &TestSim| {
        let tank = t.sim().object(layer).and_then(|o| o.tanks).expect("its tank");
        let last = (t.sim().patches().iter())
            .filter(|p| p.kind == PatchKind::Sludge && p.by == layer)
            .map(|p| p.until)
            .max();
        (tank.sludge.on, last)
    };
    assert!(state(&t).0, "laying");
    let c = cast_now(&mut t, pm, SUPPRESS);
    let suppressed = |t: &TestSim| {
        let mut own = buffs(t, layer);
        own.retain(|b| b.ability == SUPPRESS.into());
        own
    };
    assert_eq!(suppressed(&t), buff(SUPPRESS, c, SUPPRESS_TICKS));
    assert_eq!(validate_as(&t, P2, sludge(false)), Ok(()), "off is taken");
    let off = c + 4;
    t.at(off, P2, sludge(false));
    t.run_until(off);
    let (is_on, last) = state(&t);
    assert!(!is_on, "switched off");
    assert!(last.is_some(), "its patch stays its life out");
    assert_eq!(
        validate_as(&t, P2, sludge(true)),
        Err(Reject::Suppressed),
        "on is refused"
    );
    let again = off + 8;
    t.at(again, P2, sludge(true));
    t.run_until(again + 8);
    assert_eq!(state(&t), (false, last), "refused: still off, nothing laid");
    t.run_until(c + SUPPRESS_TICKS);
    assert_eq!(suppressed(&t), [], "over");
    assert_eq!(validate_as(&t, P2, sludge(true)), Ok(()), "once the 4 s are over");
    let after = t.sim().tick() + 1;
    t.at(after, P2, sludge(true));
    t.run_until(after + 2);
    let (is_on, laid) = state(&t);
    assert!(is_on, "switched on");
    assert!(laid > last, "laying again: {laid:?} after {last:?}");
}

/// An illusion still mirrors its parent's Shroud while suppressed (`factions/cults/units/prayer_mobile.md >
/// Abilities`, Suppress's edge cases; `factions/cults/units/disciple.md > Spells > Mirage`): player 1's Disciple (2)
/// casts Mirage 350 su ahead of the vehicle, on its facing, with its four illusions 64 su off it (3–6). The arc is 320
/// su long: the Disciple and the north, south and east illusions are beyond it, and only the west illusion, 286 su
/// ahead, is in it. Suppress takes that one alone; then the Disciple, unsuppressed, channels Shroud, and all four
/// illusions stand channelling, the suppressed one too, the Disciple's cloud alone.
#[test]
fn a_suppressed_illusion_still_mirrors_its_unsuppressed_parent_s_shroud() {
    let mut t = vehicle(Faction::Cults, |b| {
        b.spawn(
            ObjectKind::Disciple,
            Some(P1),
            SpawnAt::Point(off_its_facing(0.0, 350.0)),
        )
    });
    t.without_auto_targeting();
    let (pm, disciple) = (id(1), id(2));
    charge(&mut t, pm, 100);
    let mirage = t.sim().tick() + 1;
    let cast = Command::Ability {
        units: vec![disciple],
        ability: sc_sim::Ability::Mirage,
    };
    t.at(mirage, P1, cast);
    t.run_until(mirage + 1);
    let illusions: Vec<ObjectId> = (t.sim().objects())
        .filter(|o| o.illusion_of == Some(disciple))
        .map(|o| o.id)
        .collect();
    assert_eq!(illusions.len(), 4, "four illusions");
    let at = |n: ObjectId| t.sim().object(n).expect("on the map").pos;
    let west = *illusions
        .iter()
        .find(|&&n| at(n).x < at(disciple).x)
        .expect("one to the west");
    assert_eq!(at(west), at(disciple) - Vec2::new(64.0, 0.0));
    let c = cast_now(&mut t, pm, SUPPRESS);
    assert_eq!(buffs(&t, west), buff(SUPPRESS, c, SUPPRESS_TICKS), "the west illusion");
    for n in illusions.iter().copied().filter(|&n| n != west).chain([disciple]) {
        assert_eq!(buffs(&t, n), [], "{n:?} is out of the arc");
    }
    let stands = |t: &TestSim, n: ObjectId| t.sim().object(n).is_some_and(sc_sim::shroud::stands_channelling);
    assert!(![disciple, west].iter().any(|&n| stands(&t, n)), "none channels yet");
    assert_eq!(
        validate(&t, shroud(disciple)),
        Ok(()),
        "the Disciple is free to channel"
    );
    let channel = c + 8;
    t.at(channel, P1, shroud(disciple));
    t.run_until(channel + 2);
    assert!(t.sim().tick() < c + SUPPRESS_TICKS, "within the 4 s");
    assert_eq!(buffs(&t, west), buff(SUPPRESS, c, SUPPRESS_TICKS), "still suppressed");
    for n in illusions.iter().copied().chain([disciple]) {
        assert!(stands(&t, n), "{n:?} stands channelling");
    }
}

/// Suppress ends no illusion's mirror (`factions/cults/units/prayer_mobile.md > Abilities`, Suppress's edge cases): the
/// Disciple (2) channels Shroud first, with its four illusions (3–6) standing channelling as it does; Suppress takes
/// the west illusion alone, which goes on mirroring after the 4 s of the status and for as long as the Disciple
/// channels, and the Disciple's own Stop ends them all.
#[test]
fn suppress_leaves_an_illusions_running_mirror_of_its_parent_s_shroud() {
    let mut t = vehicle(Faction::Cults, |b| {
        b.spawn(
            ObjectKind::Disciple,
            Some(P1),
            SpawnAt::Point(off_its_facing(0.0, 350.0)),
        )
    });
    t.without_auto_targeting();
    let (pm, disciple) = (id(1), id(2));
    charge(&mut t, pm, 100);
    let mirage = t.sim().tick() + 1;
    t.at(
        mirage,
        P1,
        Command::Ability {
            units: vec![disciple],
            ability: sc_sim::Ability::Mirage,
        },
    );
    t.run_until(mirage + 1);
    let illusions: Vec<ObjectId> = (t.sim().objects())
        .filter(|o| o.illusion_of == Some(disciple))
        .map(|o| o.id)
        .collect();
    assert_eq!(illusions.len(), 4, "four illusions");
    let at = |n: ObjectId| t.sim().object(n).expect("on the map").pos;
    let west = *illusions
        .iter()
        .find(|&&n| at(n).x < at(disciple).x)
        .expect("one to the west");
    let stands = |t: &TestSim, n: ObjectId| t.sim().object(n).is_some_and(sc_sim::shroud::stands_channelling);
    let channel = t.sim().tick() + 1;
    t.at(channel, P1, shroud(disciple));
    t.run_until(channel + 2);
    for n in illusions.iter().copied().chain([disciple]) {
        assert!(stands(&t, n), "{n:?} stands channelling before Suppress");
    }
    let c = cast_now(&mut t, pm, SUPPRESS);
    assert_eq!(
        buffs(&t, west),
        buff(SUPPRESS, c, SUPPRESS_TICKS),
        "the west illusion alone"
    );
    t.run_until(c + 2);
    assert!(stands(&t, west), "its mirror runs on as Suppress lands");
    t.run_until(c + SUPPRESS_TICKS + 8);
    for n in illusions.iter().copied().chain([disciple]) {
        assert!(stands(&t, n), "{n:?} still stands channelling after the status");
    }
    let stop = t.sim().tick() + 1;
    t.order_at(stop, P1, &[disciple], OrderKind::Stop, false);
    t.run_until(stop + 4);
    assert!(!stands(&t, disciple), "the Disciple stopped");
    assert!(!stands(&t, west), "its mirror ends with the parent's channel");
}
