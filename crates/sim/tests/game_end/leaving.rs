//! Leaving a game is a defeat (`core/game_rules.md > End of Game`, with `> On Defeat`): the leaver is defeated in the
//! tick of the leave, structures or not, and the usual results follow. Their units and buildings become neutral
//! (the buildings: Placeholder (not in the design), `sim/abandon.rs`).

use super::*;

fn leave(t: &mut TestSim, tick: Tick, player: PlayerId) {
    t.at(tick, player, Command::Leave);
}

fn validate_leave(t: &TestSim, player: PlayerId) -> Result<(), Reject> {
    t.sim().validate(&sc_sim::PlayerCommand {
        player,
        command: Command::Leave,
    })
}

/// In a 1v1 the leaver is defeated in the tick of the leave, and the other player wins in it: the defeat, then the
/// end. The leaver's units and buildings are neutral after, the Barracks' queue refunded with its cancel and nothing
/// neutral left producing; the leaver's are left on the map.
#[test]
fn a_leaver_is_defeated_and_the_other_player_wins() {
    let mut t = ScenarioBuilder::new(&flat(24, 12))
        .spawn(ObjectKind::Generator, Some(P1), tile(1, 1)) // 1
        .spawn(ObjectKind::Generator, Some(P2), tile(20, 1)) // 2
        .spawn(ObjectKind::Barracks, Some(P2), tile(18, 6)) // 3
        .spawn(PK, Some(P2), SpawnAt::Point(centre(14, 8))) // 4
        .start();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P2,
            crystals: 100,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t.at(
        2,
        P2,
        Command::Production {
            objects: vec![ObjectId(3)],
            command: ProductionCommand::Train(PK),
        },
    );
    t.run_until(5);
    assert_eq!(validate_leave(&t, P2), Ok(()));
    leave(&mut t, 6, P2);
    t.run_until(6);
    assert_eq!(defeated_at(&t, P2), Some(6));
    assert_eq!(
        t.sim().outcome(),
        Some(&Outcome {
            tick: 6,
            winners: vec![P1],
        })
    );
    assert_eq!(game_events(&t), [(6, defeated(P2)), (6, game_over(&[P1]))]);
    assert!(
        (t.sim().events().iter()).any(|e| matches!(e, SimEvent::ProductionCancelled { .. })),
        "the queue goes with its cancel"
    );
    for id in [2, 3, 4] {
        let o = t.sim().object(ObjectId(id)).unwrap();
        assert_eq!(o.owner, None, "{:?} is neutral", o.kind);
    }
    let barracks = t.sim().object(ObjectId(3)).unwrap();
    assert!(
        barracks.production.as_ref().is_none_or(|p| p.current().is_none()),
        "nothing neutral produces"
    );
    assert_eq!(t.sim().object(ObjectId(1)).unwrap().owner, Some(P1));
}

/// A player who never owned a structure is defeated too when they leave; the other wins.
#[test]
fn a_leaver_without_a_structure_is_defeated() {
    let mut t = ScenarioBuilder::new(&flat(24, 12))
        .spawn(ObjectKind::Generator, Some(P1), tile(1, 1)) // 1
        .spawn(PK, Some(P2), SpawnAt::Point(centre(14, 8))) // 2
        .start();
    leave(&mut t, 4, P2);
    t.run_until(5);
    assert_eq!(defeated_at(&t, P2), Some(4));
    assert_eq!(game_events(&t), [(4, defeated(P2)), (4, game_over(&[P1]))]);
    assert_eq!(t.sim().object(ObjectId(2)).unwrap().owner, None);
}

/// A defeated player's leave is refused, and so is any leave once the game is over: no second defeat, no other end.
#[test]
fn a_defeated_players_leave_and_a_leave_after_the_end_are_refused() {
    let mut t = three_way();
    t.debug_at(3, remove(3)).run_until(4);
    assert_eq!(validate_leave(&t, P3), Err(Reject::Defeated(P3)));
    leave(&mut t, 5, P3);
    t.run_until(5);
    assert_eq!(game_events(&t), [(3, defeated(P3))]);
    leave(&mut t, 6, P2);
    t.run_until(7);
    assert_eq!(
        game_events(&t),
        [(3, defeated(P3)), (6, defeated(P2)), (6, game_over(&[P1]))]
    );
    for player in [P1, P2, P3] {
        assert_eq!(validate_leave(&t, player), Err(Reject::GameOver));
    }
    leave(&mut t, 8, P1);
    t.run_until(8);
    assert_eq!(game_events(&t).len(), 3);
    assert_eq!(t.sim().outcome().unwrap().winners, [P1]);
}

/// Three players: one leaves, the game goes on, the two left play on (their orders accepted); a second leave in the
/// same tick counts once. Each leave defeats a player of a three-player game exactly as losing their buildings does.
#[test]
fn one_of_three_leaves_and_the_game_goes_on() {
    let mut t = three_way();
    leave(&mut t, 3, P1);
    leave(&mut t, 3, P1);
    t.run_until(4);
    assert_eq!(defeated_at(&t, P1), Some(3));
    assert_eq!(t.sim().outcome(), None);
    assert_eq!(game_events(&t), [(3, defeated(P1))]);
    for id in [1, 4, 5] {
        assert_eq!(t.sim().object(ObjectId(id)).unwrap().owner, None);
    }
    let order = sc_sim::PlayerCommand {
        player: P2,
        command: Command::Order {
            units: vec![ObjectId(6)],
            kind: OrderKind::Stop,
            queue: false,
        },
    };
    assert_eq!(t.sim().validate(&order), Ok(()));
    assert_eq!(validate_leave(&t, P3), Ok(()));
    t.run_until(30);
    assert_eq!(t.sim().outcome(), None, "the two left play on");
}
