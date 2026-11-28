//! The Vehicle Assembly's E (`factions/syndicate/structures/vehicle_assembly.md > Placeholder stats`: "**Laser
//! Battery** 200 SC, 400 f, 3", "(requires an Optics Lab)"; plan decision T100: trained into the Tunnel Network).

use sc_sim::network::Place;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{DebugCommand, ProductionCommand, TilePos};

use super::*;

const TUNNEL: ObjectId = ObjectId(1);
const ASSEMBLY: ObjectId = ObjectId(3);
const PRICE: u32 = 200;
const TRAINING: Tick = 400;
const BANK: u32 = 5000;

fn train() -> Command {
    Command::Production {
        objects: vec![ASSEMBLY],
        command: ProductionCommand::Train(BATTERY),
    }
}

/// A Tier 2 Tunnel (1), a Chemical Plant (2) and a Vehicle Assembly (3) of player 1's, with an Optics Lab (4) if
/// `lab`; 5000 Space Crystals.
fn base(lab: bool) -> TestSim {
    let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
    let mut b = ScenarioBuilder::new(&flat(40, 24))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Syndicate)
        .spawn(ObjectKind::Tunnel, Some(P1), tile(12, 10))
        .spawn(ObjectKind::ChemicalPlant, Some(P1), tile(16, 14))
        .spawn(ObjectKind::VehicleAssembly, Some(P1), tile(9, 7));
    if lab {
        b = b.spawn(ObjectKind::OpticsLab, Some(P1), tile(16, 10));
    }
    let mut t = b.start();
    t.without_auto_targeting();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: BANK,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t.debug_at(1, DebugCommand::SetTier { id: TUNNEL, tier: 2 });
    t.run_until(1);
    t
}

/// Without an Optics Lab the gate refuses E (`Reject::Requires`); with one it takes it, the 200 paid at the click and
/// the 3 Tunnel Space reserved, and 400 frames on the Battery comes into the network, at full HP and a full battery.
#[test]
fn the_vehicle_assembly_trains_a_battery_behind_an_optics_lab() {
    let t = base(false);
    assert_eq!(gate(&t, train()), Err(Reject::Requires(ObjectKind::OpticsLab)));
    let mut t = base(true);
    assert_eq!(gate(&t, train()), Ok(()));
    let start = t.sim().tick() + 1;
    t.at(start, P1, train());
    t.run_until(start);
    assert_eq!(t.sim().player(P1).unwrap().crystals, BANK - PRICE, "paid at the click");
    assert_eq!(t.sim().army_cap(P1).unwrap().used, 3, "its Tunnel Space");
    t.run_until(start + TRAINING - 2);
    let produced = |t: &TestSim| {
        t.events()
            .iter()
            .filter_map(|(tick, e)| match *e {
                SimEvent::UnitProduced { producer, unit } if producer == ASSEMBLY => Some((*tick, unit)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert!(produced(&t).is_empty(), "not before its 400 frames");
    t.step();
    let [(tick, unit)] = produced(&t)[..] else {
        panic!("one Battery: {:?}", produced(&t));
    };
    assert_eq!(tick, start + TRAINING - 1);
    let held = t.sim().held_unit(unit).expect("in the network");
    assert_eq!(held.place, Place::Network);
    assert_eq!((held.object.kind, held.object.hp), (BATTERY, Some(220.0)));
    assert_eq!(energy::of(&held.object), Some((100.0, 100.0)), "a full battery");
}
