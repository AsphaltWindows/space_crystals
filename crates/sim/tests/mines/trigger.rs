//! `factions/gdo/units/twister.md > Mines`: what sets a mine off, and its blast (`sc_sim::combat::mines`).

use super::*;

/// Player 1's mine (1) at [`HOME`], a Peacekeeper of its owner's (2) 40 su south, an enemy Drone (3) 40 su north and an
/// enemy Sparrow (4) over the mine. The Drone, a hover unit, drives across the mine and back: nothing happens. Then an
/// enemy Recruit (5) walks in from 200 su west: the mine's fuse is set, and 16 ticks later it blasts, 64 su round its
/// centre, and is gone; the Drone and the own Peacekeeper are hit, the Sparrow isn't.
#[test]
fn a_hover_drone_passes_and_a_recruit_sets_it_off() {
    let mut t = field(MINE, |builder| {
        (builder.spawn(ObjectKind::Peacekeeper, Some(P1), SpawnAt::Point(from_home(0.0, 40.0))))
            .spawn(ObjectKind::Drone, Some(P2), SpawnAt::Point(from_home(-200.0, -40.0)))
            .spawn(ObjectKind::Sparrow, Some(P2), SpawnAt::Point(HOME))
            .spawn(ObjectKind::Recruit, Some(P2), SpawnAt::Point(from_home(-200.0, 0.0)))
    });
    next(&mut t, P2, move_to(&[3], from_home(200.0, 0.0), false));
    next(&mut t, P2, move_to(&[3], from_home(0.0, -40.0), true));
    t.run(300);
    assert!(
        blasts(&t).is_empty() && object(t.sim(), 1).fuse.is_none(),
        "the Drone passes over"
    );
    assert!(
        t.pos(3).distance(from_home(0.0, -40.0)) < 32.0,
        "the Drone is back: {}",
        t.pos(3)
    );

    next(&mut t, P2, move_to(&[5], HOME, false));
    while object(t.sim(), 1).fuse.is_none() {
        assert!(t.sim().tick() < 1200, "never set off");
        t.step();
    }
    let set = t.sim().tick();
    assert_eq!(object(t.sim(), 1).fuse, Some(set + 16));
    t.run(15);
    assert!(blasts(&t).is_empty() && t.sim().object(id(1)).is_some(), "not yet");
    t.step();
    assert_eq!(blasts(&t), [(set + 16, HOME, 64.0, Some(id(1)))]);
    assert_eq!(died(&t, 1), Some(set + 16));
    t.step();
    assert!(t.sim().object(id(1)).is_none(), "gone");
    for (n, hit) in [(2, true), (3, true), (4, false)] {
        let hits = hits_on(&t, n);
        assert_eq!(hits.iter().any(|&(_, by, _)| by == id(1)), hit, "#{n}: {hits:?}");
    }
}

/// A column of enemy Twisters (2, 3, 4), 110 su apart, drives east at its top speed over player 1's mine (1): the lead
/// sets the fuse within 48 su, the mine blasts 16 ticks (0.5 s) later, and by then the lead has driven on 72 su past
/// it, mostly clear, while the vehicle behind it is under the blast and the third, 220 su back, is not hit at all
/// (`factions/gdo/units/twister.md > Mines`).
#[test]
fn a_column_sets_the_mine_off_and_the_vehicles_behind_the_lead_take_the_blast() {
    let mut t = field(MINE, |builder| {
        (0..3).fold(builder, |builder, k| {
            builder.spawn(
                TWISTER,
                Some(P2),
                SpawnAt::Point(from_home(-400.0 - 110.0 * k as f32, 0.0)),
            )
        })
    });
    next(&mut t, P2, move_to(&[2, 3, 4], from_home(900.0, 0.0), false));
    while object(t.sim(), 1).fuse.is_none() {
        assert!(t.sim().tick() < 1200, "never set off");
        t.step();
    }
    let set = t.sim().tick();
    assert!(
        t.pos(2).distance(HOME) <= 48.0 + 8.0,
        "the lead set it off from 48 su: {}",
        t.pos(2)
    );
    t.run(16);
    assert_eq!(blasts(&t).first().map(|b| b.0), Some(set + 16), "the fuse is 0.5 s");
    let damage = |n: u32| hits_on(&t, n).iter().map(|h| h.2).sum::<f32>();
    assert!(damage(3) > 0.0, "the second is under the blast");
    assert!(
        damage(2) < damage(3),
        "the lead is mostly clear: {} against {}",
        damage(2),
        damage(3)
    );
    assert_eq!(damage(4), 0.0, "the third is out of it");
}

/// A player whose only object is a mine has lost (`core/game_rules.md`): a mine isn't a structure.
#[test]
fn a_player_with_only_mines_left_is_defeated() {
    let mut t = field(MINE, |builder| {
        (builder.spawn(
            ObjectKind::Barracks,
            Some(P1),
            SpawnAt::Tile(sc_sim::TilePos::new(2, 2)),
        ))
        .spawn(
            ObjectKind::Barracks,
            Some(P2),
            SpawnAt::Tile(sc_sim::TilePos::new(30, 5)),
        )
    });
    let o = object(t.sim(), 1);
    assert!(
        t.sim().hidden_from(o, P2) && !t.sim().hidden_from(o, P1),
        "hidden from the enemy"
    );
    let tick = t.sim().tick() + 1;
    t.debug_at(tick, DebugCommand::Remove { id: id(2) });
    t.run(2);
    assert!(
        t.sim().player(P1).expect("in the game").is_defeated(),
        "only a mine left"
    );
    assert!(!t.sim().player(P2).expect("in the game").is_defeated());
}

/// A burrowed Subterranean Transport (2), of the Underground domain, drives across player 1's mine (1) and back:
/// nothing happens. A surfaced one (3) drives in, and the mine's fuse is set once its centre is within the radius.
#[test]
fn a_burrowed_transport_passes_and_a_surfaced_one_sets_it_off() {
    let mut t = field(MINE, |builder| {
        (builder.spawn(
            ObjectKind::SubterraneanTransportBurrowed,
            Some(P2),
            SpawnAt::Point(from_home(-200.0, 0.0)),
        ))
        .spawn(
            ObjectKind::SubterraneanTransport,
            Some(P2),
            SpawnAt::Point(from_home(0.0, -300.0)),
        )
    });
    next(&mut t, P2, move_to(&[2], from_home(200.0, 0.0), false));
    next(&mut t, P2, move_to(&[2], from_home(-200.0, 0.0), true));
    t.run(800);
    assert!(
        t.pos(2).distance(from_home(-200.0, 0.0)) < 32.0,
        "the burrowed Transport is back: {}",
        t.pos(2)
    );
    assert!(
        blasts(&t).is_empty() && object(t.sim(), 1).fuse.is_none(),
        "it passes under"
    );

    next(&mut t, P2, move_to(&[3], HOME, false));
    while object(t.sim(), 1).fuse.is_none() {
        assert!(t.sim().tick() < 2400, "never set off");
        t.step();
    }
    assert!(t.pos(3).distance(HOME) <= 48.0, "by its centre: {}", t.pos(3));
}

/// Area fire destroys a mine with no blast: ten of player 2's Grenadiers, 200 su round player 1's mine (1), throw at its
/// point (Attack Ground). Each grenade does the minimum damage (`systems/combat.md > MinimumDamage`) against its armour,
/// so its 30 HP take 60 grenades; then it is gone, with no blast of its own.
#[test]
fn grenadiers_destroy_a_mine_with_no_blast() {
    const GRENADIERS: u32 = 10;
    let mut t = field(MINE, |builder| {
        (0..GRENADIERS).fold(builder, |builder, i| {
            let angle = i as f32 * std::f32::consts::TAU / GRENADIERS as f32;
            let at = HOME + 200.0 * Vec2::from_angle(angle);
            builder.spawn(ObjectKind::Grenadier, Some(P2), SpawnAt::Point(at))
        })
    });
    let throwers: Vec<u32> = (2..2 + GRENADIERS).collect();
    next(&mut t, P2, order(&throwers, OrderKind::AttackGround(HOME), false));
    while died(&t, 1).is_none() {
        assert!(t.sim().tick() < 4000, "never destroyed");
        t.step();
    }
    let hits = hits_on(&t, 1);
    assert_eq!(hits.len(), 60, "{hits:?}");
    assert!(hits.iter().all(|&(_, _, damage)| damage == 0.5), "{hits:?}");
    t.run(40);
    assert!(t.sim().object(id(1)).is_none(), "gone");
    let own = blasts(&t).into_iter().filter(|&(_, _, _, by)| by == Some(id(1)));
    assert_eq!(own.count(), 0, "no blast");
}

/// The mine (1) sees a circle of 1 grid unit round it for its owner: its own tile and none two tiles away. An enemy
/// Drone (2), a hover unit, hovers by it and leaves: player 2 sees the mine's tile, never the mine, and keeps no record
/// of it.
#[test]
fn the_owner_sees_round_its_mine_and_the_enemy_never_sees_it() {
    let mut t = field(MINE, |builder| {
        builder.spawn(ObjectKind::Drone, Some(P2), SpawnAt::Point(from_home(-30.0, 0.0)))
    });
    let state = |t: &TestSim, player, x, y| t.sim().vision().state(player, sc_sim::TilePos::new(x, y));
    let unseen = |t: &TestSim| {
        let vision = t.sim().vision().player(P2).expect("in the game");
        let mine = object(t.sim(), 1);
        !t.sim().is_visible(P2, mine) && vision.record(id(1)).is_none() && vision.remembered_record(id(1)).is_none()
    };
    t.run(5);
    assert_eq!(state(&t, P1, 10, 15), VisibilityState::Visible);
    for (x, y) in [(12, 15), (8, 15), (10, 13), (10, 17)] {
        assert_ne!(state(&t, P1, x, y), VisibilityState::Visible, "({x}, {y})");
    }
    assert_eq!(state(&t, P2, 10, 15), VisibilityState::Visible);
    assert!(unseen(&t), "by it");
    next(&mut t, P2, move_to(&[2], from_home(-600.0, 0.0), false));
    for _ in 0..400 {
        t.step();
        assert!(unseen(&t), "tick {}", t.sim().tick());
    }
    assert_ne!(state(&t, P2, 10, 15), VisibilityState::Visible);
    assert!(object(t.sim(), 1).fuse.is_none());
}
