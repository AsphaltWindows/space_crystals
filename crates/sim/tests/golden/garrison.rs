//! The Garrison's golden game (`factions/cults/structures/garrison.md`): Gunners inside
//! it against Agents and Grenadiers.

use sc_sim::network::Place;
use sc_sim::secs;

use super::*;

/// The Garrison (id 1), player 1's, on tiles (8, 5) to (9, 6), its door on side B, west.
const GARRISON: ObjectId = ObjectId(1);
/// The units that go in: four Gunners.
const INSIDE: [ObjectId; 4] = [ObjectId(2), ObjectId(3), ObjectId(4), ObjectId(5)];
/// Player 2's Grenadiers.
const GRENADIERS: [ObjectId; 2] = [ObjectId(10), ObjectId(11)];
/// The four go in at tick 1; player 2's units attack from this tick on, with everyone inside.
const ATTACK: Tick = secs(7.5);

/// Player 1 plays the Cults, player 2 the Syndicate.
fn cults_p1_syndicate_p2(builder: ScenarioBuilder) -> Scenario {
    let mut scenario = builder.build();
    scenario.setup.players[0].faction = Faction::Cults;
    scenario.setup.players[1].faction = Faction::Syndicate;
    scenario
}

/// Four Gunners of player 1's (ids 2–5) go into their Garrison (id 1) through its door; at [`ATTACK`] four Agents (12
/// tiles east of it) and two Grenadiers (17, five tiles behind them) of player 2's (ids 6–11), AttackMove onto it. The
/// four fire from its footprint (`combat::occupants`), 6 grid units off it (their 5, and `> Garrisoning`'s +1 grid unit
/// of Range), farther than the Grenadiers' 5 (Militants, at 3, would be outranged by them) and the Agents' 2, and kill
/// two Agents while it stands (ticks 372 and 468). The Grenadiers' blasts land on it and hurt no one inside
/// (`> Garrisoning > Protection`); one brings it down (tick 538), and the four come out alive and unhurt
/// (`Sim::evacuate`). The other two Agents shot at the Garrison from 119 and 124 su off its footprint (their Range of 2
/// measured along the line to its centre, `systems/combat.md > Range Measurement`), and stand inside the MinRange of 2
/// grid units of the two that come out east of it (2 and 3), which can't fire at them. The four fall to the
/// Agents' shots and the Grenadiers' blasts, each blast's share on a Gunner its round Silhouette's area of the circle
/// (`systems/combat.md > AoEDamage`): 2 and 3 first (ticks 632 and 684), then 5 and 4 (776 and 824). The two Agents,
/// down to 2 HP each, and both Grenadiers stand. Player 1's Storage (id 12), in a corner, keeps it in the game once the
/// Garrison is gone.
pub(crate) fn cults_garrison() -> Game {
    let mut builder =
        ScenarioBuilder::new(&open(28, 12)).spawn(ObjectKind::Garrison, Some(P1), SpawnAt::Tile(TilePos::new(8, 5)));
    let inside = [ObjectKind::Gunner; 4];
    for (y, kind) in [4, 5, 6, 7].into_iter().zip(inside) {
        builder = builder.spawn(kind, Some(P1), at(5, y));
    }
    for y in [4, 5, 6, 7] {
        builder = builder.spawn(ObjectKind::Agent, Some(P2), at(21, y));
    }
    for y in [5, 6] {
        builder = builder.spawn(ObjectKind::Grenadier, Some(P2), at(26, y));
    }
    builder = builder.spawn(ObjectKind::Storage, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)));
    Game {
        scenario: cults_p1_syndicate_p2(builder),
        commands: vec![
            (1, order(P1, 2..=5, OrderKind::Enter(GARRISON))),
            (ATTACK, order(P2, 6..=11, OrderKind::AttackMove(point(9, 6)))),
        ],
        script: None,
        end: secs(40.0),
        during: |tick, sim| {
            for held in sim.held() {
                let unit = &held.object;
                assert_eq!(held.place, Place::Building(GARRISON), "tick {tick}: #{}", unit.id.0);
                assert_eq!(unit.hp, unit.max_hp(), "tick {tick}: #{} is hurt inside", unit.id.0);
            }
            if tick == ATTACK {
                assert_eq!(sim.held_in(GARRISON).len(), 4, "the four went in");
            }
            let events = sim.events();
            if events
                .iter()
                .any(|e| matches!(e, SimEvent::Died { id, .. } if *id == GARRISON))
            {
                assert!(
                    events.iter().any(|e| matches!(e, SimEvent::Hit { attacker, target, .. }
                        if *target == GARRISON && GRENADIERS.contains(attacker))),
                    "tick {tick}: a Grenadier's blast brings the Garrison down"
                );
                let evacuated = events
                    .iter()
                    .filter(|e| matches!(e, SimEvent::Evacuated { .. }))
                    .count();
                assert_eq!(evacuated, 4, "tick {tick}: the four come out");
                for id in INSIDE {
                    let unit = sim.object(id).unwrap_or_else(|| panic!("#{} came out alive", id.0));
                    assert_eq!(unit.hp, unit.max_hp(), "tick {tick}: #{} came out unhurt", id.0);
                }
                assert!(units_of(sim, P2).len() < 6, "tick {tick}: they killed from inside");
            }
        },
        expect: |sim| {
            assert!(sim.object(GARRISON).is_none(), "the Garrison fell");
            let standing: Vec<ObjectId> = units_of(sim, P2).iter().map(|o| o.id).collect();
            assert_eq!(
                standing,
                [ObjectId(8), ObjectId(9), GRENADIERS[0], GRENADIERS[1]],
                "two Agents and the two Grenadiers stand"
            );
            let left: Vec<_> = INSIDE.into_iter().filter(|&id| sim.object(id).is_some()).collect();
            assert_eq!(left, [], "the four Gunners fall");
        },
    }
}
