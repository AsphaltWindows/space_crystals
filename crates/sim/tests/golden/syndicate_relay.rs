//! The Relay's golden game (`factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`,
//! `factions/syndicate/units/prism.md`): two deployed Laser Batteries relay through a chain of three Prisms, 7.5 grid
//! units apart, and the armed Prism at its end shoots a GDO Peacekeeper, each surge the sum of the Batteries' own,
//! one every 16 frames; then a Prism on the chain is destroyed, which ends the relay.

use std::cell::RefCell;

use sc_sim::{DebugCommand, SimConfig, secs};

use super::*;

/// Player 1's deployed Batteries (ids 1 and 2), 2 grid units apart; its Prisms (3 to 5) east of them along [`Y`], 7.5
/// grid units apart, the first 5 from the Batteries and the last the target; player 2's Peacekeeper (6), 5 grid units
/// past it, in the armed Prism's Range of 6.
const BATTERIES: [u32; 2] = [1, 2];
const PRISM_2: ObjectId = ObjectId(4);
const PRISM_3: ObjectId = ObjectId(5);
const PEACEKEEPER: ObjectId = ObjectId(6);
const Y: f32 = 960.0;
/// The Relay is given in tick 2, and the armed Prism's first surge lands at [`FIRST_SURGE`]; the middle Prism is
/// destroyed at [`BREAK`], which ends the relay in that tick.
const RELAY: Tick = 2;
const FIRST_SURGE: Tick = 9;
const BREAK: Tick = secs(3.75);
const END: Tick = secs(5.625);

/// The armed Prism's hits, (tick, target, damage), and the ticks in which the first Battery relays.
#[derive(Default)]
struct Seen {
    hits: Vec<(Tick, ObjectId, f32)>,
    relaying: Vec<Tick>,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
}

/// [`RELAY`]: both Batteries relay to the last Prism, which shoots the Peacekeeper, 2 × 18.6 a surge less its
/// PointArmor of 1, until it falls; [`BREAK`]: the middle Prism is destroyed, so no chain is left, the Batteries'
/// order ends and the last Prism is disarmed.
pub(crate) fn syndicate_relay() -> Game {
    let at = |x: f32, y: f32| SpawnAt::Point(Vec2::new(x, y));
    let mut builder = ScenarioBuilder::new(&open(48, 24))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::LaserBatteryDeployed, Some(P1), at(640.0, Y))
        .spawn(ObjectKind::LaserBatteryDeployed, Some(P1), at(640.0, Y + 128.0));
    for x in [960.0, 1440.0, 1920.0] {
        builder = builder.spawn(ObjectKind::Prism, Some(P1), at(x, Y));
    }
    builder = builder.spawn(PK, Some(P2), at(1920.0 + 320.0, Y));
    let destroy = PlayerCommand {
        player: P1,
        command: Command::Debug(DebugCommand::Remove { id: PRISM_2 }),
    };
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands: vec![
            (RELAY, order(P1, BATTERIES, OrderKind::Relay { prism: PRISM_3 })),
            (BREAK, destroy),
        ],
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                SEEN.set(Seen::default());
            }
            for e in sim.events() {
                if let SimEvent::Hit {
                    attacker,
                    target,
                    damage,
                    ..
                } = *e
                    && attacker == PRISM_3
                {
                    SEEN.with_borrow_mut(|seen| seen.hits.push((tick, target, damage)));
                }
            }
            if sim.object(ObjectId(1)).is_some_and(|o| o.relay.is_some()) {
                SEEN.with_borrow_mut(|seen| seen.relaying.push(tick));
            }
        },
        expect: |sim| {
            SEEN.with_borrow(|seen| {
                let relaying = (seen.relaying.first(), seen.relaying.last());
                assert_eq!(relaying, (Some(&RELAY), Some(&(BREAK - 1))), "relaying until the break");
                let hits = &seen.hits;
                assert_eq!(hits.len(), 3, "three surges fell the Peacekeeper: {hits:?}");
                assert_eq!(hits[0].0, FIRST_SURGE, "{hits:?}");
                assert_eq!(hits[1].0 - hits[0].0, 32, "a surge every 32 ticks (1 s): {hits:?}");
                for hit in hits {
                    assert_eq!(hit.1, PEACEKEEPER);
                    assert!(
                        (hit.2 - (2.0 * 18.566_355 - 1.0)).abs() < 0.01,
                        "the sum of both: {hits:?}"
                    );
                }
            });
            assert!(sim.object(PEACEKEEPER).is_none(), "the Peacekeeper falls");
            for id in BATTERIES {
                let o = sim.object(ObjectId(id)).expect("the Batteries live");
                assert!(o.relay.is_none(), "the relay ended");
                assert!(o.orders.as_ref().unwrap().current.is_none(), "and its order");
            }
            assert!(
                sim.object(PRISM_3).unwrap().attack.is_none(),
                "the last Prism is disarmed"
            );
        },
    }
}
