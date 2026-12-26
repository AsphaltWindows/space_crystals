//! The Colonists' golden games: `dev_skirmish` from its real start, played by script as
//! `sc_sim::testing::colonists::skirmish` plays it (its module docs), through the gate:
//! - [`opening`]: player 1 alone, gathering, training Drones, deploying, warping in a Bio Portal, training Sabre
//!   Legionnaires and converting one;
//! - [`versus_gdo`]: the same opening against player 2's GDO, whose Peacekeepers come for the Colonists' field, and
//!   the Colonists' Legionnaires, converted to Rifles, wait for them.
//!
//! Both players' books balance every step, the Drones' deliveries included (`sc_sim::testing::build_order::Books`),
//! and every command the scripts give is one the gate takes.

use std::collections::{BTreeMap, BTreeSet};

use sc_sim::testing::build_order::Books;
use sc_sim::testing::colonists::skirmish::{self, COLONISTS, GDO, SITES, Skirmish};
use sc_sim::{
    Command, ConstructionCommand, ObjectId, ObjectKind, PlayerCommand, PlayerId, Reject, Scenario, Sim, SimEvent, Tick,
    TilePos,
};

use super::harness::{Game, Script};
use super::{P1, grant, open, order, units_of};
use sc_sim::{per_sec, secs};

use ObjectKind::{Beacon, BioPortal, Drone, RifleLegionnaire as Rifle, SabreLegionnaire as Sabre};

/// [`opening`]'s last tick, 2:08: the Bio Portal has trained two Sabres, and the first has converted. A Sabre takes
/// 480 ticks (15 s): the first comes out of the Bio Portal in tick 3550, the second in tick 4030, before this tick.
const OPENING_END: Tick = secs(128.0);
/// [`versus_gdo`]'s last tick, 5215 (2:43.0): the game's end, as player 1's last Egress Node falls and it is defeated.
/// A replay plays back in the client to where its game ended
/// (`docs/architecture/replays-and-golden-hashes.md > Replays and golden hashes`, "Playback"), so the golden game ends
/// there too, with its last checkpoint.
const VERSUS_END: Tick = 5215;
/// [`opening`]'s camera starts over this tile: player 1's base, its field and its Bio Portal.
const OPENING_CAMERA: TilePos = TilePos::new(13, 7);
/// [`versus_gdo`]'s: player 1's base and where the fight is.
const VERSUS_CAMERA: TilePos = TilePos::new(16, 10);

/// `skirmish::scenario`, with player 1's camera over `camera`, where the game plays out, for watching it in the
/// client (and player 2's over its image: the map is symmetric).
fn scenario(camera: TilePos) -> Scenario {
    let mut scenario = skirmish::scenario();
    scenario.map.slots[0].camera_start = Some(camera.center());
    scenario.map.regenerate();
    scenario
}

/// The Colonists' opening (`Skirmish::opening`): player 1 trains Drones and, from its first Beacon, a Bio Portal that
/// trains two Sabre Legionnaires; the first converts to a Rifle Legionnaire a second after it comes out. Player 2
/// does nothing. At the end, 2:08, player 1 has its Bio Portal, a Sabre and a Rifle Legionnaire, and its Drones.
pub(crate) fn opening() -> Game {
    Game {
        scenario: scenario(OPENING_CAMERA),
        commands: Vec::new(),
        script: Some(Box::new(Players::new(Skirmish::opening()))),
        end: OPENING_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            let own = |kind| units_of(sim, COLONISTS).iter().filter(|o| o.kind == kind).count();
            assert_eq!(own(BioPortal), 1, "the Bio Portal");
            let transforming = units_of(sim, COLONISTS).iter().any(|o| o.is_transforming());
            assert!(!transforming, "nothing of player 1's transforms");
            assert_eq!(
                (own(Sabre), own(Rifle)),
                (1, 1),
                "a Sabre, and the Rifle Legionnaire it converted to"
            );
            assert!(own(Drone) >= 10, "player 1's Drones: {}", own(Drone));
        },
    }
}

/// The Colonists against the GDO (`Skirmish::versus_gdo`): player 1 plays the opening on, with the Sabres it trains,
/// each converted to a Rifle Legionnaire, waiting east of its Bio Portal; player 2 trains ten Peacekeepers and sends
/// them to player 1's field in waves of two of AttackMove (the game's waves are five, and the Rifle Legionnaires at the
/// defence, walking in strides, lose to a wave of five without a kill). The Colonists' Shields take hits
/// (`systems/combat.md > Shields`), the Colonists hit back, and units die on either side; the Colonists' first Sabre
/// comes out of the Bio Portal in tick 3550, the second in 4030 (the opening's Drones walk at 144 su/s, and deploy
/// later), and the waves of two take the Colonists' last Egress Node in tick 5215, which defeats player 1 and ends the
/// game.
pub(crate) fn versus_gdo() -> Game {
    Game {
        scenario: scenario(VERSUS_CAMERA),
        commands: Vec::new(),
        script: Some(Box::new(Players::new(Skirmish::versus_gdo_in_waves(2)))),
        end: VERSUS_END,
        during: |_, sim| {
            assert!(
                sim.outcome().is_none() || sim.tick() == VERSUS_END,
                "tick {}: the game ended",
                sim.tick()
            );
        },
        expect: |sim| {
            assert!(sim.player(COLONISTS).unwrap().is_defeated(), "player 1 is defeated");
            assert!(!sim.player(GDO).unwrap().is_defeated(), "player 2 is not");
        },
    }
}

/// The players of a Colonists golden game, with their books and what they saw.
struct Players {
    skirmish: Skirmish,
    /// The books of the step under way, each player's, with what its orders paid.
    open: Vec<(PlayerId, Books, u32)>,
    /// What player 1's Drones delivered.
    delivered: u32,
    /// The units each player's producers made, by kind.
    made: BTreeMap<(PlayerId, ObjectKind), usize>,
    /// The transformations completed, by the kind they made.
    completed: BTreeMap<ObjectKind, usize>,
    /// Deploys that failed.
    failed: usize,
    /// Sabres converted to Rifle Legionnaires.
    converted: usize,
    /// Hits on player 1's Shields, and hits by player 1's units.
    shielded: usize,
    struck: usize,
    /// The objects each player lost.
    died: BTreeMap<PlayerId, usize>,
}

impl Players {
    fn new(skirmish: Skirmish) -> Self {
        Self {
            skirmish,
            open: Vec::new(),
            delivered: 0,
            made: BTreeMap::new(),
            completed: BTreeMap::new(),
            failed: 0,
            converted: 0,
            shielded: 0,
            struck: 0,
            died: BTreeMap::new(),
        }
    }

    /// Closes the books of the step that just ran, which must balance, and notes what happened in it.
    fn close(&mut self, sim: &Sim) {
        for (player, books, spent) in std::mem::take(&mut self.open) {
            let entry = books.close(sim, spent);
            if player == COLONISTS {
                self.delivered += entry.delivered;
            }
        }
        let events = sim.events();
        // An object's owner, if it died in the step too.
        let owner = |id: ObjectId| -> Option<PlayerId> {
            let died = || {
                events.iter().find_map(|e| match *e {
                    SimEvent::Died { id: dead, owner, .. } if dead == id => owner,
                    _ => None,
                })
            };
            sim.object(id).and_then(|o| o.owner).or_else(died)
        };
        for e in events {
            match *e {
                SimEvent::UnitProduced { unit, .. } => {
                    if let Some(o) = sim.object(unit)
                        && let Some(player) = o.owner
                    {
                        *self.made.entry((player, o.kind)).or_default() += 1;
                    }
                }
                SimEvent::TransformCompleted { kind, .. } => *self.completed.entry(kind).or_default() += 1,
                SimEvent::DeployFailed { .. } => self.failed += 1,
                SimEvent::KindChanged {
                    from: Sabre, to: Rifle, ..
                } => self.converted += 1,
                SimEvent::Hit {
                    attacker,
                    target,
                    shield_damage,
                    ..
                } => {
                    self.shielded += usize::from(shield_damage > 0.0 && owner(target) == Some(COLONISTS));
                    self.struck += usize::from(owner(attacker) == Some(COLONISTS));
                }
                SimEvent::Died {
                    owner: Some(player), ..
                } => *self.died.entry(player).or_default() += 1,
                _ => {}
            }
        }
    }
}

impl Script for Players {
    fn commands(&mut self, sim: &Sim) -> Vec<PlayerCommand> {
        self.close(sim);
        if sim.tick() == 0 {
            let patch = sim.object(skirmish::PATCH).and_then(|o| o.placement);
            let origin = patch.map(|p| (p.origin.x, p.origin.y));
            assert_eq!(origin, Some((3, 3)), "dev_skirmish's patch on (3, 3)");
        }
        let tick = sim.tick() + 1;
        let commands = self.skirmish.commands(sim);
        // The gate takes each command as the ones before it in the step left the game, and the check here sees the
        // game before the step: a constructor that places its ready building takes its next Construct in the same
        // step (`BuildOrder`, its module docs), which the check can't see.
        let placing: Vec<ObjectId> = (commands.iter())
            .filter_map(|c| match &c.command {
                Command::Construction {
                    objects,
                    command: ConstructionCommand::Place { .. },
                } => Some(objects.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        for c in &commands {
            match sim.validate(c) {
                Ok(()) => {}
                Err(Reject::ConstructorBusy(id)) if placing.contains(&id) => {}
                Err(reject) => panic!("tick {tick}: the gate refuses {c:?}: {reject:?}"),
            }
        }
        self.open = [COLONISTS, GDO]
            .map(|player| (player, Books::open(sim, player), self.skirmish.spent_in(player, tick)))
            .into();
        commands
    }

    fn end(mut self: Box<Self>, sim: &Sim) {
        self.close(sim);
        let versus = self.skirmish.gdo().is_some();
        let deploys: Vec<_> = (self.skirmish.colonists().deploys().iter())
            .map(|d| (d.tick, d.origin.x, d.origin.y))
            .collect();
        println!(
            "== {} to tick {}: made {:?}; transformed {:?}; player 1's Drones delivered {}; deploys {deploys:?}; hits \
             on player 1's Shields {}, player 1's hits {}, lost {:?}",
            if versus {
                "colonists_vs_gdo"
            } else {
                "colonists_opening"
            },
            sim.tick(),
            self.made,
            self.completed,
            self.delivered,
            self.shielded,
            self.struck,
            self.died,
        );
        assert!(self.delivered > 0, "player 1's Drones delivered");
        let first = self.skirmish.colonists().deploys().first().map(|d| d.origin);
        assert_eq!(first, Some(SITES[0]), "a Drone deployed, at the first site");
        assert!(
            self.completed.get(&Beacon).is_some_and(|&n| n >= 1),
            "a Beacon deployed"
        );
        assert_eq!(self.completed.get(&BioPortal), Some(&1), "the Bio Portal warped in");
        let converted = if versus {
            self.converted >= 1
        } else {
            self.converted == 1
        };
        assert!(converted, "Sabres converted: {}", self.converted);
        let sabres = self.made.get(&(COLONISTS, Sabre)).copied().unwrap_or(0);
        assert!(sabres >= 2, "Sabres trained: {sabres}");
        if !versus {
            // Nothing stands in the Drones' way (in a fight, a Peacekeeper on a site can fail a Deploy).
            assert_eq!(self.failed, 0, "no Deploy failed");
            return;
        }
        let peacekeepers = self.made.get(&(GDO, ObjectKind::Peacekeeper)).copied().unwrap_or(0);
        assert!(peacekeepers > 0, "player 2's Peacekeepers");
        // The fight: the Colonists' Shields take hits (`systems/combat.md > Shields`), the Colonists hit back, and
        // units die on either side.
        assert!(self.shielded > 0, "the Colonists' Shields took hits");
        assert!(self.struck > 0, "the Colonists hit back");
        let lost = |player| self.died.get(&player).copied().unwrap_or(0);
        assert!(lost(COLONISTS) > 0 && lost(GDO) > 0, "units died on either side");
    }
}

/// [`tech_buildings`]'s last tick, 0:55: the longest Warp In, the Psionic Amplifier's 800 frames, is done.
const TECH_END: Tick = secs(55.0);

/// The Colonists' six tech buildings (`factions/colonists/economy.md > Warp In > Constructs List`): player 1, with 1075
/// Space Crystals set by a debug command, warps in one of each from six Beacons in tick 2, while four Drones gather
/// from a patch to an Egress Node. At the end the six stand, and the Drones have delivered.
pub(crate) fn tech_buildings() -> Game {
    use ObjectKind::{
        CrystalPatch, EgressNode, ExophysicsEngine, FusionCore, NavigationSpire, PsionicAmplifier, RelayArray,
        StructuralAnalyzer,
    };
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{BuildingOrientation, DebugCommand, Faction, OrderKind, SimConfig, SpawnAt};
    const BUILT: [ObjectKind; 6] = [
        ExophysicsEngine,
        FusionCore,
        RelayArray,
        NavigationSpire,
        PsionicAmplifier,
        StructuralAnalyzer,
    ];
    // The Beacons are objects 1 to 6, in two rows; the Egress Node is 7, the patch 8 and the Drones 9 to 12.
    let spots = [(3, 3), (9, 3), (15, 3), (3, 12), (9, 12), (15, 12)];
    let mut builder = ScenarioBuilder::new(&open(40, 20)).faction(P1, Faction::Colonists);
    for (x, y) in spots {
        builder = builder.spawn(Beacon, Some(P1), SpawnAt::Tile(TilePos::new(x, y)));
    }
    builder = builder
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(26, 8)))
        .spawn(CrystalPatch, None, SpawnAt::Tile(TilePos::new(32, 8)));
    for y in 8..12 {
        builder = builder.spawn(Drone, Some(P1), SpawnAt::Point(TilePos::new(29, y).center()));
    }
    let player = |command| PlayerCommand { player: P1, command };
    let mut commands = vec![(
        1,
        player(Command::Debug(DebugCommand::SetResources {
            player: P1,
            crystals: 1075,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        })),
    )];
    commands.push((2, order(P1, 9..=12, OrderKind::Gather(ObjectId(8)))));
    for (n, kind) in BUILT.into_iter().enumerate() {
        let warp = Command::Construction {
            objects: vec![ObjectId(n as u32 + 1)],
            command: ConstructionCommand::WarpIn {
                kind,
                orientation: BuildingOrientation::default(),
            },
        };
        commands.push((2, player(warp)));
    }
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: TECH_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            for (n, kind) in BUILT.into_iter().enumerate() {
                let o = sim.object(ObjectId(n as u32 + 1)).expect("the Beacon's building");
                assert_eq!((o.kind, o.is_transforming()), (kind, false), "{kind:?} stands");
            }
            // The six's 1000 Space Crystals are paid, their Alloys, Essence and Flux charged as Space Crystals
            // (`sc_sim::defs::ColonistsRules::refined_as_crystals`); what the Drones delivered is on top of the 75
            // left.
            let bank = sim.player(P1).map_or(0, |p| p.crystals);
            assert!(bank > 75, "the Drones gathered meanwhile: {bank}");
        },
    }
}

/// [`slinger`]'s last tick, 0:56.
const SLINGER_END: Tick = secs(56.25);

/// The Slinger in its two forms (`factions/colonists/units/slinger_missile.md`): player 1, with an Exophysics Engine
/// standing and 500 Space Crystals set by a debug command, has its Bio Portal (1) train two Slingers (Missile) in tick
/// 4, 480 frames (15 s) each: they come out at about 15 s and 30 s. The second, Slinger 7, converts to a Slinger
/// (Rifle) a second after it comes out and shoots player 2's Peacekeeper, while the first fires its salvos at player
/// 2's Dragonfly. At the end both have hit what they were sent at.
pub(crate) fn slinger() -> Game {
    use ObjectKind::{Dragonfly, EgressNode, ExophysicsEngine, Peacekeeper, SlingerMissile, SlingerRifle};
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{Ability, DebugCommand, Faction, OrderKind, ProductionCommand, SimConfig, SpawnAt};
    // The Bio Portal is object 1, the Egress Node 2, the Exophysics Engine 3, player 2's Peacekeeper 4 and Dragonfly 5;
    // the Slingers come out as 6 and 7.
    let builder = ScenarioBuilder::new(&open(40, 20))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Gdo)
        .spawn(BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(10, 8)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(3, 3)))
        .spawn(ExophysicsEngine, Some(P1), SpawnAt::Tile(TilePos::new(3, 12)))
        .spawn(
            Peacekeeper,
            Some(PlayerId(2)),
            SpawnAt::Point(TilePos::new(15, 11).center()),
        )
        .spawn(
            Dragonfly,
            Some(PlayerId(2)),
            SpawnAt::Point(TilePos::new(15, 6).center()),
        );
    let player = |command| PlayerCommand { player: P1, command };
    let train = || {
        player(Command::Production {
            objects: vec![ObjectId(1)],
            command: ProductionCommand::Train(SlingerMissile),
        })
    };
    let commands = vec![
        (
            1,
            player(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 500,
                supplies: 0,
                alloys: 0,
                essence: 0,
                flux: 0,
            })),
        ),
        (2, train()),
        (2, train()),
        (secs(31.0), order(P1, 6..=6, OrderKind::Attack(ObjectId(5)))),
        (
            secs(31.0),
            player(Command::Ability {
                units: vec![ObjectId(7)],
                ability: Ability::Convert,
            }),
        ),
        (secs(31.625), order(P1, 7..=7, OrderKind::Attack(ObjectId(4)))),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: SLINGER_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            let kind = |n| sim.object(ObjectId(n)).map(|o| o.kind);
            assert_eq!((kind(6), kind(7)), (Some(SlingerMissile), Some(SlingerRifle)));
            let hurt = |n| sim.object(ObjectId(n)).is_none_or(|o| o.hp < o.max_hp());
            assert!(hurt(5), "the salvos hit the Dragonfly");
            assert!(hurt(4), "the rifle hit the Peacekeeper");
        },
    }
}

/// [`skysling`]'s last tick, 1:20.
const SKYSLING_END: Tick = secs(80.0);

/// The Skysling (`factions/colonists/structures/skysling.md`): player 1, with 500 Space Crystals set by a debug
/// command, has Beacon 1 warp in an Exophysics Engine in tick 2 and, once it stands, Beacon 2 warp in a Skysling in
/// tick 1400; player 2's Dragonfly (3) hovers within the Skysling's range. At the end the Skysling stands and the
/// Dragonfly is shot down.
pub(crate) fn skysling() -> Game {
    use ObjectKind::{Dragonfly, ExophysicsEngine, Skysling};
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{BuildingOrientation, DebugCommand, Faction, SimConfig, SpawnAt};
    let builder = ScenarioBuilder::new(&open(40, 20))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Gdo)
        .spawn(Beacon, Some(P1), SpawnAt::Tile(TilePos::new(5, 4)))
        .spawn(Beacon, Some(P1), SpawnAt::Tile(TilePos::new(10, 12)))
        .spawn(
            Dragonfly,
            Some(PlayerId(2)),
            SpawnAt::Point(TilePos::new(15, 13).center()),
        );
    let player = |command| PlayerCommand { player: P1, command };
    let warp = |beacon, kind| {
        player(Command::Construction {
            objects: vec![ObjectId(beacon)],
            command: ConstructionCommand::WarpIn {
                kind,
                orientation: BuildingOrientation::default(),
            },
        })
    };
    let commands = vec![
        (
            1,
            player(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 500,
                supplies: 0,
                alloys: 0,
                essence: 0,
                flux: 0,
            })),
        ),
        (2, warp(1, ExophysicsEngine)),
        (secs(43.75), warp(2, Skysling)),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: SKYSLING_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            let kind = |n| sim.object(ObjectId(n)).map(|o| o.kind);
            assert_eq!((kind(1), kind(2)), (Some(ExophysicsEngine), Some(Skysling)));
            assert!(sim.object(ObjectId(3)).is_none(), "the Dragonfly is shot down");
        },
    }
}

/// [`plasma_turret`]'s last tick, 1:53.
const PLASMA_TURRET_END: Tick = secs(90.0);

/// The Plasma Turret (`factions/colonists/structures/plasma_turret.md`): player 1, with 500 Space Crystals set by a
/// debug command, has Beacon 1 warp in a Fusion Core in tick 2 and, once it stands, Beacon 2 warp in a Plasma Turret in
/// tick 1400; in tick 2200, with the turret standing, player 2's Peacekeeper (3) is ordered to walk into its range. At
/// the end the turret stands and the Peacekeeper is dead.
pub(crate) fn plasma_turret() -> Game {
    use ObjectKind::{FusionCore, Peacekeeper, PlasmaTurret};
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{BuildingOrientation, DebugCommand, Faction, OrderKind, SimConfig, SpawnAt, Target};
    let builder = ScenarioBuilder::new(&open(40, 20))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Gdo)
        .spawn(Beacon, Some(P1), SpawnAt::Tile(TilePos::new(5, 4)))
        .spawn(Beacon, Some(P1), SpawnAt::Tile(TilePos::new(10, 12)))
        .spawn(
            Peacekeeper,
            Some(PlayerId(2)),
            SpawnAt::Point(TilePos::new(30, 13).center()),
        );
    let player = |command| PlayerCommand { player: P1, command };
    let warp = |beacon, kind| {
        player(Command::Construction {
            objects: vec![ObjectId(beacon)],
            command: ConstructionCommand::WarpIn {
                kind,
                orientation: BuildingOrientation::default(),
            },
        })
    };
    let commands = vec![
        (
            1,
            player(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 500,
                supplies: 0,
                alloys: 0,
                essence: 0,
                flux: 0,
            })),
        ),
        (2, warp(1, FusionCore)),
        (secs(43.75), warp(2, PlasmaTurret)),
        (
            secs(68.75),
            order(
                PlayerId(2),
                3..=3,
                OrderKind::Move(Target::Point(TilePos::new(16, 13).center())),
            ),
        ),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: PLASMA_TURRET_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            let kind = |n| sim.object(ObjectId(n)).map(|o| o.kind);
            assert_eq!((kind(1), kind(2)), (Some(FusionCore), Some(PlasmaTurret)));
            assert!(sim.object(ObjectId(3)).is_none(), "the Peacekeeper is shot down");
        },
    }
}

/// [`observer`]'s last tick, 1:20.
const OBSERVER_END: Tick = secs(80.0);

/// The Observer (`factions/colonists/units/observer.md`): player 1, with 500 Space Crystals set by a debug command and
/// a Relay Array standing, has its Robo Portal (1) train an Observer in tick 3, rallied beside player 2's hidden mine
/// (4). Once the Observer is there, in tick 1400, the Rifle Legionnaire (5) is ordered to attack the mine, which it can
/// only do because the Observer reveals it. At the end the mine is hurt or gone.
pub(crate) fn observer() -> Game {
    use ObjectKind::{EgressNode, Mine, Observer, RelayArray, RoboPortal};
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{DebugCommand, Faction, OrderKind, ProductionCommand, SimConfig, SpawnAt, Target, Vec2};
    let mine_at = Vec2::new(1000.0, 1000.0);
    let builder = ScenarioBuilder::new(&open(40, 30))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Gdo)
        .spawn(RoboPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)))
        .spawn(RelayArray, Some(P1), SpawnAt::Tile(TilePos::new(25, 12)))
        .spawn(Mine, Some(PlayerId(2)), SpawnAt::Point(mine_at))
        .spawn(Rifle, Some(P1), SpawnAt::Point(mine_at + Vec2::new(3.0 * 64.0, 0.0)));
    let player = |command| PlayerCommand { player: P1, command };
    let production = |command| {
        player(Command::Production {
            objects: vec![ObjectId(1)],
            command,
        })
    };
    let commands = vec![
        (
            1,
            player(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 500,
                supplies: 0,
                alloys: 0,
                essence: 0,
                flux: 0,
            })),
        ),
        (
            2,
            production(ProductionCommand::SetRally(Target::Point(
                mine_at + Vec2::new(8.0 * 64.0, 0.0),
            ))),
        ),
        (3, production(ProductionCommand::Train(Observer))),
        (secs(43.75), order(P1, 5..=5, OrderKind::Attack(ObjectId(4)))),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: OBSERVER_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            assert!(sim.objects().any(|o| o.kind == Observer), "the Observer stands");
            let mine = sim.object(ObjectId(4));
            assert!(mine.is_none_or(|o| o.hp < o.max_hp()), "the Legionnaire hit the mine");
        },
    }
}

/// [`heavy_portal`]'s last tick, 0:40.
const HEAVY_PORTAL_END: Tick = secs(45.0);

/// The Heavy Portal (`factions/colonists/structures/heavy_portal.md`): player 1, with 500 Space Crystals set by a debug
/// command, has its Bio Portal (1) upgrade in tick 3, cancel it in tick 200 and upgrade again in tick 400. At the end
/// it is a Heavy Portal.
pub(crate) fn heavy_portal() -> Game {
    use ObjectKind::{BioPortal, HeavyPortal};
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{DebugCommand, Faction, SimConfig, SpawnAt, UpgradeCommand};
    let builder = ScenarioBuilder::new(&open(20, 12))
        .faction(P1, Faction::Colonists)
        .spawn(BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(5, 4)));
    let player = |command| PlayerCommand { player: P1, command };
    let upgrade = |command| {
        player(Command::Upgrade {
            objects: vec![ObjectId(1)],
            command,
        })
    };
    let commands = vec![
        (
            1,
            player(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 500,
                supplies: 0,
                alloys: 0,
                essence: 0,
                flux: 0,
            })),
        ),
        (3, upgrade(UpgradeCommand::Start)),
        (secs(6.25), upgrade(UpgradeCommand::Cancel)),
        (secs(12.5), upgrade(UpgradeCommand::Start)),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: HEAVY_PORTAL_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            assert_eq!(sim.object(ObjectId(1)).map(|o| o.kind), Some(HeavyPortal));
            assert_eq!(sim.player(P1).map(|p| p.crystals), Some(400), "paid once");
        },
    }
}

/// [`lancer`]'s last tick, 0:50.
const LANCER_END: Tick = secs(50.0);

/// The Lancer (`factions/colonists/units/lancer.md`): player 1, with 500 Space Crystals set by a debug command, has its
/// Heavy Portal (1) train a Lancer (5) in tick 3, rallied 8 grid units short of player 2's Cults Seeker (3). Once it is
/// there, in tick 800, it is moved in next to the Seeker, closing the gap, and in tick 860 it attacks it. At the end
/// the Seeker is hurt or gone.
pub(crate) fn lancer() -> Game {
    use ObjectKind::{EgressNode, HeavyPortal, Lancer, Seeker, Storage};
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{DebugCommand, Faction, OrderKind, ProductionCommand, SimConfig, SpawnAt, Target, Vec2};
    let seeker_at = Vec2::new(1800.0, 700.0);
    let builder = ScenarioBuilder::new(&open(40, 20))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Cults)
        .spawn(HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(6, 8)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)))
        .spawn(Seeker, Some(PlayerId(2)), SpawnAt::Point(seeker_at))
        .spawn(Storage, Some(PlayerId(2)), SpawnAt::Tile(TilePos::new(36, 1)));
    let player = |command| PlayerCommand { player: P1, command };
    let production = |command| {
        player(Command::Production {
            objects: vec![ObjectId(1)],
            command,
        })
    };
    let commands = vec![
        (
            1,
            player(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 500,
                supplies: 0,
                alloys: 0,
                essence: 0,
                flux: 0,
            })),
        ),
        (
            2,
            production(ProductionCommand::SetRally(Target::Point(
                seeker_at - Vec2::new(8.0 * 64.0 + 60.0, 0.0),
            ))),
        ),
        (3, production(ProductionCommand::Train(Lancer))),
        (
            secs(25.0),
            order(
                P1,
                5..=5,
                OrderKind::Move(Target::Point(seeker_at - Vec2::new(70.0, 0.0))),
            ),
        ),
        (secs(26.875), order(P1, 5..=5, OrderKind::Attack(ObjectId(3)))),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: LANCER_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            assert_eq!(
                sim.object(ObjectId(5)).map(|o| o.kind),
                Some(Lancer),
                "the Lancer was trained"
            );
            let seeker = sim.object(ObjectId(3));
            assert!(seeker.is_none_or(|o| o.hp < o.max_hp()), "the Lancer hit the Seeker");
        },
    }
}

/// [`transporter`]'s last tick, 1:15.
const TRANSPORTER_END: Tick = secs(75.0);

/// The Transporter (`factions/colonists/units/transporter.md`): player 1, with 500 Space Crystals set by a debug
/// command and a Relay Array and a Fusion Core (7) standing, has its Robo Portal (1) train a Transporter (8) in tick 3.
/// In tick 1200 it is moved on, with a Transport on the Lancer (5), far off, Shift-queued after the move; in tick 2080,
/// its energy built up again, it casts a Transport on the Drone (4) at once. At the end both have arrived beside it.
pub(crate) fn transporter() -> Game {
    use ObjectKind::{EgressNode, FusionCore, Lancer, RelayArray, RoboPortal, Storage, Transporter};
    use sc_sim::defs::OnUnitEffect;
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{Ability, DebugCommand, Faction, OrderKind, ProductionCommand, SimConfig, SpawnAt, Target, Vec2};
    let (transporter, drone, lancer) = (ObjectId(8), ObjectId(4), ObjectId(5));
    let builder = ScenarioBuilder::new(&open(40, 30))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Cults)
        .spawn(RoboPortal, Some(P1), SpawnAt::Tile(TilePos::new(12, 6)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)))
        .spawn(RelayArray, Some(P1), SpawnAt::Tile(TilePos::new(25, 12)))
        .spawn(Drone, Some(P1), SpawnAt::Point(Vec2::new(300.0, 1600.0)))
        .spawn(Lancer, Some(P1), SpawnAt::Point(Vec2::new(2200.0, 1700.0)))
        .spawn(Storage, Some(PlayerId(2)), SpawnAt::Tile(TilePos::new(36, 1)))
        .spawn(FusionCore, Some(P1), SpawnAt::Tile(TilePos::new(5, 1)));
    let player = |command| PlayerCommand { player: P1, command };
    let production = |command| {
        player(Command::Production {
            objects: vec![ObjectId(1)],
            command,
        })
    };
    let transport = |target| OrderKind::CastOn {
        spell: OnUnitEffect::Transport,
        target,
    };
    let commands = vec![
        (
            1,
            player(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 500,
                supplies: 0,
                alloys: 0,
                essence: 0,
                flux: 0,
            })),
        ),
        (
            2,
            production(ProductionCommand::SetRally(Target::Point(Vec2::new(1500.0, 700.0)))),
        ),
        (3, production(ProductionCommand::Train(Transporter))),
        (
            secs(37.5),
            order(P1, 8..=8, OrderKind::Move(Target::Point(Vec2::new(1800.0, 1100.0)))),
        ),
        (
            secs(37.5) + 1,
            player(Command::Order {
                units: vec![transporter],
                kind: transport(lancer),
                queue: true,
            }),
        ),
        (
            secs(65.0),
            player(Command::Ability {
                units: vec![transporter],
                ability: Ability::CastOn {
                    spell: OnUnitEffect::Transport,
                    target: drone,
                },
            }),
        ),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: TRANSPORTER_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            let at = |id| sim.object(ObjectId(id)).map(|o| o.pos);
            let carrier = at(8).expect("the Transporter was trained");
            for (what, id) in [("the Lancer", 5), ("the Drone", 4)] {
                let unit = at(id).unwrap_or_else(|| panic!("{what} stands"));
                assert!(
                    unit.distance(carrier) < 3.0 * 64.0,
                    "{what} arrived: {unit} by {carrier}"
                );
                assert!(sim.transport_of(ObjectId(id)).is_none(), "{what} is out of its delay");
            }
        },
    }
}

/// [`star_portal`]'s last tick, 2:42.
const STAR_PORTAL_END: Tick = secs(162.5);

/// The Star Portal (`factions/colonists/structures/star_portal.md`) and the Talon
/// (`factions/colonists/units/talon.md`): player 1, with 500 Space Crystals set by a debug command, has its Heavy
/// Portal (1) upgrade in tick 3 and, once it is a Star Portal, train a Talon (4) in tick 1400; in tick 2200 and
/// every 160 frames (5 s) after, with the Talon out, it is ordered to attack player 2's Dragonfly (3), which hovers
/// east of the portal.
/// At the end the Star Portal stands, the Talon is flying and the Dragonfly is shot down.
pub(crate) fn star_portal() -> Game {
    use ObjectKind::{Dragonfly, EgressNode, HeavyPortal, StarPortal, Talon};
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{DebugCommand, Faction, OrderKind, ProductionCommand, SimConfig, SpawnAt, UpgradeCommand};
    let builder = ScenarioBuilder::new(&open(40, 20))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Gdo)
        .spawn(HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(6, 8)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 1)))
        .spawn(
            Dragonfly,
            Some(PlayerId(2)),
            SpawnAt::Point(TilePos::new(15, 9).center()),
        );
    let player = |command| PlayerCommand { player: P1, command };
    let commands = vec![
        (
            1,
            player(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 500,
                supplies: 0,
                alloys: 0,
                essence: 0,
                flux: 0,
            })),
        ),
        (
            3,
            player(Command::Upgrade {
                objects: vec![ObjectId(1)],
                command: UpgradeCommand::Start,
            }),
        ),
        (
            secs(43.75),
            player(Command::Production {
                objects: vec![ObjectId(1)],
                command: ProductionCommand::Train(Talon),
            }),
        ),
    ];
    // The Talon loses sight of its target past each pass and its order ends: it is ordered again every 160 frames
    // (5 s).
    let mut commands = commands;
    let again = (0..16)
        .map(|n| 2200 + 160 * n)
        .take_while(|&tick| tick < STAR_PORTAL_END);
    commands.extend(again.map(|tick| (tick, order(P1, 4..=4, OrderKind::Attack(ObjectId(3))))));
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: STAR_PORTAL_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            let kind = |n| sim.object(ObjectId(n)).map(|o| o.kind);
            assert_eq!((kind(1), kind(4)), (Some(StarPortal), Some(Talon)));
            assert!(sim.object(ObjectId(3)).is_none(), "the Dragonfly is shot down");
        },
    }
}

/// [`demolisher`]'s last tick, 2:05.
const DEMOLISHER_END: Tick = secs(125.0);

/// The Demolisher (`factions/colonists/units/demolisher.md`): player 1, with a Heavy Portal (1), a Structural Analyzer
/// (3) and 500 Space Crystals set by a debug command, trains one in tick 3 and, once it is out, sends it in tick 1280
/// east to within sight of player 2's Missile Turret (2) and in tick 2000 orders it to attack it, from beyond the
/// turret's Range. A second turret (5) far off keeps player 2 in the game. At the end the Demolisher (6) stands whole
/// and the turret is destroyed.
pub(crate) fn demolisher() -> Game {
    use ObjectKind::{Demolisher, EgressNode, HeavyPortal, MissileTurret, StructuralAnalyzer};
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{DebugCommand, Faction, OrderKind, ProductionCommand, SimConfig, SpawnAt, Target};
    let builder = ScenarioBuilder::new(&open(40, 20))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Gdo)
        .spawn(HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(4, 8)))
        .spawn(MissileTurret, Some(PlayerId(2)), SpawnAt::Tile(TilePos::new(26, 9)))
        .spawn(StructuralAnalyzer, Some(P1), SpawnAt::Tile(TilePos::new(4, 3)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 14)))
        .spawn(MissileTurret, Some(PlayerId(2)), SpawnAt::Tile(TilePos::new(37, 17)));
    let player = |command| PlayerCommand { player: P1, command };
    let commands = vec![
        (
            1,
            player(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 500,
                supplies: 0,
                alloys: 0,
                essence: 0,
                flux: 0,
            })),
        ),
        (
            3,
            player(Command::Production {
                objects: vec![ObjectId(1)],
                command: ProductionCommand::Train(Demolisher),
            }),
        ),
        (
            secs(40.0),
            order(P1, 6..=6, OrderKind::Move(Target::Point(super::point(18, 9)))),
        ),
        (secs(62.5), order(P1, 6..=6, OrderKind::Attack(ObjectId(2)))),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: DEMOLISHER_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            let demolisher = sim.object(ObjectId(6)).expect("the Demolisher stands");
            assert_eq!(demolisher.kind, Demolisher);
            assert_eq!(demolisher.hp, Some(400.0), "the turret never reached it");
            assert!(sim.object(ObjectId(2)).is_none(), "the turret is destroyed");
        },
    }
}

/// [`warden`]'s last tick, 1:53.
const WARDEN_END: Tick = secs(112.5);

/// The Warden (`factions/colonists/units/warden.md`): player 1, with a Heavy Portal (1), an Exophysics Engine (2), an
/// Egress Node (3) and 500 Space Crystals and 50 Alloys set by a debug command, trains one in tick 3 and, once it is
/// out, sends it in tick 840 east to within sight of player 2's units, then orders it in tick 1200 to attack the
/// Dragonfly (4) and in tick 1800 the Peacekeeper (5): its torpedoes hurt both. A Missile Turret (6) far off keeps
/// player 2 in the game. At the end the Warden (7) is destroyed and the two are hurt. There is one Peacekeeper, not
/// two: at 75 MaxHP (`systems/units.md > Infantry relationships > Toughness`) two of them outlast the torpedo's blast
/// long enough to shoot the Warden down first, so the one is the least setup that keeps the point.
pub(crate) fn warden() -> Game {
    use ObjectKind::{Dragonfly, EgressNode, ExophysicsEngine, HeavyPortal, MissileTurret, Peacekeeper, Warden};
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{DebugCommand, Faction, OrderKind, ProductionCommand, SimConfig, SpawnAt, Target};
    let gdo = Some(PlayerId(2));
    let at = |x: f32, y: f32| SpawnAt::Point(TilePos::new(0, 0).center() + sc_sim::Vec2::new(x, y));
    let builder = ScenarioBuilder::new(&open(40, 20))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Gdo)
        .spawn(HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(6, 8)))
        .spawn(ExophysicsEngine, Some(P1), SpawnAt::Tile(TilePos::new(6, 3)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 14)))
        .spawn(Dragonfly, gdo, SpawnAt::Point(TilePos::new(15, 9).center()))
        .spawn(Peacekeeper, gdo, at(15.5 * 64.0, 11.5 * 64.0))
        .spawn(MissileTurret, gdo, SpawnAt::Tile(TilePos::new(37, 17)));
    let player = |command| PlayerCommand { player: P1, command };
    let commands = vec![
        (
            1,
            player(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 500,
                supplies: 0,
                alloys: 50,
                essence: 0,
                flux: 0,
            })),
        ),
        (
            3,
            player(Command::Production {
                objects: vec![ObjectId(1)],
                command: ProductionCommand::Train(Warden),
            }),
        ),
        (
            secs(26.25),
            order(P1, 7..=7, OrderKind::Move(Target::Point(TilePos::new(9, 9).center()))),
        ),
        (secs(37.5), order(P1, 7..=7, OrderKind::Attack(ObjectId(4)))),
        (secs(56.25), order(P1, 7..=7, OrderKind::Attack(ObjectId(5)))),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: WARDEN_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            assert!(
                sim.object(ObjectId(7)).is_none(),
                "the Warden, of 115 HP and 20 Shields, falls to the two"
            );
            for n in 4..=5 {
                let hp = sim.object(ObjectId(n)).and_then(|o| o.hp);
                assert!(
                    hp.is_some_and(|hp| hp > 0.0 && hp < 100.0),
                    "object {n} is hurt, not destroyed: {hp:?}"
                );
            }
        },
    }
}

/// [`shield_battery`]'s last tick, 4:03.
const SHIELD_BATTERY_END: Tick = secs(243.75);

/// The Shield Battery (`factions/colonists/units/shield_battery.md`): player 1, with a Heavy Portal (1), a Fusion Core
/// (2), a Structural Analyzer (3), an Egress Node (4), a Lancer (5) and 500 Space Crystals and 100 Essence set by a
/// debug command, trains one (9) in tick 3. Player 2's Peacekeeper (6) fires on the Lancer from the start. Once the
/// Battery is out it Overcharges the Lancer in tick 1040; its Regeneration Field, passive, speeds the Shields round it
/// throughout. In tick 3800 it holds player 2's other Peacekeeper (7) in stasis; that one stands 5 grid units south of
/// the Heavy Portal, beyond the Lancer's reach (which runs from its centre), so the Lancer, done with the first, leaves
/// it alive. A Missile Turret (8) far off keeps player 2 in the game.
pub(crate) fn shield_battery() -> Game {
    use ObjectKind::{
        EgressNode, FusionCore, HeavyPortal, Lancer, MissileTurret, Peacekeeper, ShieldBattery, StructuralAnalyzer,
    };
    use sc_sim::defs::OnUnitEffect;
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{Ability, DebugCommand, Faction, ProductionCommand, SimConfig, SpawnAt};
    let gdo = Some(PlayerId(2));
    let builder = ScenarioBuilder::new(&open(40, 20))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Gdo)
        .spawn(HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(6, 8)))
        .spawn(FusionCore, Some(P1), SpawnAt::Tile(TilePos::new(6, 3)))
        .spawn(StructuralAnalyzer, Some(P1), SpawnAt::Tile(TilePos::new(12, 3)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 14)))
        .spawn(Lancer, Some(P1), SpawnAt::Point(TilePos::new(12, 9).center()))
        .spawn(Peacekeeper, gdo, SpawnAt::Point(TilePos::new(16, 9).center()))
        .spawn(Peacekeeper, gdo, SpawnAt::Point(TilePos::new(7, 14).center()))
        .spawn(MissileTurret, gdo, SpawnAt::Tile(TilePos::new(37, 17)));
    let player = |command| PlayerCommand { player: P1, command };
    let cast = |tick, spell, target| {
        let ability = Ability::CastOn {
            spell,
            target: ObjectId(target),
        };
        (
            tick,
            player(Command::Ability {
                units: vec![ObjectId(9)],
                ability,
            }),
        )
    };
    let commands = vec![
        (1, grant(P1, sc_sim::Tech::StasisShield)),
        (
            1,
            player(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 500,
                supplies: 0,
                alloys: 0,
                essence: 100,
                flux: 0,
            })),
        ),
        (
            3,
            player(Command::Production {
                objects: vec![ObjectId(1)],
                command: ProductionCommand::Train(ShieldBattery),
            }),
        ),
        cast(secs(32.5), OnUnitEffect::Overcharge, 5),
        cast(secs(237.5), OnUnitEffect::Stasis, 7),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: SHIELD_BATTERY_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            let battery = sim.object(ObjectId(9)).expect("the Shield Battery stands");
            assert_eq!(battery.kind, ShieldBattery);
            assert!(sc_sim::regeneration_aura::gives(battery), "its field gives");
            let held = sim.object(ObjectId(7)).expect("the Peacekeeper stands");
            assert!(sc_sim::stasis::holds(held), "held in stasis at the end");
        },
    }
}

/// [`psion`]'s last tick, 5:37.5.
const PSION_END: Tick = secs(337.5);

/// The Psion (`factions/colonists/units/psion.md`): player 1, with a Bio Portal (1), an Egress Node (2), a Psionic
/// Amplifier (3), and 500 Space Crystals set by a debug command, of which its price takes 200 (its Essence and Flux as
/// Space Crystals: `sc_sim::defs::ColonistsRules::refined_as_crystals`), trains one (7) in tick 3. Player 2's Raptor
/// (4) and Peacekeeper (5) stand in its way, and a Missile Turret (6) far off keeps player 2 in the game. The Psion
/// Disables the Raptor, launches a Phase Anchor and Shifts to it, then Preservations itself with a Move queued before
/// the cast and another behind it (the stasis drops it; 75 energy takes 3200 ticks to come back after the Disable), and
/// fights the Peacekeeper in melee.
pub(crate) fn psion() -> Game {
    use ObjectKind::{EgressNode, MissileTurret, Peacekeeper, Psion, PsionicAmplifier, Raptor};
    use sc_sim::defs::{OnSelfEffect, OnUnitEffect};
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{Ability, DebugCommand, Faction, OrderKind, ProductionCommand, SimConfig, SpawnAt, Target, Tech};
    let gdo = Some(PlayerId(2));
    let builder = ScenarioBuilder::new(&open(40, 20))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Gdo)
        .spawn(BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(6, 8)))
        .spawn(EgressNode, Some(P1), SpawnAt::Tile(TilePos::new(1, 14)))
        .spawn(PsionicAmplifier, Some(P1), SpawnAt::Tile(TilePos::new(12, 3)))
        .spawn(Raptor, gdo, SpawnAt::Point(TilePos::new(14, 9).center()))
        .spawn(Peacekeeper, gdo, SpawnAt::Point(TilePos::new(26, 12).center()))
        .spawn(MissileTurret, gdo, SpawnAt::Tile(TilePos::new(37, 17)));
    let player = |command| PlayerCommand { player: P1, command };
    let ability = |tick, ability| {
        (
            tick,
            player(Command::Ability {
                units: vec![ObjectId(7)],
                ability,
            }),
        )
    };
    let queued = |tick, kind| {
        (
            tick,
            player(Command::Order {
                units: vec![ObjectId(7)],
                kind,
                queue: true,
            }),
        )
    };
    let go = |x, y| OrderKind::Move(Target::Point(TilePos::new(x, y).center()));
    let commands = vec![
        (1, grant(P1, Tech::Preservation)),
        (
            1,
            player(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 500,
                supplies: 0,
                alloys: 0,
                essence: 0,
                flux: 0,
            })),
        ),
        (
            3,
            player(Command::Production {
                objects: vec![ObjectId(1)],
                command: ProductionCommand::Train(Psion),
            }),
        ),
        ability(
            secs(27.5),
            Ability::CastOn {
                spell: OnUnitEffect::Disable,
                target: ObjectId(4),
            },
        ),
        ability(
            secs(43.75),
            Ability::PhaseAnchor {
                at: TilePos::new(11, 8).center(),
            },
        ),
        ability(secs(44.5), Ability::PhaseShift),
        queued(secs(128.75), go(20, 12)),
        queued(
            secs(128.75) + 1,
            OrderKind::CastSelf {
                spell: OnSelfEffect::Stasis,
            },
        ),
        queued(secs(128.75) + 2, go(22, 12)),
        (
            secs(160.0),
            player(Command::Order {
                units: vec![ObjectId(7)],
                kind: OrderKind::Attack(ObjectId(5)),
                queue: false,
            }),
        ),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: PSION_END,
        during: |_, sim| {
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            let psion = sim.object(ObjectId(7)).expect("the Psion stands");
            assert_eq!(psion.kind, ObjectKind::Psion);
            assert!(sim.object(ObjectId(5)).is_none(), "the Peacekeeper is dead");
        },
    }
}

/// [`carrier`]'s last tick.
const CARRIER_END: Tick = secs(225.0);

/// What [`carrier`]'s `during` saw, for its `expect`.
#[derive(Debug, Default)]
struct CarrierLog {
    /// Each Talon `Boarded`, with its tick.
    boarded: Vec<(Tick, u32)>,
    /// Each Talon `TalonLaunched`, with its tick and whether it left overcharged.
    launched: Vec<(Tick, u32, bool)>,
    /// Each Talon `ThrownOut`, likewise.
    thrown: Vec<(Tick, u32, bool)>,
    /// Each unit produced, with its tick.
    produced: Vec<(Tick, u32)>,
    /// Each object that died, with its tick.
    died: Vec<(Tick, u32)>,
    /// Each tick a Talon aboard the Carrier turned Charged.
    charged: Vec<(Tick, u32)>,
    /// The Talons Charged aboard in the last tick.
    charged_now: BTreeSet<u32>,
    /// Whether Talon 15 has been hurt yet.
    hurt: bool,
    /// The first tick after that it is aboard at its MaxHP.
    repaired: Option<Tick>,
    /// Each Talon's Shields in the last tick.
    shields: BTreeMap<u32, f32>,
    /// Talon-ticks gaining the aura's 0.375 Shields inside it.
    inside: u32,
    /// Talon-ticks gaining the natural 0.25 outside it.
    outside: u32,
    /// Any other gain under 1 by a Talon clear of the aura's edge, but the one that fills its Shields (the
    /// regeneration's last tick, cut short at its MaxShields): its tick, the Talon, the gain, the distance.
    /// None.
    odd: Vec<(Tick, u32, f32, f32)>,
    /// The passengers at [`CARRIER_STOPPED`], and whether the Peacekeeper is alive and visible to P1.
    stopped: Option<(Vec<u32>, bool, bool)>,
}

thread_local! {
    static CARRIER_LOG: std::cell::RefCell<CarrierLog> = std::cell::RefCell::new(CarrierLog::default());
}

/// The tick [`carrier`] checks its stopped launch.
const CARRIER_STOPPED: Tick = secs(153.3125);

/// The Carrier (`factions/colonists/units/carrier.md`): two Talons delivered aboard by the rally and two that Enter it,
/// charged and repaired aboard; Launch Talons on a Raptor, the re-entry, and a launch on a Peacekeeper that stops as it
/// leaves P1's sight; the Carrier destroyed over Rocketmen, throwing out its Talons.
pub(crate) fn carrier() -> Game {
    use ObjectKind::{
        Carrier, Dragonfly, EgressNode, NavigationSpire, Peacekeeper, Raptor, Rocketman, StarPortal, Talon,
    };
    use sc_sim::testing::ScenarioBuilder;
    use sc_sim::{DebugCommand, Faction, OrderKind, ProductionCommand, SimConfig, SpawnAt, Target};
    let gdo = Some(PlayerId(2));
    let tile = |x, y| SpawnAt::Tile(TilePos::new(x, y));
    let at = |x, y| SpawnAt::Point(TilePos::new(x, y).center());
    let builder = ScenarioBuilder::new(&open(48, 28))
        .faction(P1, Faction::Colonists)
        .faction(PlayerId(2), Faction::Gdo)
        .spawn(StarPortal, Some(P1), tile(5, 8))
        .spawn(NavigationSpire, Some(P1), tile(2, 15))
        .spawn(EgressNode, Some(P1), tile(1, 1))
        .spawn(EgressNode, Some(P1), tile(1, 4))
        .spawn(EgressNode, Some(P1), tile(36, 3))
        .spawn(Talon, Some(P1), at(12, 15))
        .spawn(Talon, Some(P1), at(12, 17))
        .spawn(Dragonfly, gdo, at(12, 10))
        .spawn(Raptor, gdo, at(28, 10))
        .spawn(Peacekeeper, gdo, at(37, 14))
        .spawn(Rocketman, gdo, at(14, 24))
        .spawn(Rocketman, gdo, at(16, 24))
        .spawn(Rocketman, gdo, at(15, 26));
    let p1 = |command| PlayerCommand { player: P1, command };
    let p2 = |command| PlayerCommand {
        player: PlayerId(2),
        command,
    };
    let train = |tick, kind| {
        (
            tick,
            p1(Command::Production {
                objects: vec![ObjectId(1)],
                command: ProductionCommand::Train(kind),
            }),
        )
    };
    let to = |x, y| Target::Point(TilePos::new(x, y).center());
    let commands = vec![
        (
            1,
            p1(Command::Debug(DebugCommand::SetResources {
                player: P1,
                crystals: 1000,
                supplies: 0,
                alloys: 0,
                essence: 0,
                flux: 0,
            })),
        ),
        train(3, Carrier),
        train(4, Talon),
        train(5, Talon),
        (5, order(PlayerId(2), [8], OrderKind::Attack(ObjectId(6)))),
        (5, order(P1, [6, 7], OrderKind::Attack(ObjectId(8)))),
        (secs(12.5), order(P1, [6], OrderKind::Move(to(5, 11)))),
        (secs(12.5), order(P1, [7], OrderKind::Move(to(7, 12)))),
        (
            secs(62.5),
            p1(Command::Production {
                objects: vec![ObjectId(1)],
                command: ProductionCommand::SetRally(Target::Object(ObjectId(14))),
            }),
        ),
        (secs(88.75), order(P1, [6], OrderKind::Enter(ObjectId(14)))),
        (secs(89.375), order(P1, [7], OrderKind::Enter(ObjectId(14)))),
        (secs(96.875), order(P1, [14], OrderKind::Move(to(25, 8)))),
        (
            secs(119.375),
            order(P1, [14], OrderKind::LaunchTalons(Target::Object(ObjectId(9)))),
        ),
        (secs(121.25), order(P1, [14], OrderKind::Move(to(20, 8)))),
        (secs(134.375), order(P1, [6, 7, 15, 16], OrderKind::Move(to(20, 9)))),
        (secs(140.625), order(P1, [6, 7, 15, 16], OrderKind::Enter(ObjectId(14)))),
        // The Peacekeeper walks to the Carrier's sight, turns there and walks off again, in and out of it.
        (secs(145.9375), order(PlayerId(2), [10], OrderKind::Move(to(27, 6)))),
        (
            secs(145.9375) + 1,
            p2(Command::Order {
                units: vec![ObjectId(10)],
                kind: OrderKind::Move(to(47, 6)),
                queue: true,
            }),
        ),
        (
            secs(152.1875),
            order(P1, [14], OrderKind::LaunchTalons(Target::Object(ObjectId(10)))),
        ),
        (secs(162.5), order(P1, [14], OrderKind::Move(to(15, 20)))),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: CARRIER_END,
        during: |tick, sim| {
            if tick == 1 {
                CARRIER_LOG.set(CarrierLog::default());
            }
            CARRIER_LOG.with_borrow_mut(|log| {
                let over = |id: ObjectId| sim.object(id).is_some_and(|o| sc_sim::overcharge::raise(o) > 0.0);
                for e in sim.events() {
                    match *e {
                        SimEvent::Boarded { unit, .. } => log.boarded.push((tick, unit.0)),
                        SimEvent::TalonLaunched { unit, .. } => log.launched.push((tick, unit.0, over(unit))),
                        SimEvent::ThrownOut { unit, .. } => log.thrown.push((tick, unit.0, over(unit))),
                        SimEvent::UnitProduced { unit, .. } => log.produced.push((tick, unit.0)),
                        SimEvent::Died { id, .. } => log.died.push((tick, id.0)),
                        _ => {}
                    }
                }
                let aboard = sim.passengers(ObjectId(14));
                let charged: BTreeSet<u32> = aboard
                    .iter()
                    .filter(|h| h.charge.is_charged())
                    .map(|h| h.object.id.0)
                    .collect();
                log.charged
                    .extend(charged.difference(&log.charged_now).map(|&n| (tick, n)));
                log.charged_now = charged;
                log.hurt |= sim.object(ObjectId(15)).is_some_and(|o| o.hp < o.max_hp());
                if log.hurt
                    && log.repaired.is_none()
                    && aboard
                        .iter()
                        .any(|h| h.object.id == ObjectId(15) && h.object.hp == h.object.max_hp())
                {
                    log.repaired = Some(tick);
                }
                if tick == CARRIER_STOPPED {
                    let mut ids: Vec<u32> = aboard.iter().map(|h| h.object.id.0).collect();
                    ids.sort_unstable();
                    let pk = sim.object(ObjectId(10));
                    log.stopped = Some((ids, pk.is_some(), pk.is_some_and(|o| sim.is_visible(P1, o))));
                }
                // The aura (`factions/colonists/units/carrier.md`), read with a margin either side of its edge.
                let Some(c) = sim.object(ObjectId(14)) else { return };
                for o in sim
                    .objects()
                    .filter(|o| o.owner == Some(P1) && o.kind == ObjectKind::Talon)
                {
                    let now = o.shields.unwrap_or(0.0);
                    let Some(before) = log.shields.insert(o.id.0, now) else {
                        continue;
                    };
                    let gain = now - before;
                    let d = o.pos.distance(c.pos) / 64.0;
                    if gain <= 0.0 || gain >= 1.0 || (5.5..=6.5).contains(&d) {
                        continue;
                    }
                    match d < 5.5 {
                        true if (gain - per_sec(6.0)).abs() < 1e-4 => log.inside += 1,
                        false if (gain - per_sec(4.0)).abs() < 1e-4 => log.outside += 1,
                        _ if o.max_shields().is_some_and(|max| (max - now).abs() < 1e-4) => {}
                        _ => log.odd.push((tick, o.id.0, gain, d)),
                    }
                }
            });
            assert!(sim.outcome().is_none(), "tick {}: the game ended", sim.tick());
        },
        expect: |sim| {
            CARRIER_LOG.with_borrow(|log| {
                // Delivered aboard: the two Talons trained with the rally on the Carrier board it in the tick they are
                // produced (`factions/colonists/units/carrier.md > Rally into the Carrier`).
                // The Carrier (ordered in tick 3) takes 60 s, then each Talon 25 s (`CARRIER` and `TALON` defs'
                // `frames`): the first Talon is out 2 ticks past the two builds, the second a build later.
                let first_talon = 3 + secs(60.0) + secs(25.0) - 1;
                for delivered in [(first_talon, 15), (first_talon + secs(25.0), 16)] {
                    assert!(
                        log.produced.contains(&delivered),
                        "{delivered:?} produced: {:?}",
                        log.produced
                    );
                }
                // Boarding: Talons A and B Enter it, and the two produced with the rally on it fly to it: 15, 6, 7, 16.
                // Its Attack on the Dragonfly over by tick 140, Talon 6, idle at (1351, 589), engages the Raptor,
                // 480 su off and inside its acquisition reach, 9 grid units (its SightRange of 10 less 1:
                // `systems/controls/behaviors.md > Active during Idle`), and hits it in ticks 165 and 217, the second
                // as its leash takes it back: 8.75 from behind and 7 from its side (a Talon's 8 less the Raptor's
                // PointArmor 1, `systems/combat.md > DirectionalArmor`), from its 130 HP to 114.25. The Raptor, idle
                // far to the east, comes into the Carrier's sight as the Carrier moves east; the first stream, launched
                // at it from tick 3820, takes 101.5 more (its Talons' 15 hits: 11 of 7, 3 of 5.25 from its front and 1
                // of 8.75) and leaves it at 12.75 (checked below). At the Enter (tick 4500) all four board on reaching
                // the Carrier (`factions/colonists/units/carrier.md > Carrying Talons`), each once, in the order they
                // arrive: 6 and 7, 70 to 110 su from it, in the tick of the order, then 15 and 16, 165 and 280 su from
                // it, 74 and 133 ticks on: 4574 and 4633.
                let boarded = [
                    (2722, 15),
                    (2904, 6),
                    (2914, 7),
                    (3522, 16),
                    (4500, 6),
                    (4500, 7),
                    (4574, 15),
                    (4633, 16),
                ];
                assert_eq!(log.boarded, boarded);
                // Charged one at a time, in the order they boarded (`... > Service aboard`), each 256 ticks (8 s) after
                // the one before; the first, 15, starts on boarding.
                let charge = secs(8.0);
                let charged = [
                    (first_talon + charge, 15),
                    (first_talon + 2 * charge, 6),
                    (first_talon + 3 * charge, 7),
                    (3522 + charge, 16),
                    (4499 + charge, 6),
                ];
                assert_eq!(log.charged, charged);
                // Repair aboard (`... > Service aboard`): no Talon loses HP, so nothing is repaired.
                assert_eq!((log.hurt, log.repaired), (false, None));
                // The launches (`... > Launch Talons`): on the Raptor, every Talon in a stream, one per
                // `launch_interval` of 0.5 s, the Charged ones overcharged; on the Peacekeeper, the same stream in the
                // order they boarded, 6 the only one Charged by then (4755, 256 ticks after it boarded). The
                // Peacekeeper walks to the Carrier's sight in tick 4670 and into it by tick 4848, 1.8 to 7.2 su a tick
                // in its strides, and turns off east there; Talons launched at it carry its sight, so its walk off
                // doesn't stop the stream (the Talons' sight, 10 grid units, reaches farther than the Carrier's, 9).
                let (stream, gap) = (secs(119.375), secs(0.5));
                let second = secs(152.1875);
                let launched = [
                    (stream, 15, true),
                    (stream + gap, 6, true),
                    (stream + 2 * gap, 7, true),
                    (stream + 3 * gap, 16, true),
                    (second, 6, true),
                    (second + gap, 7, false),
                    (second + 2 * gap, 15, false),
                    (second + 3 * gap, 16, false),
                ];
                assert_eq!(log.launched, launched);
                assert_eq!(log.stopped, Some((vec![16], true, true)));
                // The Raptor survives the first stream; the Carrier dies with no Talon aboard, so none is thrown out.
                assert_eq!(sim.object(ObjectId(9)).and_then(|o| o.hp), Some(7.75), "the Raptor");
                assert!(log.died.contains(&(5842, 14)), "the Carrier: {:?}", log.died);
                assert!(log.thrown.is_empty(), "{:?}", log.thrown);
                assert!(log.odd.is_empty(), "{:?}", log.odd);
            });
        },
    }
}
