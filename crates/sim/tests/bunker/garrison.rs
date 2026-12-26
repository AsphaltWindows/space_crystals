//! The Bunker's garrison (`factions/gdo/structures/bunker.md > Garrison`): who goes in and how, the Peacekeeper's
//! shield, the occupants' fire, their protection, and Eject All.

// The rules every garrison shares: `systems/mechanics/garrisoning.md`.

use sc_sim::{Ability, HoldCommand, Target};

use super::*;

const PEACEKEEPER: ObjectKind = ObjectKind::Peacekeeper;
/// The Bunker of [`bunker`].
const B: ObjectId = ObjectId(3);
/// The Peacekeeper's Range, grid units (`factions/gdo/units/peacekeeper.md > AttackAttributes`).
const RANGE: f32 = 3.0;

/// [`gdo_with`] `auto_targeting`, with player 1's complete Bunker ([`B`]) at [`ORIGIN`], then `more`.
fn bunker(auto_targeting: bool, more: impl FnOnce(ScenarioBuilder) -> ScenarioBuilder) -> TestSim {
    gdo_with(auto_targeting, |s| {
        more(s.spawn(BUNKER, Some(P1), SpawnAt::Tile(ORIGIN)))
    })
}

/// `n` of player 1's Peacekeepers in a column west of the door, 32 su apart, the first 60 su off it.
fn column(s: ScenarioBuilder, n: usize) -> ScenarioBuilder {
    (0..n).fold(s, |s, i| {
        let at = DOOR - Vec2::new(60.0 + 32.0 * i as f32, 0.0);
        s.spawn(PEACEKEEPER, Some(P1), SpawnAt::Point(at))
    })
}

/// Ids `first`, `first + 1`, ... `n` of them.
fn ids(first: u32, n: u32) -> Vec<ObjectId> {
    (first..first + n).map(id).collect()
}

fn enter(units: &[ObjectId]) -> Command {
    order(units, OrderKind::Enter(B))
}

/// The Enters that failed so far, as `(unit, full)`.
fn failed(t: &TestSim) -> Vec<(ObjectId, bool)> {
    (t.events().iter())
        .filter_map(|(_, e)| match e {
            SimEvent::EnterFailed { unit, full, .. } => Some((*unit, *full)),
            _ => None,
        })
        .collect()
}

/// `units` ordered into [`B`] now; stepped until they are all in.
fn fill(t: &mut TestSim, units: &[ObjectId]) {
    let now = t.sim().tick() + 1;
    t.at(now, P1, enter(units));
    step_until(t, 600, "all in", |t| inside(t, B).len() == units.len());
}

/// Player 2's Peacekeeper at `at`, holding, and player 1's spotter, an unarmed Field Engineer, 2 grid units beyond it
/// from the Bunker, holding, spawned at `tick`: the target's id. `queued` is the number of units already queued to
/// spawn, which take the ids before it.
fn target(t: &mut TestSim, tick: Tick, at: Vec2, queued: u32) -> ObjectId {
    let first = (t.sim().objects().map(|o| o.id.0))
        .chain(t.sim().held().map(|h| h.object.id.0))
        .max()
        .unwrap_or(0)
        + 1
        + queued;
    t.spawn_unit_at(tick, PEACEKEEPER, P2, at);
    t.spawn_unit_at(tick, ENGINEER, P1, at + (at - CENTRE).normalize() * 2.0 * GU);
    t.order_at(tick + 1, P2, &[id(first)], OrderKind::Hold, false);
    t.order_at(tick + 1, P1, &[id(first + 1)], OrderKind::Hold, false);
    id(first)
}

/// The shots at `target` so far, as `(attacker, from)`.
fn shots_at(t: &TestSim, at: ObjectId) -> Vec<(ObjectId, Vec2)> {
    (t.events().iter())
        .filter_map(|(_, e)| match *e {
            SimEvent::Attacked {
                attacker, target, from, ..
            } if target == at => Some((attacker, from)),
            _ => None,
        })
        .collect()
}

/// How far up the shield of unit `o` is, if it has one.
fn shield_up(o: &sc_sim::Object) -> u32 {
    o.riot_shield().map_or(0, |shield| shield.up)
}

/// `> Garrison`: four Peacekeepers, right-clicked onto the Bunker, go in through door B; a fifth finds it full and
/// idles; a Syndicate Guard is no GDO infantry: its right-click doesn't enter, and an Enter is refused.
#[test]
fn four_peacekeepers_go_in_through_the_door_and_a_fifth_and_a_guard_are_refused() {
    let mut t = bunker(false, |s| {
        column(s, 5).spawn(ObjectKind::Guard, Some(P1), SpawnAt::Point(Vec2::new(700.0, 860.0)))
    });
    let (units, guard) = (ids(4, 5), id(9));
    for &unit in &units {
        assert_eq!(
            t.sim().default_order(unit, Target::Object(B)),
            Some(OrderKind::Enter(B)),
            "{unit:?}"
        );
    }
    assert_ne!(
        t.sim().default_order(guard, Target::Object(B)),
        Some(OrderKind::Enter(B))
    );
    assert!(validate(&t, P1, enter(&[guard])).is_err());
    t.at(2, P1, enter(&units));
    step_until(&mut t, 600, "the fifth is refused", |t| !failed(t).is_empty());
    assert_eq!(inside(&t, B), units[..4], "the first four, in the order they came");
    assert_eq!(failed(&t), [(units[4], true)], "for want of room");
    for &unit in &units[..4] {
        let at = t.sim().held_unit(unit).expect("inside").object.pos;
        assert!(
            at.x + HALF.x <= DOOR.x + 8.0 && (at.y - DOOR.y).abs() <= HALF.y + 8.0,
            "{unit:?} in at {at}"
        );
    }
    assert!(idle(&t, units[4]));
}

/// `systems/controls/commands.md > Enter`: four Peacekeepers side by side, 64 su apart, 288 su west of the door, from
/// 160 su north of it to 32 south, the northmost shielded, and an idle Field Engineer on the door's stand spot (the
/// Bunker golden's spots), ordered in in one tick: all go in, none giving up, the Engineer making way.
///
/// Each one's tick is bounded by its walk, checked by hand: straight from where it stands to where its box is within
/// the entry reach of the door's spot (`Tunnel::entry_reach_su`), at its MaxSpeed (144 su a second, 4.5 su a tick) from
/// the order at tick 2: #7 and #8 270 su, 60 ticks; #6 284 su, 64; #5, shielded, 311 su at 2.25 su a tick, 139. None is
/// in before its walk is over (its stride's first part runs ahead of its average speed). Each one ahead of it at the
/// door, the Engineer on it and then each that goes in first, costs it at most 22 ticks: a step round it and back,
/// 96 su at 4.5 su a tick; #5 has none, the others in before its walk is over, and four ticks' grace for its turn.
#[test]
fn four_peacekeepers_side_by_side_ordered_in_together_all_go_in() {
    let mut t = bunker(false, |s| {
        let s = s.spawn(ENGINEER, Some(P1), SpawnAt::Point(DOOR - Vec2::new(HALF.x, 0.0)));
        (8..12).fold(s, |s, y| {
            s.spawn(PEACEKEEPER, Some(P1), SpawnAt::Point(TilePos::new(7, y).center()))
        })
    });
    let units = ids(5, 4);
    // `factions/gdo/units/peacekeeper.md > Riot Shield`: its Tech gate.
    t.grant_at(2, P1, sc_sim::Tech::ShieldTraining)
        .ability_at(2, P1, &units[..1], Ability::RiotShield { raise: true });
    t.at(2, P1, enter(&units));
    run_for(&mut t, 3);
    step_until(&mut t, 600, "each one in, or standing", |t| {
        (units.iter()).all(|&unit| t.sim().held_unit(unit).is_some() || idle(t, unit))
    });
    let went_in: Vec<(ObjectId, Tick)> = (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::EnteredBuilding { unit, building } if building == B => Some((unit, *tick)),
            _ => None,
        })
        .collect();
    assert_eq!(failed(&t), [], "none gives up; in: {went_in:?}");
    let short: Vec<_> = (units.iter())
        .filter_map(|&unit| Some((unit, t.sim().object(unit)?.pos)))
        .collect();
    assert_eq!(short, [], "each one in; in: {went_in:?}");
    // Each one's walk in ticks and the units ahead of it at the door (the test's doc).
    for (unit, walk, ahead) in [
        (units[3], 60, 1),
        (units[2], 60, 2),
        (units[1], 64, 3),
        (units[0], 139, 0),
    ] {
        let bounds = walk..=4 + walk + 4 + 22 * ahead;
        let tick = (went_in.iter()).find(|&&(u, _)| u == unit).map(|&(_, tick)| tick);
        assert!(
            tick.is_some_and(|tick| bounds.contains(&tick)),
            "{unit:?} in at {tick:?}, not in {bounds:?}; in: {went_in:?}"
        );
    }
}

/// `> Garrison`, its entry rule: a shielded Peacekeeper lowers its shield as it goes in, by the normal toggle, fires
/// from inside, and comes out unshielded.
#[test]
fn a_shielded_peacekeeper_lowers_its_shield_inside_fires_and_comes_out_unshielded() {
    let mut t = bunker(true, |s| column(s, 1));
    let pk = id(4);
    // `factions/gdo/units/peacekeeper.md > Riot Shield`: its Tech gate.
    t.grant_at(2, P1, sc_sim::Tech::ShieldTraining)
        .ability_at(2, P1, &[pk], Ability::RiotShield { raise: true });
    step_until(&mut t, 120, "raised", |t| {
        t.sim().object(pk).is_some_and(|o| shield_up(o) > 0)
    });
    run_for(&mut t, 40);
    let raised = shield_up(t.sim().object(pk).expect("out"));
    assert!(raised > 1, "raised: {raised}");
    fill(&mut t, &[pk]);
    let held_up = |t: &TestSim| shield_up(&t.sim().held_unit(pk).expect("inside").object);
    let entered = t.sim().tick();
    step_until(&mut t, 120, "lowered inside", |t| held_up(t) == 0);
    assert!(
        t.sim().tick() - entered + 1 >= raised,
        "the toggle's frames, not at once"
    );
    let now = t.sim().tick() + 1;
    let enemy = target(&mut t, now, Vec2::new(HI.x + 3.0 * GU + HALF.x, DOOR.y), 0);
    step_until(&mut t, 400, "it fires from inside", |t| !shots_at(t, enemy).is_empty());
    assert_eq!(inside(&t, B), [pk]);
    let now = t.sim().tick() + 1;
    t.at(
        now,
        P1,
        Command::Holding {
            objects: vec![B],
            command: HoldCommand::EjectAll,
        },
    );
    step_until(&mut t, 20, "out", |t| t.sim().object(pk).is_some());
    run_for(&mut t, 20);
    assert_eq!(shield_up(t.sim().object(pk).expect("out")), 0, "unshielded");
}

/// `> Garrison`, Weapons inside, Range bonus: each fires its own weapon from the Bunker's centre with 1 grid unit more
/// than its Range: four Peacekeepers (Range 3) reach 4 grid units from the centre, 3 from the footprint's edge (it is
/// 1 grid unit from the centre): they shoot a target 2.9 grid units off the footprint (3.9 from the centre to its
/// edge) and never one 3.1 off it (4.1).
#[test]
fn the_occupants_fire_their_own_weapons_with_the_bunkers_range_bonus_from_its_centre() {
    let mut t = bunker(true, |s| column(s, 4));
    let units = ids(4, 4);
    fill(&mut t, &units);
    let now = t.sim().tick() + 1;
    let near = target(&mut t, now, Vec2::new(HI.x + (RANGE - 0.1) * GU + HALF.x, DOOR.y), 0);
    target(
        &mut t,
        now + 1,
        Vec2::new(CENTRE.x, HI.y + (RANGE + 0.1) * GU + HALF.y),
        2,
    );
    let far = id(near.0 + 2);
    run_for(&mut t, 400);
    let shots = shots_at(&t, near);
    assert!(!shots.is_empty(), "the near one is shot");
    for (attacker, from) in shots {
        assert!(units.contains(&attacker), "{attacker:?}");
        assert_eq!(from, Vec2::new(HI.x, DOOR.y), "from the footprint's east edge");
    }
    assert_eq!(
        shots_at(&t, far),
        [],
        "never in range: {:?}",
        t.sim().object(far).map(|o| o.pos)
    );
    assert_eq!(inside(&t, B), units, "they fire from inside");
}

/// `systems/combat.md > Range Measurement`, Firing: the occupants measure from the Bunker's centre along the line to
/// the target's centre. Player 2's Barracks (3 × 2 tiles) stands 256 su east of the centre, the occupants' reach (4
/// grid units), at its nearest: head on, its centre level with the Bunker's, the line meets it there and they shoot
/// it; a tile lower, its top face level with the Bunker's centre, the line to its centre meets its west face about
/// 260 su off, and they never shoot it, though its nearest corner is just as far.
#[test]
fn the_occupants_measure_along_the_line_from_the_bunkers_centre_to_the_targets() {
    for (row, shot) in [(10, true), (11, false)] {
        let mut t = bunker(true, |s| {
            column(s, 4).spawn(ObjectKind::Barracks, Some(P2), tile(17, row)).spawn(
                ENGINEER,
                Some(P1),
                SpawnAt::Point(Vec2::new(1000.0, 560.0)),
            )
        });
        let barracks = (t.sim().objects())
            .find(|o| o.kind == ObjectKind::Barracks)
            .expect("on the map")
            .id;
        let shape = sc_sim::Shape::of(t.sim().object(barracks).unwrap());
        let from = sc_sim::Shape::of(t.sim().object(B).unwrap());
        assert_eq!(
            from.range_to(&shape),
            (RANGE + 1.0) * GU,
            "row {row}: its nearest point"
        );
        assert_eq!(from.line_range_to(&shape) > (RANGE + 1.0) * GU, !shot, "row {row}");
        let engineer = (t.sim().objects()).find(|o| o.kind == ENGINEER).unwrap().id;
        let now = t.sim().tick() + 1;
        t.order_at(now, P1, &[engineer], OrderKind::Hold, false);
        fill(&mut t, &ids(4, 4));
        run_for(&mut t, 200);
        assert!(
            t.sim().vision().sees(P1, t.sim().object(barracks).unwrap()),
            "row {row}: seen"
        );
        assert_eq!(!shots_at(&t, barracks).is_empty(), shot, "row {row}");
    }
}

/// `> Garrison`: no abilities from inside: a Rocketman's Target Lock is refused while it is in the Bunker.
#[test]
fn a_rocketman_inside_has_no_target_lock() {
    let mut t = bunker(false, |s| {
        s.spawn(
            ObjectKind::Rocketman,
            Some(P1),
            SpawnAt::Point(DOOR - Vec2::new(60.0, 0.0)),
        )
    });
    let now = t.sim().tick() + 1;
    let enemy = target(&mut t, now, Vec2::new(HI.x + 3.0 * GU + HALF.x, DOOR.y), 0);
    run_for(&mut t, 2);
    let lock = order(&[id(4)], OrderKind::TargetLock(enemy));
    assert_eq!(validate(&t, P1, lock.clone()), Ok(()), "on the map");
    fill(&mut t, &[id(4)]);
    assert!(validate(&t, P1, lock).is_err(), "inside");
}

/// `systems/mechanics/garrisoning.md`'s protection: no enemy can aim at an occupant, and they count toward Unit
/// Control while inside; the Bunker destroyed, they come out alive, all at once, inside its former footprint, idle.
#[test]
fn occupants_cant_be_targeted_count_toward_unit_control_and_come_out_alive_when_it_falls() {
    let mut t = bunker(false, |s| column(s, 4));
    let units = ids(4, 4);
    let used = |t: &TestSim| t.sim().army_cap(P1).expect("in the game").used;
    let before = used(&t);
    fill(&mut t, &units);
    assert_eq!(used(&t), before, "the same inside");
    let enemy = id(8);
    let now = t.sim().tick() + 1;
    t.spawn_unit_at(now, PEACEKEEPER, P2, DOOR - Vec2::new(64.0, 0.0));
    run_for(&mut t, 2);
    let p2 = |t: &TestSim, target| {
        let command = order(&[enemy], OrderKind::Attack(target));
        t.sim().validate(&PlayerCommand { player: P2, command })
    };
    for &unit in &units {
        assert!(p2(&t, unit).is_err(), "{unit:?}");
        assert_ne!(
            t.sim().default_order(enemy, Target::Object(unit)),
            Some(OrderKind::Attack(unit))
        );
    }
    assert_eq!(p2(&t, B), Ok(()));
    let gone = t.sim().tick() + 1;
    t.debug_at(gone, DebugCommand::Remove { id: B });
    run_for(&mut t, 1);
    let mut evacuated: Vec<ObjectId> = (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::Evacuated { unit, building } if building == B && *tick == gone => Some(unit),
            _ => None,
        })
        .collect();
    evacuated.sort();
    assert_eq!(evacuated, units, "everyone, at once");
    for &unit in &units {
        let o = t.sim().object(unit).expect("alive, on the map");
        assert!(
            o.pos.cmpge(LO + HALF).all() && o.pos.cmple(HI - HALF).all(),
            "{unit:?} at {}",
            o.pos
        );
        assert_eq!(o.hp, Some(75.0), "{unit:?}");
        assert!(idle(&t, unit));
    }
}

/// `> Garrison`, the panel's Eject All: everyone comes out at once, through the door, idle; then the empty Bunker
/// refuses it.
#[test]
fn eject_all_lets_everyone_out_through_the_door_at_once() {
    let mut t = bunker(false, |s| column(s, 4));
    let units = ids(4, 4);
    fill(&mut t, &units);
    let eject = Command::Holding {
        objects: vec![B],
        command: HoldCommand::EjectAll,
    };
    let now = t.sim().tick() + 1;
    t.at(now, P1, eject.clone());
    run_for(&mut t, 1);
    let mut out: Vec<ObjectId> = (t.events().iter())
        .filter_map(|(tick, e)| match e {
            SimEvent::LeftBuilding { unit, .. } if *tick == now => Some(*unit),
            _ => None,
        })
        .collect();
    out.sort();
    assert_eq!(out, units, "all four at once");
    assert_eq!(inside(&t, B), []);
    for &unit in &units {
        assert_eq!(t.sim().object(unit).expect("out").pos, DOOR, "{unit:?} at the door");
        assert!(idle(&t, unit));
    }
    assert_eq!(validate(&t, P1, eject), Err(Reject::NothingInside));
}
