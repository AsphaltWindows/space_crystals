//! Kinds through the gate that no building trains: the burrowed Subterranean Transport, which the surfaced type's
//! Burrow makes (`tests/transport`), and the deployed Laser Battery, which its Deploy makes (`tests/laser_battery`).
//! No building trains the burrowed Transport, where the Hideout, the Vehicle Assembly and the Aerospace Assembly train
//! their units; no Tunnel ejects one, none being inside (an Enter surfaces it first); and the debug spawn makes one, an
//! object of its kind that moves when ordered to. A deployed Laser Battery, immobile by its def, stays where it is
//! when ordered to move, and its move ends.
//!
//! Every test runs under the invariants of `TestSim`.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    BuildingOrientation, Command, DebugCommand, Faction, MoveStatus, ObjectId, ObjectKind, OrderKind, PlayerCommand,
    PlayerId, ProductionCommand, Reject, SimConfig, SpawnAt, Target, TilePos, TunnelCommand, Vec2, gu,
};

const P1: PlayerId = PlayerId(1);

/// The unit types no building trains whose tests are here: the burrowed Transport, made by Burrow
/// (`factions/syndicate/units/subterranean_transport.md > Burrow (ability)`).
const UNTRAINED: [ObjectKind; 1] = [ObjectKind::SubterraneanTransportBurrowed];

/// Player 1's Tunnel in [`full_base`], on tiles (4, 8) to (7, 11), at Tier 3: its area is (0, 4) to (11, 15).
const T1: ObjectId = ObjectId(1);
/// Player 1's Hideout in [`full_base`], on tiles (8, 12) to (9, 13).
const H1: ObjectId = ObjectId(2);
/// Player 1's Vehicle Assembly in [`full_base`], a debug spawn: the Forge's prerequisite, and a producer of the
/// Assault Bike, the Shadebringer and the Subterranean Transport alone.
const VA: ObjectId = ObjectId(5);
/// Player 1's Aerospace Assembly in [`full_base`], a debug spawn, a producer of the Phantom and the Prism.
const AA: ObjectId = ObjectId(7);

fn flat(w: usize, h: usize) -> String {
    vec![".".repeat(w); h].join("\n")
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

fn spawn(kind: ObjectKind, at: SpawnAt) -> DebugCommand {
    DebugCommand::Spawn {
        kind,
        owner: Some(P1),
        at,
        orientation: BuildingOrientation::default(),
    }
}

/// What the gate says to player 1's `command` now (`Sim::validate`).
fn gate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

/// Player 1 plays the Syndicate on a flat 40 × 20 map with every prerequisite of the expansion and of the five units'
/// recipes, and 10 000 Space Crystals: the Tunnel [`T1`] at Tier 3 and the Hideout [`H1`], then, debug spawns
/// in its area from tick 1, which has run, an Optics Lab (3), a Chemical Plant (4), the Vehicle Assembly [`VA`], a
/// Forge (6), the Aerospace Assembly [`AA`], a Vault (8) and an Orbital Command (9). Auto-targeting is off.
fn full_base() -> TestSim {
    let mut t = ScenarioBuilder::new(&flat(40, 20))
        .faction(P1, Faction::Syndicate)
        .spawn(ObjectKind::Tunnel, Some(P1), tile(4, 8))
        .spawn(ObjectKind::Hideout, Some(P1), tile(8, 12))
        .start();
    t.without_auto_targeting();
    t.debug_at(1, DebugCommand::SetTier { id: T1, tier: 3 });
    let bank = DebugCommand::SetResources {
        player: P1,
        crystals: 10_000,
        supplies: 100,
        alloys: 0,
        essence: 0,
        flux: 0,
    };
    t.debug_at(1, bank);
    let prerequisites = [
        (ObjectKind::OpticsLab, tile(0, 4)),
        (ObjectKind::ChemicalPlant, tile(2, 4)),
        (ObjectKind::VehicleAssembly, tile(8, 4)),
        (ObjectKind::Forge, tile(0, 12)),
        (ObjectKind::AerospaceAssembly, tile(0, 6)),
        (ObjectKind::Vault, tile(4, 4)),
        (ObjectKind::OrbitalCommand, tile(6, 4)),
    ];
    for (kind, at) in prerequisites {
        t.debug_at(1, spawn(kind, at));
    }
    t.run_until(1);
    let kinds: Vec<ObjectKind> = t.sim().objects().map(|o| o.kind).collect();
    let mut expected = vec![ObjectKind::Tunnel, ObjectKind::Hideout];
    expected.extend(prerequisites.map(|(kind, _)| kind));
    assert_eq!(kinds, expected);
    assert_eq!(t.sim().object(VA).unwrap().kind, ObjectKind::VehicleAssembly);
    assert_eq!(t.sim().object(AA).unwrap().kind, ObjectKind::AerospaceAssembly);
    t
}

/// Producing (`core/tech_and_research.md > Tech Prerequisites > Unit Prerequisites`): no building trains the burrowed
/// Transport. Sent to the Hideout with the Vehicle Assembly and the Aerospace Assembly, with every recipe's
/// prerequisite and 10 000 Space Crystals, a Train of it is refused everywhere as no producer's recipe
/// ([`Reject::CannotProduce`]), where the Hideout takes the Guard's, the Vehicle Assembly the Assault Bike's, the
/// Shadebringer's and the Subterranean Transport's, and the Aerospace Assembly the Phantom's, the Specter's, behind the
/// Vault and the Chemical Plant, and the Prism's, behind the Orbital Command.
#[test]
fn no_building_trains_the_burrowed_transport() {
    let t = full_base();
    let train = |objects: Vec<ObjectId>, kind: ObjectKind| Command::Production {
        objects,
        command: ProductionCommand::Train(kind),
    };
    let every = vec![H1, VA, AA];
    assert_eq!(
        gate(&t, train(every.clone(), ObjectKind::Guard)),
        Ok(()),
        "the Hideout's Guard"
    );
    assert_eq!(
        gate(&t, train(every.clone(), ObjectKind::AssaultBike)),
        Ok(()),
        "the Vehicle Assembly's Assault Bike"
    );
    assert_eq!(
        gate(&t, train(every.clone(), ObjectKind::Shadebringer)),
        Ok(()),
        "the Vehicle Assembly's Shadebringer"
    );
    assert_eq!(
        gate(&t, train(every.clone(), ObjectKind::Phantom)),
        Ok(()),
        "the Aerospace Assembly's Phantom"
    );
    assert_eq!(
        gate(&t, train(vec![VA], ObjectKind::SubterraneanTransport)),
        Ok(()),
        "the Vehicle Assembly's Subterranean Transport"
    );
    assert_eq!(
        gate(&t, train(every.clone(), ObjectKind::Prism)),
        Ok(()),
        "the Aerospace Assembly's Prism"
    );
    assert_eq!(
        gate(&t, train(every.clone(), ObjectKind::Specter)),
        Ok(()),
        "the Aerospace Assembly's Specter"
    );
    for kind in UNTRAINED {
        assert_eq!(
            gate(&t, train(every.clone(), kind)),
            Err(Reject::CannotProduce(kind)),
            "{kind:?}"
        );
        assert_eq!(
            gate(&t, train(vec![VA], kind)),
            Err(Reject::CannotProduce(kind)),
            "{kind:?}"
        );
        assert_eq!(
            gate(&t, train(vec![AA], kind)),
            Err(Reject::CannotProduce(kind)),
            "{kind:?}"
        );
    }
}

/// `factions/syndicate/structures/hideout.md > Produces`: a Guard is trained in 10 seconds, 320 frames, from the tick
/// its Train is accepted (progress counts in that tick, as a Peacekeeper's does in `tests/production/queue.rs`).
#[test]
fn a_guard_comes_out_of_a_hideout_ten_seconds_after_it_is_queued() {
    let mut t = full_base();
    let queued = t.sim().tick() + 1;
    t.at(
        queued,
        P1,
        Command::Production {
            objects: vec![H1],
            command: ProductionCommand::Train(ObjectKind::Guard),
        },
    );
    let produced = |t: &TestSim| {
        let from_h1 = |(tick, e): &(sc_sim::Tick, sc_sim::SimEvent)| match e {
            sc_sim::SimEvent::UnitProduced { producer, .. } if *producer == H1 => Some(*tick),
            _ => None,
        };
        t.events().iter().filter_map(from_h1).collect::<Vec<_>>()
    };
    t.run_until(queued + 318);
    assert_eq!(produced(&t), Vec::<u32>::new(), "not yet");
    t.run_until(queued + 330);
    assert_eq!(produced(&t), [queued + 320 - 1], "320 frames");
}

/// "Eject" (`factions/syndicate/tunnel_menus.md > EjectMenu`): no Tunnel ejects a burrowed Transport, none being in the
/// network: it surfaces to go in
/// (`factions/syndicate/units/subterranean_transport.md > Entering the Tunnel Network loaded`). At the Tier 3 Tunnel,
/// which lets vehicles through and aircraft by its air doors, each Eject is refused as none inside
/// ([`Reject::NotInNetwork`]: its tile's count is 0).
#[test]
fn no_tunnel_ejects_a_burrowed_transport() {
    let t = full_base();
    for kind in UNTRAINED {
        let eject = Command::Tunnel {
            tunnel: T1,
            command: TunnelCommand::Eject { kind },
        };
        assert_eq!(gate(&t, eject), Err(Reject::NotInNetwork(kind)), "{kind:?}");
    }
}

/// Where [`the_debug_spawn_makes_one_that_moves`] spawns each on a flat 64 × 16 map: at the centre of a tile of
/// row 9, 4 tiles apart.
fn spawn_at(i: usize) -> SpawnAt {
    SpawnAt::Point(TilePos::new(2 + 4 * i as i32, 9).center())
}

/// The editor's debug spawn makes each (`DebugCommand::Spawn`): with debug commands off, the gate refuses each
/// ([`Reject::DebugDisabled`]); on, each comes into the game, player 1's, of its kind at its full MaxHP. Each then
/// moves when ordered to: 200 frames on, it is nearer its goal, 4 grid units south, by a grid unit at least.
#[test]
fn the_debug_spawn_makes_one_that_moves() {
    let kinds: Vec<ObjectKind> = UNTRAINED.to_vec();
    let scenario = || {
        ScenarioBuilder::new(&flat(64, 16))
            .faction(P1, Faction::Syndicate)
            .build()
    };
    let off = TestSim::with_config(scenario(), SimConfig::default());
    let mut t = TestSim::with_config(scenario(), SimConfig::DEBUG);
    t.without_auto_targeting();
    for (i, &kind) in kinds.iter().enumerate() {
        let command = Command::Debug(spawn(kind, spawn_at(i)));
        assert_eq!(gate(&off, command.clone()), Err(Reject::DebugDisabled), "{kind:?}");
        assert_eq!(gate(&t, command.clone()), Ok(()), "{kind:?}");
        t.at(1, P1, command);
    }
    t.run_until(1);
    let spawned: Vec<(ObjectKind, Option<PlayerId>, Option<f32>)> =
        t.sim().objects().map(|o| (o.kind, o.owner, o.hp)).collect();
    let expected: Vec<(ObjectKind, Option<PlayerId>, Option<f32>)> =
        kinds.iter().map(|&kind| (kind, Some(P1), kind.def().max_hp)).collect();
    assert_eq!(spawned, expected);

    let mobile: Vec<(ObjectId, Vec2)> = (t.sim().objects())
        .filter(|o| o.mover.is_some())
        .map(|o| (o.id, o.pos + Vec2::new(0.0, gu(4.0))))
        .collect();
    assert_eq!(mobile.len(), UNTRAINED.len());
    for &(id, goal) in &mobile {
        t.order_at(2, P1, &[id], OrderKind::Move(Target::Point(goal)), false);
    }
    t.run_until(2);
    let before: Vec<f32> = mobile.iter().map(|&(id, goal)| t.pos(id.0).distance(goal)).collect();
    t.run(200);
    for (&(id, goal), before) in mobile.iter().zip(before) {
        let kind = t.sim().object(id).unwrap().kind;
        let after = t.pos(id.0).distance(goal);
        assert!(
            after <= before - gu(1.0),
            "{kind:?}: {before} su from its goal, then {after}"
        );
    }
}

/// A deployed Laser Battery is immobile by its def (`factions/syndicate/units/laser_battery.md > Deploy (ability)`):
/// the debug spawn's, ordered to move 4 grid units east, stays where it is, every frame, and its move ends, failed or
/// idle, its Move order done, with no panic and the invariants holding throughout. The gate refuses the Move, an order
/// the type can't carry out (`sc_sim::vehicle_deploy::can_take`; `factions/gdo/units/artillery_rig.md > Modes`), so the
/// order played is ignored.
#[test]
fn a_deployed_laser_battery_ordered_to_move_stays_where_it_is() {
    let start = TilePos::new(6, 8).center();
    let mut t = ScenarioBuilder::new(&flat(20, 16))
        .faction(P1, Faction::Syndicate)
        .start();
    t.without_auto_targeting();
    t.debug_at(1, spawn(ObjectKind::LaserBatteryDeployed, SpawnAt::Point(start)));
    t.run_until(1);
    let battery = ObjectId(1);
    let goal = start + Vec2::new(gu(4.0), 0.0);
    let order = OrderKind::Move(Target::Point(goal));
    assert_eq!(
        gate(
            &t,
            Command::Order {
                units: vec![battery],
                kind: order,
                queue: false
            }
        ),
        Err(Reject::CannotMove)
    );
    t.order_at(2, P1, &[battery], order, false);
    for _ in 0..400 {
        t.step();
        assert_eq!(t.pos(battery.0), start, "frame {}", t.sim().tick());
    }
    let status = t.status(battery.0);
    assert!(matches!(status, MoveStatus::Failed | MoveStatus::Idle), "{status:?}");
    let orders = t.sim().object(battery).unwrap().orders.as_ref().unwrap();
    assert!(orders.current.is_none() && orders.queue.is_empty(), "{orders:?}");
}
