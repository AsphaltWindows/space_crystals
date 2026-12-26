//! The Colonists' portals from the command panel: a selected Robo Portal or Bio Portal shows the production panel built
//! from its `ProductionDef`, as the Barracks does (`production`, `rally`): Q trains its unit (the Drone, the Sabre
//! Legionnaire), X cancels the last one queued, and C or a right-click sets its rally point. At the Beacon Capacity a
//! Train stays available and queues, and the portal waits for room and starts by itself once there is.

use bevy::prelude::*;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{
    Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerId, ProductionCommand, Rally, SpawnAt, UpgradeCommand,
};
use space_crystals::command_ui::feedback::{NO_CRYSTALS_TEXT, requires_text};
use space_crystals::command_ui::{ButtonLook, PanelButton, PanelCommand};
use space_crystals::hud::command_panel::CommandButton;
use space_crystals::hud::info_panel::hint::CommandHint;

use super::armory::feedback;
use super::*;
use KeyCode::{KeyC, KeyE, KeyQ, KeyV, KeyW, KeyX};

const P1: PlayerId = PlayerId(1);

/// Player 1's portals in [`portal_game`], by id, and the centres of their footprints, where they are drawn (the map
/// is flat).
const ROBO_PORTAL: u32 = 1;
const BIO_PORTAL: u32 = 2;
const ROBO_PORTAL_AT: Vec2 = Vec2::new(1152.0, 896.0); // tiles (16, 12) to (19, 15)
const BIO_PORTAL_AT: Vec2 = Vec2::new(1632.0, 864.0); // tiles (24, 12) to (26, 14)

/// Bare ground in the world view, away from both portals.
const GROUND: Vec2 = Vec2::new(2000.0, 650.0);

/// A game of player 1, the Colonists, with a Robo Portal and a Bio Portal in the world view (5 Beacon Capacity
/// each), `drones` Drones off screen, which take it up, and `crystals` Space Crystals, set up as [`game`] does.
fn portal_game(drones: usize, crystals: u32) -> App {
    let mut builder = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Colonists)
        .spawn(ObjectKind::RoboPortal, Some(P1), SpawnAt::Tile(TilePos::new(16, 12)))
        .spawn(ObjectKind::BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(24, 12)));
    for i in 0..drones {
        let at = Vec2::new(100.0 + 40.0 * i as f32, 2900.0);
        builder = builder.spawn(ObjectKind::Drone, Some(P1), SpawnAt::Point(at));
    }
    let mut app = game_of(builder.build());
    set_crystals(&mut app, crystals);
    app
}

/// The buttons the HUD shows: slot, button, look, label.
fn buttons(app: &mut App) -> Vec<(CommandSlot, PanelButton, ButtonLook, &'static str)> {
    let mut query = app.world_mut().query::<&CommandButton>();
    let mut shown: Vec<_> = query
        .iter(app.world())
        .map(|b| (b.slot, b.shown.button, b.shown.look, b.shown.label()))
        .collect();
    shown.sort_by_key(|(slot, ..)| *slot);
    shown
}

/// `factions/colonists/structures/robo_portal.md > Produces` and
/// `factions/colonists/structures/bio_portal.md > Produces`, in the production panel, with the units not in the game
/// yet unavailable in their slots and the others greyed without what they require (the Robo Portal's W Observer without
/// a Relay Array, the Bio Portal's W Slinger without an Exophysics Engine and its E Psion without a Psionic Amplifier):
/// Q queues the unit and pays, X takes it off the queue and refunds it, C then a click sets the rally point, and so
/// does a right-click (`systems/controls/interface.md > Production Building Default Right-Click`).
#[test]
fn a_portal_trains_in_q_cancels_in_x_and_rallies_in_c() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelProduction, SetRallyPoint, Train};
    let c = PanelButton::Command;
    let cases = [
        (
            ROBO_PORTAL,
            ROBO_PORTAL_AT,
            ObjectKind::Drone,
            "DR",
            50,
            vec![
                (slot(0, 1), c(Train(ObjectKind::Observer)), Disabled, "OB"),
                (slot(0, 2), c(Train(ObjectKind::Transporter)), Disabled, "TP"),
            ],
        ),
        (
            BIO_PORTAL,
            BIO_PORTAL_AT,
            ObjectKind::SabreLegionnaire,
            "SL",
            100,
            vec![
                (slot(0, 1), c(Train(ObjectKind::SlingerMissile)), Disabled, "SLM"),
                (slot(0, 2), c(Train(ObjectKind::Psion)), Disabled, "PSI"),
            ],
        ),
    ];
    for (portal, at, kind, label, cost, planned) in cases {
        let mut app = portal_game(0, 1000);
        click(&mut app, at, &[]);
        assert_eq!(selected(&app), [portal]);
        let mut shown = vec![(slot(0, 0), c(Train(kind)), Common, label)];
        shown.extend(planned);
        shown.extend([
            (CommandSlot::CANCEL_PRODUCTION, c(CancelProduction), Disabled, "Cancel"),
            (CommandSlot::RALLY_POINT, c(SetRallyPoint), Common, "Rally"),
        ]);
        if portal == BIO_PORTAL {
            shown.push((v(), c(PanelCommand::Upgrade(ObjectKind::HeavyPortal)), Common, "Upgr."));
        }
        assert_eq!(buttons(&mut app), shown);

        tap(&mut app, &[], KeyQ);
        assert_eq!(productions(&app), [(P1, vec![portal], ProductionCommand::Train(kind))]);
        assert_eq!((production_of(&app, portal).queue.len(), bank(&app)), (1, 1000 - cost));
        tap(&mut app, &[], KeyX);
        assert_eq!(
            productions(&app)[1],
            (P1, vec![portal], ProductionCommand::CancelProduction)
        );
        assert_eq!((production_of(&app, portal).queue.len(), bank(&app)), (0, 1000));

        tap(&mut app, &[], KeyC);
        click(&mut app, GROUND, &[]);
        let rally = production_of(&app, portal).rally;
        assert!(matches!(rally, Some(Rally::Point(p)) if near(p, GROUND)), "{rally:?}");
        let elsewhere = GROUND + Vec2::new(-300.0, 50.0);
        right_click(&mut app, elsewhere, &[]);
        let rally = production_of(&app, portal).rally;
        assert!(
            matches!(rally, Some(Rally::Point(p)) if near(p, elsewhere)),
            "{rally:?}"
        );
        assert_eq!(orders(&app), [], "no unit orders");
    }
}

/// A portal's Train stays available at its Beacon Capacity (two portals: 10, and ten Drones), the capacity being
/// checked when production starts, not when a unit is queued: Q queues the Drone, paid, and it waits at 0%. Once a
/// Drone is gone there is room, and the portal starts it by itself.
#[test]
fn a_portal_at_its_beacon_capacity_queues_and_starts_once_there_is_room() {
    let mut app = portal_game(10, 1000);
    click(&mut app, ROBO_PORTAL_AT, &[]);
    let q = |app: &mut App| buttons(app).into_iter().find(|b| b.0 == slot(0, 0)).map(|b| b.2);
    assert_eq!(q(&mut app), Some(ButtonLook::Common), "at the capacity");
    tap(&mut app, &[], KeyQ);
    let train = ProductionCommand::Train(ObjectKind::Drone);
    assert_eq!(productions(&app), [(P1, vec![ROBO_PORTAL], train)]);
    let production = production_of(&app, ROBO_PORTAL);
    assert_eq!(
        (production.queue.len(), production.progress, production.blocked),
        (1, 0, true)
    );
    assert_eq!(bank(&app), 950);
    let drone = ObjectId(3);
    submit(&mut app, P1, Command::Debug(DebugCommand::Remove { id: drone }));
    updates(&mut app, 2);
    let production = production_of(&app, ROBO_PORTAL);
    assert!(production.progress > 0 && !production.blocked, "it starts by itself");
}

/// The Robo Portal's W is the Observer: greyed without a Relay Array (`Requires a Relay Array`), live once one stands,
/// where W queues it and pays 100 Space Crystals (its 50 Essence charged as Space Crystals:
/// `sc_sim::defs::ColonistsRules::refined_as_crystals`). A selected Observer's panel has Move, Hold Position, Patrol
/// and Stop live, Reverse greyed, and no Attack or Attack Ground.
#[test]
fn the_robo_portals_w_is_the_observer_once_a_relay_array_stands() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::Train;
    let w = |app: &mut App| buttons(app).into_iter().find(|b| b.0 == slot(0, 1)).unwrap();
    let observer = PanelButton::Command(Train(ObjectKind::Observer));
    let mut app = portal_game(0, 1000);
    click(&mut app, ROBO_PORTAL_AT, &[]);
    assert_eq!(w(&mut app), (slot(0, 1), observer, Disabled, "OB"));
    // Low enough in the world view that a box around it starts below the top bar.
    let observer_at = GROUND + Vec2::new(0.0, 200.0);

    let builder = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Colonists)
        .spawn(ObjectKind::RoboPortal, Some(P1), SpawnAt::Tile(TilePos::new(16, 12)))
        .spawn(ObjectKind::RelayArray, Some(P1), SpawnAt::Tile(TilePos::new(40, 30)))
        .spawn(ObjectKind::Observer, Some(P1), SpawnAt::Point(observer_at));
    let mut app = game_of(builder.build());
    set_crystals(&mut app, 1000);
    click(&mut app, ROBO_PORTAL_AT, &[]);
    assert_eq!(w(&mut app), (slot(0, 1), observer, Common, "OB"));
    tap(&mut app, &[], KeyW);
    assert_eq!(
        productions(&app),
        [(P1, vec![ROBO_PORTAL], ProductionCommand::Train(ObjectKind::Observer))]
    );
    assert_eq!(bank(&app), 1000 - 100);

    drag(
        &mut app,
        observer_at - Vec2::splat(150.0),
        observer_at + Vec2::splat(150.0),
    );
    assert_eq!((selected(&app), pos(&app, 3)), (vec![3], observer_at));
    let shown = buttons(&mut app);
    let look = |at| shown.iter().find(|b| b.0 == at).map(|b| (b.2, b.3));
    assert_eq!(look(slot(0, 0)), Some((Common, "Move")));
    assert_eq!(look(slot(0, 1)).map(|(look, _)| look), Some(ButtonLook::Unavailable));
    assert_eq!(look(slot(0, 2)), Some((Common, "Hold")));
    assert_eq!(look(slot(1, 1)), Some((Common, "Patrol")));
    assert_eq!(look(slot(1, 0)), None, "no Attack");
    assert_eq!(look(slot(1, 2)), None, "no Attack Ground");
}

/// The Robo Portal's E is the Transporter (`factions/colonists/units/transporter.md > Unit Prerequisite`): with only a
/// Relay Array standing it stays greyed, and E queues nothing and says it requires a Fusion Core; once a Fusion Core
/// stands too it is live, and E queues it and pays 150 Space Crystals (its 100 Essence charged as Space Crystals:
/// `sc_sim::defs::ColonistsRules::refined_as_crystals`).
#[test]
fn the_robo_portals_e_stays_greyed_with_only_a_relay_array_standing() {
    use ButtonLook::{Common, Disabled};
    let e = |app: &mut App| buttons(app).into_iter().find(|b| b.0 == slot(0, 2)).unwrap();
    let transporter = PanelButton::Command(PanelCommand::Train(ObjectKind::Transporter));
    let game = |fusion_core: bool| {
        let mut builder = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
            .faction(P1, Faction::Colonists)
            .spawn(ObjectKind::RoboPortal, Some(P1), SpawnAt::Tile(TilePos::new(16, 12)))
            .spawn(ObjectKind::RelayArray, Some(P1), SpawnAt::Tile(TilePos::new(40, 30)));
        if fusion_core {
            builder = builder.spawn(ObjectKind::FusionCore, Some(P1), SpawnAt::Tile(TilePos::new(48, 30)));
        }
        let mut app = game_of(builder.build());
        set_crystals(&mut app, 1000);
        click(&mut app, ROBO_PORTAL_AT, &[]);
        app
    };
    let mut app = game(false);
    assert_eq!(e(&mut app), (slot(0, 2), transporter, Disabled, "TP"));
    tap(&mut app, &[], KeyE);
    let fusion_core = requires_text(ObjectKind::FusionCore);
    assert_eq!((productions(&app), feedback(&app)), (vec![], Some(fusion_core)));
    let mut app = game(true);
    assert_eq!(e(&mut app), (slot(0, 2), transporter, Common, "TP"));
    tap(&mut app, &[], KeyE);
    let train = ProductionCommand::Train(ObjectKind::Transporter);
    assert_eq!(productions(&app), [(P1, vec![ROBO_PORTAL], train)]);
    assert_eq!(bank(&app), 1000 - 150);
}

/// The Bio Portal's E is the Psion, priced in Essence and Flux (`factions/colonists/units/psion.md > Placeholder
/// stats`), charged as 200 Space Crystals (`sc_sim::defs::ColonistsRules::refined_as_crystals`): with a Psionic
/// Amplifier, 199 Space Crystals and 150 Flux it is greyed, E queues nothing and says why, and its hint gives what it
/// charges and what the bank lacks.
#[test]
fn the_bio_portals_e_is_greyed_for_want_of_the_psions_crystals() {
    let builder = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Colonists)
        .spawn(ObjectKind::BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(24, 12)))
        .spawn(
            ObjectKind::PsionicAmplifier,
            Some(P1),
            SpawnAt::Tile(TilePos::new(40, 30)),
        );
    let mut app = game_of(builder.build());
    let set = DebugCommand::SetResources {
        player: P1,
        crystals: 199,
        supplies: 0,
        alloys: 0,
        essence: 0,
        flux: 150,
    };
    submit(&mut app, P1, Command::Debug(set));
    app.update();
    click(&mut app, BIO_PORTAL_AT, &[]);
    let psion = PanelButton::Command(PanelCommand::Train(ObjectKind::Psion));
    assert_eq!(
        button_at(&mut app, slot(0, 2)),
        Some((psion, ButtonLook::Disabled, "PSI"))
    );
    tap(&mut app, &[], KeyE);
    assert_eq!((productions(&app), feedback(&app)), (vec![], Some(NO_CRYSTALS_TEXT)));
    assert_eq!(
        hint_over(&mut app, slot(0, 2)).as_deref(),
        Some("E: Train Psion (200 Space Crystals; not enough Space Crystals)")
    );
}

/// The hint shown with the pointer over `slot`'s button, if any.
fn hint_over(app: &mut App, slot: CommandSlot) -> Option<String> {
    let surface = app.world().resource::<SurfaceSize>().logical();
    input(app).cursor = Some(CommandGrid::on(surface).slot_rect(slot).center());
    app.update();
    let mut query = app.world_mut().query_filtered::<(&Text, &Node), With<CommandHint>>();
    let (text, node) = query.single(app.world()).expect("one hint");
    (node.display != Display::None).then(|| text.0.clone())
}

/// The Bio Portals in [`upgrade_game`], with the Heavy Portal, and where they are drawn: the first, the second below
/// it, and the Heavy Portal to their right.
const BIO_A: u32 = 1;
const BIO_B: u32 = 2;
const HEAVY: u32 = 3;
const BIO_A_AT: Vec2 = Vec2::new(1632.0, 864.0); // tiles (24, 12) to (26, 14)
const BIO_B_AT: Vec2 = Vec2::new(1632.0, 1248.0); // tiles (24, 18) to (26, 20)
const HEAVY_AT: Vec2 = Vec2::new(2144.0, 864.0); // from tile (32, 12)

/// The upgrade's V, in slot 11.
fn v() -> CommandSlot {
    slot(2, 3)
}

/// A game of player 1, the Colonists, with two Bio Portals and a Heavy Portal in the world view, and `crystals` Space
/// Crystals.
fn upgrade_game(crystals: u32) -> App {
    let builder = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Colonists)
        .spawn(ObjectKind::BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(24, 12)))
        .spawn(ObjectKind::BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(24, 18)))
        .spawn(ObjectKind::HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(32, 12)));
    let mut app = game_of(builder.build());
    set_crystals(&mut app, crystals);
    app
}

/// What the buttons show at `at`: button, look, label.
fn button_at(app: &mut App, at: CommandSlot) -> Option<(PanelButton, ButtonLook, &'static str)> {
    buttons(app).into_iter().find(|b| b.0 == at).map(|b| (b.1, b.2, b.3))
}

/// Every upgrade command given so far, as the sim received them: player, buildings, command.
fn upgrades(app: &App) -> Vec<(PlayerId, Vec<u32>, UpgradeCommand)> {
    let recorded = app.world().resource::<RecordedInputs>();
    let pending = app.world().resource::<PendingCommands>();
    let commands = recorded.ticks.iter().flat_map(|t| t.commands.iter()).chain(&pending.0);
    commands
        .filter_map(|c| match &c.command {
            Command::Upgrade { objects, command } => {
                Some((c.player, objects.iter().map(|id| id.0).collect(), *command))
            }
            _ => None,
        })
        .collect()
}

/// Every line of every text the HUD shows.
fn lines(app: &mut App) -> Vec<String> {
    let mut query = app.world_mut().query::<&Text>();
    (query.iter(app.world()))
        .flat_map(|t| t.0.lines().map(str::to_string).collect::<Vec<_>>())
        .collect()
}

/// The Bio Portal's V is its upgrade to the Heavy Portal (`factions/colonists/structures/README.md > Portal Upgrade
/// Line > Upgrading a portal`): live with an empty queue, greyed with a unit queued, and pressed it upgrades each
/// selected portal, paying for each.
#[test]
fn the_bio_portals_v_is_live_with_an_empty_queue_and_upgrades_every_selected_portal() {
    use ButtonLook::{Common, Disabled};
    let upgrade = PanelButton::Command(PanelCommand::Upgrade(ObjectKind::HeavyPortal));
    let mut app = upgrade_game(1000);
    click(&mut app, BIO_A_AT, &[]);
    assert_eq!(button_at(&mut app, v()), Some((upgrade, Common, "Upgr.")));
    tap(&mut app, &[], KeyQ);
    assert_eq!(button_at(&mut app, v()), Some((upgrade, Disabled, "Upgr.")));
    tap(&mut app, &[], KeyV);
    assert_eq!(upgrades(&app), [], "greyed, V sends nothing");
    tap(&mut app, &[], KeyX);
    assert_eq!(button_at(&mut app, v()), Some((upgrade, Common, "Upgr.")));

    click(&mut app, BIO_A_AT, &[]);
    add_box(&mut app, BIO_B_AT);
    assert_eq!(selected(&app), [BIO_A, BIO_B]);
    let before = bank(&app);
    tap(&mut app, &[], KeyV);
    assert_eq!(
        upgrades(&app),
        [(P1, vec![BIO_A, BIO_B], UpgradeCommand::Start)],
        "one command for both"
    );
    assert_eq!(before - bank(&app), 200);
}

/// During an upgrade the portal's production is greyed, its X is Cancel Upgrade, which gives the Space Crystals back,
/// and its C still sets the rally point.
#[test]
fn during_an_upgrade_production_is_greyed_x_cancels_it_and_c_still_rallies() {
    use ButtonLook::{Common, Disabled};
    let mut app = upgrade_game(1000);
    click(&mut app, BIO_A_AT, &[]);
    tap(&mut app, &[], KeyV);
    assert_eq!(bank(&app), 1000 - 100);
    let train = PanelButton::Command(PanelCommand::Train(ObjectKind::SabreLegionnaire));
    assert_eq!(button_at(&mut app, slot(0, 0)), Some((train, Disabled, "SL")));
    let cancel = PanelButton::Command(PanelCommand::CancelUpgrade);
    assert_eq!(
        button_at(&mut app, CommandSlot::CANCEL_PRODUCTION),
        Some((cancel, Common, "Cancel"))
    );
    tap(&mut app, &[], KeyQ);
    assert_eq!(productions(&app), [], "greyed, Q sends nothing");

    tap(&mut app, &[], KeyC);
    click(&mut app, GROUND, &[]);
    let rally = production_of(&app, BIO_A).rally;
    assert!(matches!(rally, Some(Rally::Point(p)) if near(p, GROUND)), "{rally:?}");

    click(&mut app, BIO_A_AT, &[]);
    tap(&mut app, &[], KeyX);
    assert_eq!(
        upgrades(&app),
        [
            (P1, vec![BIO_A], UpgradeCommand::Start),
            (P1, vec![BIO_A], UpgradeCommand::Cancel)
        ]
    );
    assert_eq!(bank(&app), 1000);
    assert_eq!(button_at(&mut app, v()).map(|b| b.1), Some(Common));
}

/// The Heavy Portal's panel (`factions/colonists/structures/heavy_portal.md > ObjectInterfaceState`): the Lancer live
/// in Q (greyed without its 125 Space Crystals), its Shield Battery in W (greyed without a Fusion Core and a Structural Analyzer, live with both), the Warden in E (greyed without an Exophysics Engine, live with one), the
/// Demolisher in R (greyed without a Structural Analyzer, live with one), its upgrade to the Star Portal live in V, and
/// X and C.
#[test]
fn the_heavy_portals_panel_holds_the_lancer_the_demolisher_and_the_planned_entries_and_its_upgrade() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelProduction, SetRallyPoint, Train, Upgrade};
    let c = PanelButton::Command;
    let mut app = upgrade_game(124);
    click(&mut app, HEAVY_AT, &[]);
    assert_eq!(
        button_at(&mut app, slot(0, 0)),
        Some((c(Train(ObjectKind::Lancer)), Disabled, "LC"))
    );
    let mut app = upgrade_game(1000);
    click(&mut app, HEAVY_AT, &[]);
    assert_eq!(selected(&app), [HEAVY]);
    assert_eq!(
        buttons(&mut app),
        [
            (slot(0, 0), c(Train(ObjectKind::Lancer)), Common, "LC"),
            (slot(0, 1), c(Train(ObjectKind::ShieldBattery)), Disabled, "SB"),
            (slot(0, 2), c(Train(ObjectKind::Warden)), Disabled, "WD"),
            (slot(0, 3), c(Train(ObjectKind::Demolisher)), Disabled, "DM"),
            (CommandSlot::CANCEL_PRODUCTION, c(CancelProduction), Disabled, "Cancel"),
            (CommandSlot::RALLY_POINT, c(SetRallyPoint), Common, "Rally"),
            (v(), c(Upgrade(ObjectKind::StarPortal)), Common, "Upgr."),
        ]
    );
    // One of the two buildings the Shield Battery needs is not enough.
    let one = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Colonists)
        .spawn(ObjectKind::BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(24, 12)))
        .spawn(ObjectKind::BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(24, 18)))
        .spawn(ObjectKind::HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(32, 12)))
        .spawn(ObjectKind::FusionCore, Some(P1), SpawnAt::Tile(TilePos::new(48, 30)));
    let mut app = game_of(one.build());
    set_crystals(&mut app, 1000);
    click(&mut app, HEAVY_AT, &[]);
    assert_eq!(
        button_at(&mut app, slot(0, 1)),
        Some((c(Train(ObjectKind::ShieldBattery)), Disabled, "SB"))
    );
    // With a Structural Analyzer, an Exophysics Engine and a Fusion Core standing, W, E and R are live.
    let builder = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Colonists)
        .spawn(ObjectKind::BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(24, 12)))
        .spawn(ObjectKind::BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(24, 18)))
        .spawn(ObjectKind::HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(32, 12)))
        .spawn(
            ObjectKind::StructuralAnalyzer,
            Some(P1),
            SpawnAt::Tile(TilePos::new(40, 30)),
        )
        .spawn(
            ObjectKind::ExophysicsEngine,
            Some(P1),
            SpawnAt::Tile(TilePos::new(40, 36)),
        )
        .spawn(ObjectKind::FusionCore, Some(P1), SpawnAt::Tile(TilePos::new(48, 30)));
    let mut app = game_of(builder.build());
    set_banks(&mut app, 1000, 50, 100);
    click(&mut app, HEAVY_AT, &[]);
    assert_eq!(
        button_at(&mut app, slot(0, 1)),
        Some((c(Train(ObjectKind::ShieldBattery)), Common, "SB"))
    );
    assert_eq!(
        button_at(&mut app, slot(0, 2)),
        Some((c(Train(ObjectKind::Warden)), Common, "WD"))
    );
    assert_eq!(
        button_at(&mut app, slot(0, 3)),
        Some((c(Train(ObjectKind::Demolisher)), Common, "DM"))
    );
}

/// The Heavy Portal's W is the Shield Battery, priced in Space Crystals and Essence
/// (`factions/colonists/units/shield_battery.md`, its cost), charged as 200 Space Crystals
/// (`sc_sim::defs::ColonistsRules::refined_as_crystals`): with a Fusion Core, a Structural Analyzer, 199 Space Crystals
/// and 100 Essence it is greyed, W queues nothing and says why, and its hint gives what it charges and what the bank
/// lacks.
#[test]
fn the_heavy_portals_w_is_greyed_for_want_of_the_shield_batterys_crystals() {
    let builder = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Colonists)
        .spawn(ObjectKind::BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(24, 12)))
        .spawn(ObjectKind::BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(24, 18)))
        .spawn(ObjectKind::HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(32, 12)))
        .spawn(
            ObjectKind::StructuralAnalyzer,
            Some(P1),
            SpawnAt::Tile(TilePos::new(40, 30)),
        )
        .spawn(ObjectKind::FusionCore, Some(P1), SpawnAt::Tile(TilePos::new(48, 30)));
    let mut app = game_of(builder.build());
    set_banks(&mut app, 199, 0, 100);
    click(&mut app, HEAVY_AT, &[]);
    let battery = PanelButton::Command(PanelCommand::Train(ObjectKind::ShieldBattery));
    assert_eq!(
        button_at(&mut app, slot(0, 1)),
        Some((battery, ButtonLook::Disabled, "SB"))
    );
    tap(&mut app, &[], KeyW);
    assert_eq!((productions(&app), feedback(&app)), (vec![], Some(NO_CRYSTALS_TEXT)));
    assert_eq!(
        hint_over(&mut app, slot(0, 1)).as_deref(),
        Some("W: Train Shield Battery (200 Space Crystals; not enough Space Crystals)")
    );
}

/// An upgrading portal's InfoPanel says how far the upgrade is, `Upgrading to Heavy Portal: 50%` (placeholder line),
/// and the line is gone once it is done.
#[test]
fn an_upgrading_portal_shows_its_progress_in_the_info_panel() {
    let mut app = upgrade_game(1000);
    click(&mut app, BIO_A_AT, &[]);
    tap(&mut app, &[], KeyV);
    updates(&mut app, 480);
    let sim = app.world().resource::<SimRes>();
    let upgrade = sim
        .object(ObjectId(BIO_A))
        .expect("in the game")
        .stage_upgrade
        .expect("under upgrade");
    let percent = upgrade.progress.percent();
    assert!((40..=60).contains(&percent), "{percent}%");
    let line = format!("Upgrading to Heavy Portal: {percent}%");
    assert!(lines(&mut app).contains(&line), "{line}: {:?}", lines(&mut app));

    updates(&mut app, 800);
    let sim = app.world().resource::<SimRes>();
    assert_eq!(
        sim.object(ObjectId(BIO_A)).expect("in the game").kind,
        ObjectKind::HeavyPortal
    );
    assert!(!lines(&mut app).iter().any(|line| line.starts_with("Upgrading")));
}
