//! A defeated player's research (`core/game_rules.md > On Defeat`): a unit that turns neutral keeps the amounts it had
//! (`sc_sim::Object::kept_research`), in a save too.

use sc_sim::{GameSetup, Sim, Slot};

use super::*;

const P3: PlayerId = PlayerId(3);

/// In a 3-player game, research Enhanced Constitution Level 1, augment a Militant, and get defeated: the neutral
/// Militant keeps its MaxHP (+40) and HP. The game has three players so that the defeat doesn't end it: player 2's
/// Temple (1), six Recruits of theirs inside, completes Enhanced Constitution Level 1 and Improved Metabolism Level 1,
/// and their Enhanced Constitution Militant, at full HP, goes from 65/65 to 85/85 (+4 Constitution), their Improved
/// Metabolism one from 35/35 to 25/25 (−2), walking at 7.2 su a tick. Their Temple, their last structure, destroyed,
/// they are defeated in that tick, and their units turn neutral with the research they had: the first Militant stays at
/// 85/85, the second at 25/25 and 7.2 su a tick, stopped where it walked in that tick; the Plain Recruits evacuated
/// from
/// the Temple, which no research changes, keep none. A save of the game loads with it. Players 1 and 3, each with a
/// Storage, play on.
#[test]
fn a_defeated_players_units_keep_their_research_when_they_turn_neutral() {
    let builder = cults(&flat(30, 22))
        .spawn(TEMPLE, Some(P2), tile(12, 10)) // 1
        .spawn(ObjectKind::Storage, Some(P1), tile(2, 2)); // 2
    let mut scenario = builder.build();
    scenario.map.slots.push(Slot::new(TilePos::new(26, 18)));
    scenario.setup = GameSetup::default_for(&scenario.map);
    for player in &mut scenario.setup.players {
        player.faction = Faction::Cults;
    }
    let mut t = TestSim::new(scenario);
    t.without_auto_targeting();
    let spawn = DebugCommand::Spawn {
        kind: ObjectKind::Storage,
        owner: Some(P3),
        at: tile(26, 18),
        orientation: BuildingOrientation::default(),
    };
    t.debug_at(1, spawn); // 3
    t.debug_at(1, crystals(P2, BANK));
    run_checked(&mut t, 1);
    let first = next_id(&t);
    for i in 0..6 {
        t.spawn_unit_at(2, RECRUIT, P2, Vec2::new(1150.0, 656.0 + 32.0 * i as f32));
    }
    let staff: Vec<ObjectId> = (0..6).map(|i| id(first + i)).collect();
    let (militant, walker) = (id(first + 6), id(first + 7));
    t.spawn_unit_at(2, MILITANT, P2, Vec2::new(1500.0, 300.0));
    t.spawn_unit_at(2, MILITANT, P2, Vec2::new(60.0, 1300.0));
    run_checked(&mut t, 2);
    set_augmentation(&mut t, 3, militant, RecruitKind::Constitution);
    set_augmentation(&mut t, 3, walker, RecruitKind::Metabolism);
    t.at(3, P2, enter(&staff, T1));
    run_checked(&mut t, 3);
    fill(&mut t, T1, 6);
    assert_eq!(hp(&t, militant), (65.0, 65.0));
    let start = t.sim().tick() + 1;
    t.at(start, P2, research(&[T1], EC1));
    t.at(start, P2, research(&[T1], IM1));
    run_checked(&mut t, start + L1_FRAMES / 3 - 1);
    assert_eq!(techs(&t, P2), [EC1, IM1]);
    assert_eq!(hp(&t, militant), (85.0, 85.0), "player 2's research");
    assert_eq!(hp(&t, walker), (25.0, 25.0));
    let walk = OrderKind::Move(Target::Point(Vec2::new(1850.0, 1300.0)));
    t.order_at(start + L1_FRAMES / 3, P2, &[walker], walk, false);
    let gone = start + L1_FRAMES / 3 + 20;
    remove_at(&mut t, gone, T1);
    run_checked(&mut t, gone - 1);
    let speed = |t: &TestSim| t.sim().object(walker).unwrap().max_speed(t.sim().research());
    assert_eq!(speed(&t), 7.2, "+4 Metabolism: 1.6 times the Recruit's 4.5");
    let was = t.sim().object(walker).unwrap().pos;
    run_checked(&mut t, gone);
    assert_eq!(t.sim().player(P2).unwrap().defeated_at, Some(gone));
    let moved = t.sim().object(walker).unwrap().pos.distance(was);
    // Its stride plays at its speed over its def's, 1.6 times, a tenth of its 72 su cycle a tick
    // (`systems/units.md > StrideMovement`): this tick, the 21st of its walk, starts its third cycle and covers 0.16 of
    // it, 11.52 su, to the nearest sixty-fourth of a su. At its def's speed the tick would cover 0.025 of the cycle,
    // 1.8 su.
    assert!((moved - 11.52).abs() <= 1.0 / 64.0, "it walked at its speed: {moved}");
    for unit in [militant, walker] {
        let o = t.sim().object(unit).expect("on the map");
        assert_eq!(
            (o.owner, o.kept_research),
            (None, Some(P2)),
            "neutral, with player 2's research"
        );
    }
    assert_eq!(hp(&t, militant), (85.0, 85.0), "it keeps its MaxHP (+40) and HP");
    assert_eq!(hp(&t, walker), (25.0, 25.0));
    assert_eq!(speed(&t), 7.2, "and its speed");
    let o = t.sim().object(walker).unwrap();
    assert!(
        o.orders.as_ref().is_some_and(|orders| orders.current.is_none()),
        "stopped"
    );
    for unit in staff {
        let o = t.sim().object(unit).expect("evacuated");
        assert_eq!((o.owner, o.kept_research, hp(&t, unit)), (None, None, (45.0, 45.0)));
    }
    run_checked(&mut t, gone + 20);
    assert_eq!(hp(&t, militant), (85.0, 85.0), "frozen");
    let saved = serde_json::to_string(t.sim()).unwrap();
    let loaded: Sim = serde_json::from_str(&saved).unwrap();
    assert_eq!(&loaded, t.sim(), "a save loads with it");
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    let o = loaded.object(militant).unwrap();
    assert_eq!(
        (o.kept_research, o.max_hp_with(loaded.research())),
        (Some(P2), Some(85.0))
    );
    assert_eq!(t.sim().outcome(), None, "players 1 and 3 play on");
    let [p1, p3] = [P1, P3].map(|p| t.sim().player(p).unwrap().defeated_at);
    assert_eq!((p1, p3), (None, None));
}

/// In a 3-player game of the Colonists, player 2 is granted Low-Latency Control: their Drone's top speed goes from 6
/// to 7.2 su a tick (`factions/colonists/structures/relay_array.md > Research > Low-Latency Control`), player 1's
/// stays at 6. Their Storage, their last structure, removed, they are defeated, and their Drone turns neutral with
/// their research and keeps 7.2; player 1's stays at 6.
#[test]
fn a_defeated_players_drone_keeps_low_latency_control_when_it_turns_neutral() {
    let builder = ScenarioBuilder::new(&flat(30, 22))
        .spawn(ObjectKind::Storage, Some(P2), tile(12, 10)) // 1
        .spawn(ObjectKind::Storage, Some(P1), tile(2, 2)); // 2
    let mut scenario = builder.build();
    scenario.map.slots.push(Slot::new(TilePos::new(26, 18)));
    scenario.setup = GameSetup::default_for(&scenario.map);
    for player in &mut scenario.setup.players {
        player.faction = Faction::Colonists;
    }
    let mut t = TestSim::new(scenario);
    t.without_auto_targeting();
    let spawn = DebugCommand::Spawn {
        kind: ObjectKind::Storage,
        owner: Some(P3),
        at: tile(26, 18),
        orientation: BuildingOrientation::default(),
    };
    t.debug_at(1, spawn); // 3
    run_checked(&mut t, 1);
    let first = next_id(&t);
    let (theirs, mine) = (id(first), id(first + 1));
    t.spawn_unit_at(2, ObjectKind::Drone, P2, Vec2::new(500.0, 300.0));
    t.spawn_unit_at(2, ObjectKind::Drone, P1, Vec2::new(500.0, 500.0));
    t.grant_at(2, P2, Tech::LowLatencyControl);
    run_checked(&mut t, 2);
    let speed = |t: &TestSim, unit| t.sim().object(unit).unwrap().max_speed(t.sim().research());
    assert!(
        (speed(&t, theirs) - 7.2).abs() < 1e-4,
        "player 2's: {}",
        speed(&t, theirs)
    );
    assert!((speed(&t, mine) - 6.0).abs() < 1e-4, "player 1's");
    remove_at(&mut t, 3, id(1));
    run_checked(&mut t, 3);
    assert_eq!(t.sim().player(P2).unwrap().defeated_at, Some(3));
    let o = t.sim().object(theirs).expect("on the map");
    assert_eq!(
        (o.owner, o.kept_research),
        (None, Some(P2)),
        "neutral, with player 2's research"
    );
    assert!(
        (speed(&t, theirs) - 7.2).abs() < 1e-4,
        "it keeps its speed: {}",
        speed(&t, theirs)
    );
    assert!((speed(&t, mine) - 6.0).abs() < 1e-4, "player 1's as it was");
}

/// In a 3-player game of the Colonists, player 2 is granted Shield Generators 1 and 2 (`factions/colonists/structures/
/// fusion_core.md > Research`), and their Rifle Legionnaire is shot down to a few Shields by a Guard of player 1's,
/// which is then removed. Their Storage, their last structure, removed, they are defeated and the Legionnaire turns
/// neutral with their research (`core/game_rules.md > On Defeat`): it regenerates 6 Shields a second, not the 4 of an
/// object with no research behind it.
#[test]
fn a_defeated_players_unit_keeps_shield_generators_when_it_turns_neutral() {
    let builder = ScenarioBuilder::new(&flat(30, 22))
        .spawn(ObjectKind::Storage, Some(P2), tile(12, 10)) // 1
        .spawn(ObjectKind::Storage, Some(P1), tile(2, 2)); // 2
    let mut scenario = builder.build();
    scenario.map.slots.push(Slot::new(TilePos::new(26, 18)));
    scenario.setup = GameSetup::default_for(&scenario.map);
    for player in &mut scenario.setup.players {
        player.faction = Faction::Colonists;
    }
    let mut t = TestSim::new(scenario);
    t.without_auto_targeting();
    let spawn = DebugCommand::Spawn {
        kind: ObjectKind::Storage,
        owner: Some(P3),
        at: tile(26, 18),
        orientation: BuildingOrientation::default(),
    };
    t.debug_at(1, spawn); // 3
    run_checked(&mut t, 1);
    let first = next_id(&t);
    let (rifle, guard) = (id(first), id(first + 1));
    t.spawn_unit_at(2, ObjectKind::RifleLegionnaire, P2, Vec2::new(500.0, 500.0));
    t.spawn_unit_at(2, ObjectKind::Guard, P1, Vec2::new(700.0, 500.0));
    t.grant_at(2, P2, Tech::ShieldGeneratorsL1);
    t.grant_at(2, P2, Tech::ShieldGeneratorsL2);
    run_checked(&mut t, 2);
    t.order_at(3, P1, &[guard], OrderKind::Attack(rifle), false);
    let shields = |t: &TestSim| t.sim().object(rifle).unwrap().shields.unwrap();
    while shields(&t) > 3.0 {
        assert!(t.sim().tick() < 600, "the Guard shoots it down");
        step_checked(&mut t);
    }
    let gone = t.sim().tick() + 1;
    remove_at(&mut t, gone, guard);
    remove_at(&mut t, gone, id(1));
    run_checked(&mut t, gone);
    assert_eq!(t.sim().player(P2).unwrap().defeated_at, Some(gone));
    let o = t.sim().object(rifle).expect("on the map");
    assert_eq!(
        (o.owner, o.kept_research),
        (None, Some(P2)),
        "neutral, with their research"
    );
    let before = shields(&t);
    run_for(&mut t, 16);
    let per_second = 2.0 * (shields(&t) - before);
    assert!((per_second - 6.0).abs() < 0.01, "{per_second} Shields a second");
}
