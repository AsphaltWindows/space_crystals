//! The Bunker's golden game (`factions/gdo/structures/bunker.md`; `factions/gdo/units/field_engineer.md > Building`):
//! a Field Engineer builds it, and four Peacekeepers inside it fire on Agents until it falls.

use sc_sim::network::Place;
use sc_sim::{BuildingOrientation, DebugCommand, SimConfig};

use super::*;

/// The Field Engineer.
const ENGINEER: ObjectId = ObjectId(1);
/// The Peacekeepers that go in; the first raises its shield before.
const INSIDE: [ObjectId; 4] = [ObjectId(2), ObjectId(3), ObjectId(4), ObjectId(5)];
/// The Bunker, its site's id: the first after the spawns.
const BUNKER: ObjectId = ObjectId(11);
/// Its footprint's top-left tile: tiles (8, 5) to (9, 6), its door on side B, west.
const ORIGIN: TilePos = TilePos::new(8, 5);
/// The four go in from this tick, one every 60 ticks (queued at its door, side by side they give up), the Bunker built;
/// player 2's Agents attack from [`ATTACK`]; a debug command removes the Bunker at [`FALL`].
const ENTER: Tick = 420;
const ATTACK: Tick = 820;
const FALL: Tick = 1020;

/// Player 1 plays the GDO, player 2 the Syndicate, with debug commands on: one gives player 1 the Bunker's price, so
/// that the game is about the Bunker, not about mining.
fn gdo_p1_syndicate_p2(builder: ScenarioBuilder) -> Scenario {
    let mut scenario = builder.config(SimConfig::DEBUG).build();
    scenario.setup.players[0].faction = Faction::Gdo;
    scenario.setup.players[1].faction = Faction::Syndicate;
    scenario
}

/// Player 1's Field Engineer (id 1) builds a Bunker (id 11) at [`ORIGIN`] from tick 2, inside its site, and comes out
/// through the door. Its four Peacekeepers (ids 2–5) go in from [`ENTER`], 60 ticks apart; #2, its shield raised at
/// tick 2 (Shield Training given first, by a debug command: the Riot Shield's Tech gate), lowers it as it enters. At
/// [`ATTACK`] four Agents of player 2's (ids 6–9), 12 tiles east, AttackMove onto it, and the four shoot at them from
/// its footprint. At [`FALL`] the Bunker is removed, and the four come out alive inside its footprint. Player 1's
/// Generator (id 10), in the south-west corner, stands all game, so that the Bunker's fall doesn't defeat it
/// (`core/game_rules.md > Defeat Condition`).
pub(crate) fn gdo_bunker() -> Game {
    let mut builder = ScenarioBuilder::new(&open(28, 12)).spawn(ObjectKind::FieldEngineer, Some(P1), at(5, 9));
    for y in [3, 4, 5, 6] {
        builder = builder.spawn(PK, Some(P1), at(3, y));
    }
    for y in [4, 5, 6, 7] {
        builder = builder.spawn(ObjectKind::Agent, Some(P2), at(21, y));
    }
    builder = builder.spawn(ObjectKind::Generator, Some(P1), SpawnAt::Tile(TilePos::new(0, 10)));
    let p1 = |command| PlayerCommand { player: P1, command };
    let bank = p1(Command::Debug(DebugCommand::SetResources {
        player: P1,
        crystals: 100,
        supplies: 0,
        alloys: 0,
        essence: 0,
        flux: 0,
    }));
    let build = OrderKind::Build {
        kind: ObjectKind::Bunker,
        origin: ORIGIN,
        orientation: BuildingOrientation::default(),
    };
    let fall = p1(Command::Debug(DebugCommand::Remove { id: BUNKER }));
    Game {
        scenario: gdo_p1_syndicate_p2(builder),
        commands: vec![
            (1, bank),
            (2, order(P1, [1], build)),
            (2, grant(P1, Tech::ShieldTraining)),
            (2, shield([2], true)),
            (ENTER, order(P1, 2..=2, OrderKind::Enter(BUNKER))),
            (ENTER + 60, order(P1, 3..=3, OrderKind::Enter(BUNKER))),
            (ENTER + 120, order(P1, 4..=4, OrderKind::Enter(BUNKER))),
            (ENTER + 180, order(P1, 5..=5, OrderKind::Enter(BUNKER))),
            (ATTACK, order(P2, 6..=9, OrderKind::AttackMove(point(9, 6)))),
            (FALL, fall),
        ],
        script: None,
        end: FALL + 40,
        during: |tick, sim| {
            for held in sim.held() {
                let unit = &held.object;
                if held.place == Place::Building(BUNKER) && tick >= ATTACK {
                    assert_eq!(
                        unit.riot_shield().map_or(0, |s| s.up),
                        0,
                        "tick {tick}: #{} shielded",
                        unit.id.0
                    );
                }
            }
            if tick == ENTER {
                let bunker = sim.object(BUNKER).expect("built");
                assert!(!bunker.is_site(), "tick {tick}: complete");
                assert!(sim.object(ENGINEER).is_some(), "the Engineer came out");
                let pk = sim.object(INSIDE[0]).expect("on the map");
                assert!(pk.riot_shield().is_some_and(|s| s.up > 0), "#2's shield is up");
            }
            if tick == ATTACK {
                assert_eq!(sim.held_in(BUNKER).len(), 4, "the four went in");
            }
            if tick == FALL {
                let evacuated = (sim.events().iter())
                    .filter(|e| matches!(e, SimEvent::Evacuated { building, .. } if *building == BUNKER))
                    .count();
                assert_eq!(evacuated, 4, "tick {tick}: the four come out");
                for id in INSIDE {
                    assert!(sim.object(id).is_some(), "#{} came out alive", id.0);
                }
            }
        },
        expect: |sim| {
            assert!(sim.object(BUNKER).is_none(), "the Bunker fell");
            assert!(units_of(sim, P2).len() < 4, "they killed from inside");
            assert!(INSIDE.iter().all(|&id| sim.object(id).is_some()), "the four stand");
        },
    }
}
