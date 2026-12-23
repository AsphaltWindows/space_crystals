//! The Laser Battery's golden game (`factions/syndicate/units/laser_battery.md`,
//! `factions/syndicate/structures/vehicle_assembly.md`): a Tier 2 Tunnel's Vehicle Assembly trains
//! a
//! Laser Battery behind an Optics Lab, which comes out of the Tunnel Network and surges at a GDO Factory until its
//! battery is empty, stops and charges, Amplifies, deploys, and shoots down a Sparrow.

use std::cell::RefCell;

use sc_sim::{DebugCommand, SimConfig, TunnelCommand, energy};

use super::*;

/// Player 1's Tunnel (id 1), unturned on tiles (12, 10) to (15, 13); its Optics Lab (id 2) on (16, 14), the Battery's
/// TechPrerequisite; its Vehicle Assembly (id 3) on (9, 7). Player 2's Factory (id 4) on tiles (14, 5) to (16, 7),
/// north of Side A, within 8 grid units of the exit; its Sparrow (id 5) east of it.
const TUNNEL: ObjectId = ObjectId(1);
const ASSEMBLY: ObjectId = ObjectId(3);
const FACTORY: ObjectId = ObjectId(4);
const SPARROW: ObjectId = ObjectId(5);
const SPARROW_AT: Vec2 = Vec2::new(2200.0, 300.0);
/// Where it is sent, east of the spot the Battery deploys on, and where the Battery waits, out of the Factory's reach.
const SPARROW_TO: Vec2 = Vec2::new(1000.0, 760.0);
const WAIT_AT: Vec2 = Vec2::new(926.0, 1100.0);
/// Player 2's second Factory (id 6) on (30, 18), far from the fight, keeps player 2 in the game once the Battery has
/// destroyed the first. The Battery (id 7), queued in tick 2 (400 frames), finished in tick 401 and ejected the tick
/// after.
const BATTERY: ObjectId = ObjectId(7);
const TRAIN: Tick = 2;
const DONE: Tick = TRAIN + 799;
const EJECT: Tick = DONE + 1;
/// It attacks the Factory, surging until its battery is empty (19 normal surges, one of 16.6 as the battery runs
/// down, and surges of 10.7 after it; the first normal surge at tick 810, before the order, from the Battery's own
/// acquisition, its Range 512, the second at 842, 32 ticks on; it then drives off its exit path and acquires nothing
/// until the order at tick 882, whose first surge is at 901: the 59 ticks from 842 to 901 hold 27 more than the
/// 32 between surges, and the battery, which falls 5 a second whether it surges or not, loses a surge to them), and
/// drives out of range
/// when it is, to charge for 16 s; it Amplifies (its surge uses all it holds), attacks again, and deploys, the Attack
/// given to the deploying Battery held for the Sparrow.
const ATTACK: Tick = EJECT + 80;
const STOP: Tick = ATTACK + 690;
const AMPLIFY: Tick = STOP + 520;
const ATTACK_AGAIN: Tick = AMPLIFY + 1;
/// The Battery deploys once its surges at the Factory have destroyed it: the amplified surge at tick 1089, then one of
/// 10.7 every 16 ticks, the fourth, at tick 1153, the one that leaves it dead.
const DEPLOY: Tick = ATTACK_AGAIN + 240;
const SHOOT_DOWN: Tick = DEPLOY + 40;
const SEND: Tick = DEPLOY - 60;
const DEPLOYED: Tick = DEPLOY + 96;
/// The game's last tick.
const END: Tick = DEPLOYED + 280;

/// The Battery's hits so far: (tick, target, damage, its kind then).
#[derive(Default)]
struct Seen {
    hits: Vec<(Tick, ObjectId, f32)>,
    deployed_at: Option<Tick>,
    least_charge: Option<f32>,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
}

fn player(command: Command) -> PlayerCommand {
    PlayerCommand { player: P1, command }
}

/// Player 1 (the Syndicate) has a Tunnel set to Tier 2 and 200 Space Crystals by debug commands in tick 1, an Optics
/// Lab and a Vehicle Assembly; player 2 (the GDO), a Factory and a Sparrow. The Assembly trains a Laser Battery at
/// [`TRAIN`]; it comes out of the Tunnel's Side A at [`EJECT`] with a full battery. [`ATTACK`]: it attacks the
/// Factory, 18.6 a surge every 16 frames, its battery falling 5 a second until it is empty, where each surge deals
/// 11.7. [`STOP`]: it drives out of range, and charges for 16 s; at [`AMPLIFY`] its next surge, on [`ATTACK_AGAIN`]'s
/// Attack, uses the
/// whole battery. [`DEPLOY`]: it deploys (48 frames, charging on), the Attack on the Sparrow given at [`SHOOT_DOWN`]
/// held: once deployed, its 360° turret shoots the Sparrow down.
pub(crate) fn syndicate_lasers() -> Game {
    let builder = ScenarioBuilder::new(&open(40, 24))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(ObjectKind::Tunnel, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .spawn(ObjectKind::OpticsLab, Some(P1), SpawnAt::Tile(TilePos::new(16, 14)))
        .spawn(ObjectKind::VehicleAssembly, Some(P1), SpawnAt::Tile(TilePos::new(9, 7)))
        .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(14, 5)))
        .spawn(ObjectKind::Sparrow, Some(P2), SpawnAt::Point(SPARROW_AT))
        .spawn(ObjectKind::Factory, Some(P2), SpawnAt::Tile(TilePos::new(30, 18)));
    let bank = player(Command::Debug(DebugCommand::SetResources {
        player: P1,
        crystals: 200,
        supplies: 0,
        alloys: 0,
        essence: 0,
        flux: 0,
    }));
    let tier = player(Command::Debug(DebugCommand::SetTier { id: TUNNEL, tier: 2 }));
    let train = player(Command::Production {
        objects: vec![ASSEMBLY],
        command: ProductionCommand::Train(ObjectKind::LaserBattery),
    });
    let eject = player(Command::Tunnel {
        tunnel: TUNNEL,
        command: TunnelCommand::Eject {
            kind: ObjectKind::LaserBattery,
        },
    });
    let amplify = player(Command::Ability {
        units: vec![BATTERY],
        ability: Ability::Amplify,
    });
    let battery_order = |kind| order(P1, [BATTERY.0], kind);
    let commands = vec![
        (1, bank),
        (1, tier),
        (TRAIN, train),
        (EJECT, eject),
        (ATTACK, battery_order(OrderKind::Attack(FACTORY))),
        (STOP, battery_order(OrderKind::Move(Target::Point(WAIT_AT)))),
        (SEND, order(P2, [SPARROW.0], OrderKind::Move(Target::Point(SPARROW_TO)))),
        (AMPLIFY, amplify),
        (ATTACK_AGAIN, battery_order(OrderKind::Attack(FACTORY))),
        (
            DEPLOY,
            battery_order(OrderKind::VehicleDeploy {
                into: ObjectKind::LaserBatteryDeployed,
            }),
        ),
        (SHOOT_DOWN, battery_order(OrderKind::Attack(SPARROW))),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                SEEN.set(Seen::default());
            }
            for e in sim.events() {
                match *e {
                    SimEvent::UnitProduced { producer, unit } => {
                        assert_eq!((tick, producer, unit), (DONE, ASSEMBLY, BATTERY));
                    }
                    SimEvent::Hit {
                        attacker,
                        target,
                        damage,
                        ..
                    } if attacker == BATTERY => {
                        SEEN.with_borrow_mut(|seen| seen.hits.push((tick, target, damage)));
                    }
                    SimEvent::KindChanged { id, to, .. } => {
                        assert_eq!((id, to), (BATTERY, ObjectKind::LaserBatteryDeployed));
                        SEEN.with_borrow_mut(|seen| seen.deployed_at = Some(tick));
                    }
                    _ => {}
                }
            }
            if let Some(charge) = sim.object(BATTERY).and_then(energy::of) {
                SEEN.with_borrow_mut(|seen| {
                    seen.least_charge = Some(seen.least_charge.map_or(charge.0, |least| least.min(charge.0)));
                });
            }
        },
        expect: |sim| {
            SEEN.with_borrow(|seen| {
                // The Factory's PointArmor, 1, is taken off each surge.
                let on = |target| seen.hits.iter().filter(move |hit| hit.1 == target).collect::<Vec<_>>();
                let on_factory = on(FACTORY);
                let full = 18.566_355 - 1.0;
                let normal = on_factory.iter().filter(|hit| (hit.2 - full).abs() < 1e-3).count();
                assert_eq!(normal, 19, "19 normal surges while the battery lasts: {on_factory:?}");
                let small = 4.0 * libm::powf(5.0, 2.0 / 3.0) - 1.0;
                assert!(
                    on_factory.iter().any(|hit| (hit.2 - small).abs() < 0.02),
                    "11.7 once it is empty: {on_factory:?}"
                );
                assert!(
                    on_factory.iter().any(|hit| hit.0 > AMPLIFY && hit.2 > 40.0),
                    "the amplified surge: {on_factory:?}"
                );
                assert_eq!(seen.deployed_at, Some(DEPLOYED));
                let on_sparrow = on(SPARROW);
                assert!(on_sparrow.len() >= 3, "18.6 a surge at the Sparrow: {on_sparrow:?}");
                assert!(on_sparrow.iter().all(|hit| hit.0 > DEPLOYED), "only once deployed");
                let least = seen.least_charge.expect("a battery");
                assert!(least < 1.0, "the battery ran dry: {least}");
            });
            assert!(sim.object(SPARROW).is_none(), "the Sparrow is shot down");
            let battery = sim.object(BATTERY).expect("the Battery lives");
            assert_eq!(battery.kind, ObjectKind::LaserBatteryDeployed);
            assert!(sim.object(FACTORY).is_none(), "the first Factory is destroyed");
        },
    }
}
