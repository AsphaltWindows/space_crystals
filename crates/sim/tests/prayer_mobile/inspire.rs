//! Inspire (`factions/cults/units/prayer_mobile.md > Placeholder stats`,
//! `factions/cults/units/prayer_mobile.md > Abilities`), its speeds after the Augmentations'
//! (`systems/combat.md > AttackSpeed`).

use sc_sim::defs::AttackAttrs;
use sc_sim::{Augmentation, DebugCommand, Level, Levels, OrderKind, RecruitKind, Research, SpawnAt, Target, TilePos};

use super::*;

/// Unit `id`'s weapon now, its Augmentations' and its buffs' included (`combat::weapons`).
fn weapon(t: &TestSim, id: ObjectId) -> AttackAttrs {
    let o = t.sim().object(id).unwrap_or_else(|| panic!("no unit {id:?}"));
    sc_sim::combat::cycling_weapon(o, t.sim().research()).expect("armed")
}

/// A weapon's attack cycle: its AimDuration, FiringDuration, CooldownDuration and ReloadDuration, in ticks.
fn cycle(attrs: &AttackAttrs) -> u32 {
    attrs.aim_ticks + attrs.firing_ticks + attrs.cooldown_ticks + attrs.reload_ticks
}

/// The gaps between successive ticks of `ticks` that both fall in `from..=to`.
fn gaps(ticks: &[Tick], from: Tick, to: Tick) -> Vec<Tick> {
    let inside: Vec<Tick> = ticks
        .iter()
        .copied()
        .filter(|tick| (from..=to).contains(tick))
        .collect();
    inside.windows(2).map(|w| w[1] - w[0]).collect()
}

/// Inspire next to Recruits: they move and punch faster for 15 s. Player 1's Prayer-mobile (1) has two Recruits beside
/// it (2, 3) and a third (4) punching player 2's Storage (5) west of it, every 24 ticks
/// (`factions/cults/units/recruit.md`: Aim 4, Firing 16, Cooldown 2, Reload 2). With its 75, at the end of tick 1067,
/// it casts Inspire in tick 1068, and the two beside it walk east from then on, toward points 3800 su off, more than
/// the 3240 su of the 600 ticks measured: all three get the buff, until tick 1548, the vehicle none. Each walker walks
/// in strides (`systems/units.md > StrideMovement`), its cycle of 72 su (4.5 su a tick for 16 ticks) played 1.25 times
/// as fast to the end of tick 1547, a cycle in 12.8 ticks: any 64 ticks then cover five cycles, 360 su, 5.625 su a
/// tick; from tick 1548, a cycle of 16 ticks again, 72 su, 4.5 su a tick. The third punches every 19 ticks, 24 ÷ 1.25
/// rounded, while the buff lasts, and every 12 again once it is over.
#[test]
fn inspire_next_to_recruits_they_move_and_punch_faster_for_15_s() {
    let mut t = versus(Faction::Cults, 80, 20)
        .spawn(PRAYER_MOBILE, Some(P1), SpawnAt::Point(Vec2::new(1000.0, 640.0)))
        .spawn(RECRUIT, Some(P1), SpawnAt::Point(Vec2::new(1000.0, 540.0)))
        .spawn(RECRUIT, Some(P1), SpawnAt::Point(Vec2::new(1000.0, 740.0)))
        .spawn(RECRUIT, Some(P1), SpawnAt::Point(Vec2::new(880.0, 640.0)))
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(10, 9)))
        .start();
    t.without_auto_targeting();
    let (pm, walkers, puncher, storage) = (id(1), [id(2), id(3)], id(4), id(5));
    t.order_at(1, P1, &[puncher], OrderKind::Attack(storage), false);
    charge(&mut t, pm, 75);
    assert_eq!(t.sim().tick(), 1067);
    let c = t.sim().tick() + 1;
    let inspire = cast(&t, pm, INSPIRE);
    t.at(c, P1, inspire);
    for walker in walkers {
        let to = Vec2::new(4800.0, t.sim().object(walker).expect("beside it").pos.y);
        t.order_at(c, P1, &[walker], OrderKind::Move(Target::Point(to)), false);
    }
    let mut steps: Vec<(Tick, [f32; 2])> = Vec::new();
    let mut last = walkers.map(|walker| t.sim().object(walker).expect("on the map").pos);
    while t.sim().tick() < c + INSPIRE_TICKS + 120 {
        t.step();
        let now = walkers.map(|walker| t.sim().object(walker).expect("on the map").pos);
        steps.push((t.sim().tick(), [now[0].distance(last[0]), now[1].distance(last[1])]));
        last = now;
        if t.sim().tick() == c {
            for unit in [walkers[0], walkers[1], puncher] {
                assert_eq!(buffs(&t, unit), buff(INSPIRE, c, INSPIRE_TICKS), "{unit:?}");
            }
            assert_eq!(buffs(&t, pm), [], "not the vehicle");
        }
    }
    let end = c + INSPIRE_TICKS;
    // What each walker covers in the `ticks` ticks from `from` on.
    let walked = |from: Tick, ticks: Tick| {
        let window = steps.iter().filter(|&&(tick, _)| (from..from + ticks).contains(&tick));
        window.fold([0.0; 2], |sum, (_, step)| [sum[0] + step[0], sum[1] + step[1]])
    };
    for from in c..=end - 64 {
        assert_eq!(walked(from, 64), [360.0; 2], "the 64 ticks from {from}: five cycles");
    }
    for from in end..=t.sim().tick() - 16 {
        assert_eq!(walked(from, 16), [72.0; 2], "the 16 ticks from {from}: a cycle");
    }
    for unit in [walkers[0], walkers[1], puncher] {
        assert_eq!(buffs(&t, unit), [], "{unit:?}: over at {end}");
    }
    let punches = hits(&t, puncher, storage);
    let before = gaps(&punches, 0, c - 1);
    assert!(before.len() >= 30 && before.iter().all(|&gap| gap == 24), "{before:?}");
    let during = gaps(&punches, c + 24, end - 1);
    assert!(during.len() >= 14 && during.iter().all(|&gap| gap == 19), "{during:?}");
    let after = gaps(&punches, end + 24, t.sim().tick());
    assert!(after.len() >= 3 && after.iter().all(|&gap| gap == 24), "{after:?}");
}

/// The rest of Inspire's rules, read off the accessors (`Object::max_speed`, `combat::weapons`). Player 1's
/// Prayer-mobile (1) has round it a Militant (2), an Improved Metabolism Recruit (3), a Plain Recruit (4), player 2's
/// Recruit (5), its own Seeker (6), all within 4 grid units, and its own Recruit 260 su away (7), just outside them.
/// Its first cast buffs the Militant and its two Recruits within, until 15 s on:
/// - the Militant moves at 5.625 (4.5, its 144 su/s, times 1.25), 25% faster, and attacks faster too, as every infantry
///   unit does: its cycle of 16 (Aim 4, Firing 4, Cooldown 2, Reload 6) becomes 13, 16 ÷ 1.25 rounded;
/// - the Plain Recruit moves at 5.625, and its cycle of 24 becomes 19, its phases 3/13/2/1 (`systems/combat.md >
///   AttackSpeed`);
/// - the Improved Metabolism one (+2 increments, `factions/cults/augmentation.md`) moves at 5.85 (4.5 times 1.3), and
///   at 7.3125 inspired, the buff's factor after its own; its cycle of 18 becomes 15, 24 ÷ (1.3 × 1.25) rounded;
/// - player 2's Recruit, the Seeker, the vehicle itself and the Recruit outside the circle get nothing;
/// - at Improved Metabolism Level 2 (+6), the Recruit moves at 8.55 (4.5 times 1.9), and 10.6875 inspired; and an
///   Improved Metabolism Militant (8), armed, keeps its attack uninspired (`factions/cults/augmentation.md >
///   Increments`), and has the plain Militant's inspired one, the buff's factor alone.
///
/// A recast 160 ticks later, with 78.76 left (its 50 and 3/128 a tick since tick 0, less the first cast's 75),
/// restarts each buff for 15 s from it, one buff each, the speeds as they were: they outlast the first cast's 15 s, and
/// end with the second's.
#[test]
fn a_militant_moves_and_attacks_faster_too_and_a_recast_restarts_the_15_s() {
    let mut t = versus(Faction::Cults, 30, 20)
        .spawn(PRAYER_MOBILE, Some(P1), SpawnAt::Point(Vec2::new(800.0, 640.0)))
        .spawn(MILITANT, Some(P1), SpawnAt::Point(Vec2::new(800.0, 540.0)))
        .spawn(RECRUIT, Some(P1), SpawnAt::Point(Vec2::new(900.0, 640.0)))
        .spawn(RECRUIT, Some(P1), SpawnAt::Point(Vec2::new(700.0, 640.0)))
        .spawn(RECRUIT, Some(P2), SpawnAt::Point(Vec2::new(800.0, 740.0)))
        .spawn(ObjectKind::Seeker, Some(P1), SpawnAt::Point(Vec2::new(800.0, 840.0)))
        .spawn(RECRUIT, Some(P1), SpawnAt::Point(Vec2::new(1060.0, 640.0)))
        .spawn(MILITANT, Some(P1), SpawnAt::Point(Vec2::new(800.0, 440.0)))
        .start();
    t.without_auto_targeting();
    let (pm, militant, metabolism, plain, theirs, seeker, outside) = (id(1), id(2), id(3), id(4), id(5), id(6), id(7));
    let augmentation = Augmentation::of(RecruitKind::Metabolism);
    for (tick, id) in [(2, metabolism), (3, id(8))] {
        t.debug_at(tick, DebugCommand::SetAugmentation { id, augmentation });
    }
    let l2 = Research::at(Levels {
        constitution: Level::NoResearch,
        metabolism: Level::L2,
    });
    let at_l2 = |t: &TestSim, unit| {
        let o = t.sim().object(unit).expect("on the map");
        (o.max_speed(l2), sc_sim::combat::cycling_weapon(o, l2).expect("armed"))
    };
    charge(&mut t, pm, 150);
    let bare = |t: &TestSim, unit| (top_speed(t, unit), weapon(t, unit));
    let (militant_before, metabolism_before, plain_before) =
        (bare(&t, militant), bare(&t, metabolism), bare(&t, plain));
    assert_eq!(militant_before.0, 4.5);
    assert_eq!((metabolism_before.0, cycle(&metabolism_before.1)), (5.85, 18));
    assert_eq!(at_l2(&t, metabolism).0, 8.55);
    assert_eq!(
        at_l2(&t, id(8)).1,
        militant_before.1,
        "an armed unit's attack as it was"
    );
    assert_eq!(
        (plain_before.0, cycle(&plain_before.1), plain_before.1.firing_ticks),
        (4.5, 24, 4)
    );

    let first = cast_now(&mut t, pm, INSPIRE);
    for unit in [militant, metabolism, plain, id(8)] {
        assert_eq!(buffs(&t, unit), buff(INSPIRE, first, INSPIRE_TICKS), "{unit:?}");
    }
    for unit in [pm, theirs, seeker, outside] {
        assert_eq!(buffs(&t, unit), [], "{unit:?}");
    }
    let inspired = |t: &TestSim| {
        assert_eq!(top_speed(t, militant), 5.625);
        let militant_now = weapon(t, militant);
        assert_eq!(
            (cycle(&militant_before.1), cycle(&militant_now)),
            (20, 16),
            "a Militant's cycle ÷ 1.25, rounded"
        );
        assert_eq!(
            (militant_now.damage, militant_now.range),
            (militant_before.1.damage, militant_before.1.range)
        );
        assert_eq!(top_speed(t, metabolism), 7.3125, "5.85 × 1.25");
        assert_eq!(at_l2(t, metabolism).0, 10.6875, "8.55 × 1.25");
        assert_eq!(at_l2(t, id(8)).1, militant_now, "an armed unit's: Inspire's alone");
        assert_eq!(cycle(&weapon(t, metabolism)), 15, "24 ÷ 1.625, rounded");
        let plain_now = weapon(t, plain);
        assert_eq!(top_speed(t, plain), 5.625);
        assert_eq!(
            AttackAttrs {
                aim_ticks: 3,
                firing_ticks: 3,
                cooldown_ticks: 10,
                reload_ticks: 3,
                ..plain_before.1
            },
            plain_now,
            "every phase scales"
        );
        assert_eq!(
            (top_speed(t, pm), top_speed(t, seeker), top_speed(t, theirs)),
            (7.5, 9.0, 4.5)
        );
    };
    inspired(&t);

    t.run_until(first + 159);
    assert_eq!(
        energy(&t, pm),
        50 * ONE + (first + 159) * A_TICK - 75 * ONE,
        "50 and every tick's 3/128, less 75"
    );
    let second = cast_now(&mut t, pm, INSPIRE);
    assert_eq!(second, first + 160);
    for unit in [militant, metabolism, plain] {
        assert_eq!(
            buffs(&t, unit),
            buff(INSPIRE, second, INSPIRE_TICKS),
            "{unit:?}: restarted"
        );
    }
    inspired(&t);
    t.run_until(first + INSPIRE_TICKS);
    inspired(&t);
    t.run_until(second + INSPIRE_TICKS - 2);
    inspired(&t);
    t.run_until(second + INSPIRE_TICKS - 1); // its last tick
    for unit in [militant, metabolism, plain] {
        assert_eq!(buffs(&t, unit), [], "{unit:?}: over 15 s after the recast");
    }
    assert_eq!(
        (bare(&t, militant), bare(&t, metabolism), bare(&t, plain)),
        (militant_before, metabolism_before, plain_before)
    );
}
