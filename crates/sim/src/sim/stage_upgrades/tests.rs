//! A building upgraded in place (`crate::stage_upgrade`; `factions/colonists/structures/README.md > Portal Upgrade
//! Line > Upgrading a portal`), with stand-ins: no type of the game has an upgrade yet, so the Bio Portal's def gets
//! one to the Factory, which a test def makes 350 HP and 25 Shields, and whose def gets one to the Vehicle Assembly,
//! all three 3x3.

use super::*;
use crate::command::{Command, DebugCommand, PlayerCommand, TickInputs};
use crate::defs::test_defs::TestDef;
use crate::defs::{ObjectKind, Recipe};
use crate::orders::Target;
use crate::player::Faction;
use crate::production::ProductionCommand;
use crate::progress::Progress;
use crate::scenario::SpawnAt;
use crate::sim::SimConfig;
use crate::testing::ScenarioBuilder;
use crate::testing::invariants::Invariants;
use crate::transform::Transform;
use crate::units::TilePos;

const PLAYER: PlayerId = PlayerId(1);
const TO_FACTORY: Recipe = Recipe {
    kind: ObjectKind::Factory,
    cost: 150,
    frames: 480,
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};
const TO_ASSEMBLY: Recipe = Recipe {
    kind: ObjectKind::VehicleAssembly,
    cost: 200,
    frames: 640,
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

/// The stand-in defs (module docs), for as long as the guards live.
fn stand_ins() -> [TestDef; 2] {
    let portal = TestDef::structure(ObjectKind::BioPortal, |s| s.upgrade = Some(TO_FACTORY));
    let mut factory = ObjectKind::Factory.def().clone();
    factory.max_hp = Some(350.0);
    factory.max_shields = Some(25.0);
    factory.structure.as_mut().expect("a structure").upgrade = Some(TO_ASSEMBLY);
    [portal, TestDef::set(factory)]
}

/// A game of the Colonists' with `portals` Bio Portals, the player's, and `crystals` in the bank; their ids.
struct Game {
    sim: Sim,
    invariants: Invariants,
    portals: Vec<ObjectId>,
}

impl Game {
    fn new(portals: usize, crystals: u32) -> Self {
        let mut builder =
            ScenarioBuilder::new(&vec![".".repeat(24); 16].join("\n")).faction(PLAYER, Faction::Colonists);
        for i in 0..portals {
            let at = SpawnAt::Tile(TilePos::new(2 + 6 * i as i32, 2));
            builder = builder.spawn(ObjectKind::BioPortal, Some(PLAYER), at);
        }
        let mut scenario = builder.build();
        scenario.setup.config = SimConfig::DEBUG;
        let sim = Sim::new(&scenario);
        let invariants = Invariants::new(&sim);
        let portals = sim
            .objects()
            .filter(|o| o.kind == ObjectKind::BioPortal)
            .map(|o| o.id)
            .collect();
        let mut game = Game {
            sim,
            invariants,
            portals,
        };
        let bank = DebugCommand::SetResources {
            player: PLAYER,
            crystals,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        };
        game.step(Some(Command::Debug(bank)));
        game
    }

    fn step(&mut self, command: Option<Command>) {
        let inputs = TickInputs {
            commands: (command.map(|command| PlayerCommand {
                player: PLAYER,
                command,
            }))
            .into_iter()
            .collect(),
        };
        self.sim.step(&inputs);
        if let Err(violation) = self.invariants.check(&self.sim, &inputs) {
            panic!("{violation:?}");
        }
    }

    fn validate(&self, command: Command) -> Result<(), Reject> {
        self.sim.validate(&PlayerCommand {
            player: PLAYER,
            command,
        })
    }

    fn crystals(&self) -> u32 {
        self.sim.player(PLAYER).map_or(0, |p| p.crystals)
    }

    fn kind(&self, id: ObjectId) -> ObjectKind {
        self.sim.objects[&id].kind
    }
}

fn upgrade(objects: &[ObjectId]) -> Command {
    Command::Upgrade {
        objects: objects.to_vec(),
        command: UpgradeCommand::Start,
    }
}

fn cancel(objects: &[ObjectId]) -> Command {
    Command::Upgrade {
        objects: objects.to_vec(),
        command: UpgradeCommand::Cancel,
    }
}

fn production(objects: &[ObjectId], command: ProductionCommand) -> Command {
    Command::Production {
        objects: objects.to_vec(),
        command,
    }
}

const TRAIN: ProductionCommand = ProductionCommand::Train(ObjectKind::SabreLegionnaire);

/// `factions/colonists/structures/README.md > Portal Upgrade Line > Upgrading a portal`: V refused with a unit queued; with an empty queue, paid, producing nothing and still a Bio
/// Portal the whole time; X refunds in full and production works again.
#[test]
fn v_needs_an_empty_queue_and_x_refunds_in_full() {
    let _defs = stand_ins();
    let mut game = Game::new(1, 1000);
    let portal = game.portals[0];
    game.step(Some(production(&[portal], TRAIN)));
    assert_eq!(game.validate(upgrade(&[portal])), Err(Reject::QueueNotEmpty(portal)));
    game.step(Some(production(&[portal], ProductionCommand::CancelProduction)));
    let before = game.crystals();
    game.step(Some(upgrade(&[portal])));
    assert_eq!(game.crystals(), before - 150, "paid when ordered");
    assert!(game.sim.events().contains(&SimEvent::StageUpgradeStarted {
        id: portal,
        to: ObjectKind::Factory
    }));
    assert_eq!(
        game.validate(production(&[portal], TRAIN)),
        Err(Reject::Upgrading(portal))
    );
    assert_eq!(game.validate(upgrade(&[portal])), Err(Reject::Upgrading(portal)));
    for _ in 0..100 {
        game.step(None);
        assert_eq!(game.kind(portal), ObjectKind::BioPortal);
        assert!(
            game.sim.objects[&portal]
                .production
                .as_ref()
                .is_some_and(|p| p.queue.is_empty())
        );
    }
    let progress = game.sim.stage_upgrade(portal).expect("upgrading").progress;
    assert_eq!(progress.ticks_done(), 101);
    game.step(Some(cancel(&[portal])));
    assert_eq!(game.crystals(), before, "a full refund");
    assert_eq!(game.kind(portal), ObjectKind::BioPortal);
    assert_eq!(game.sim.stage_upgrade(portal), None);
    assert_eq!(game.validate(cancel(&[portal])), Err(Reject::NotUpgrading));
    game.step(Some(production(&[portal], TRAIN)));
    assert!(
        game.sim.objects[&portal]
            .production
            .as_ref()
            .is_some_and(|p| !p.queue.is_empty())
    );
}

/// `factions/colonists/structures/README.md > Portal Upgrade Line > Upgrading a portal`: a Bio Portal 50 HP down, upgraded, is the next stage at the end of its frames, with the same
/// damage against the new maxima, its rally point kept; the next stage upgrades again from there.
#[test]
fn completion_keeps_the_damage_and_the_rally_point_and_a_second_stage_follows() {
    let _defs = stand_ins();
    let mut game = Game::new(1, 1000);
    let portal = game.portals[0];
    let rally = Target::Point(glam::Vec2::new(20.0, 12.0));
    game.step(Some(production(&[portal], ProductionCommand::SetRally(rally))));
    let placement = game.sim.objects[&portal].placement;
    game.sim.objects.get_mut(&portal).expect("the portal").hp = Some(200.0);
    game.step(Some(upgrade(&[portal])));
    // Its rally point can still be set.
    game.step(Some(production(&[portal], ProductionCommand::SetRally(rally))));
    for _ in 2..480 {
        assert_eq!(game.kind(portal), ObjectKind::BioPortal, "tick {}", game.sim.tick());
        game.step(None);
    }
    let o = &game.sim.objects[&portal];
    assert_eq!(o.kind, ObjectKind::Factory);
    assert_eq!((o.hp, o.shields), (Some(300.0), Some(25.0)));
    assert_eq!(o.placement, placement);
    assert_eq!(
        o.production.as_ref().and_then(|p| p.rally),
        Some(crate::production::Rally::Point(glam::Vec2::new(20.0, 12.0)))
    );
    assert_eq!(o.stage_upgrade, None);
    assert!(game.sim.events().contains(&SimEvent::StageUpgradeCompleted {
        id: portal,
        kind: ObjectKind::Factory
    }));
    let before = game.crystals();
    game.step(Some(upgrade(&[portal])));
    assert_eq!(game.crystals(), before - 200);
    for _ in 0..640 {
        game.step(None);
    }
    assert_eq!(game.kind(portal), ObjectKind::VehicleAssembly);
}

/// The refusals: no upgrade in the def, not finished, can't pay.
#[test]
fn the_gate_refuses_with_its_reasons() {
    let _defs = stand_ins();
    let game = Game::new(1, 100);
    let portal = game.portals[0];
    assert_eq!(game.validate(upgrade(&[portal])), Err(Reject::InsufficientCrystals));
    drop(_defs);
    let mut game = Game::new(1, 100);
    let robo = game.portals[0];
    game.sim.objects.get_mut(&robo).expect("the portal").kind = ObjectKind::RoboPortal;
    assert_eq!(game.validate(upgrade(&[robo])), Err(Reject::NoUpgrade));
    let _defs = stand_ins();
    let mut game = Game::new(1, 1000);
    let portal = game.portals[0];
    game.sim.objects.get_mut(&portal).expect("the portal").transform = Some(Transform {
        from: ObjectKind::Beacon,
        from_placement: None,
        progress: Progress::new(10),
        paid: crate::economy::Price::default(),
        load: 0,
    });
    assert_eq!(game.validate(upgrade(&[portal])), Err(Reject::NotFinished(portal)));
}

/// Several selected, with resources for two of three: two upgrade, in id order.
#[test]
fn a_group_upgrades_as_many_as_the_bank_pays_for() {
    let _defs = stand_ins();
    let mut game = Game::new(3, 300);
    let portals = game.portals.clone();
    game.step(Some(upgrade(&portals)));
    assert_eq!(game.crystals(), 0);
    let upgrading: Vec<bool> = portals.iter().map(|&id| game.sim.stage_upgrade(id).is_some()).collect();
    assert_eq!(upgrading, [true, true, false]);
}

/// Destroyed mid-upgrade: nothing refunded, no completion.
#[test]
fn a_portal_destroyed_mid_upgrade_is_not_refunded() {
    let _defs = stand_ins();
    let mut game = Game::new(1, 150);
    let portal = game.portals[0];
    game.step(Some(upgrade(&[portal])));
    game.step(Some(Command::Debug(DebugCommand::Remove { id: portal })));
    let mut completed = false;
    for _ in 0..500 {
        game.step(None);
        completed |= (game.sim.events().iter()).any(|e| matches!(e, SimEvent::StageUpgradeCompleted { .. }));
    }
    assert_eq!(game.crystals(), 0);
    assert!(!completed);
}

/// A save mid-upgrade loads with the same state and hash; the upgrade is in the hash, and the file leaves it out
/// while there is none.
#[test]
fn a_save_mid_upgrade_loads_the_same() {
    let _defs = stand_ins();
    let mut game = Game::new(1, 1000);
    let portal = game.portals[0];
    let without = game.sim.state_hash();
    let json = serde_json::to_value(&game.sim.objects[&portal]).expect("saved");
    assert!(json.get("stage_upgrade").is_none(), "left out of files while none");
    game.step(Some(upgrade(&[portal])));
    for _ in 0..10 {
        game.step(None);
    }
    let with = game.sim.state_hash();
    assert_ne!(with, without);
    let loaded: Sim = serde_json::from_str(&serde_json::to_string(&game.sim).expect("saved")).expect("loaded");
    assert_eq!(
        loaded.objects[&portal].stage_upgrade,
        game.sim.objects[&portal].stage_upgrade
    );
    assert_eq!(loaded.state_hash(), with);
}
