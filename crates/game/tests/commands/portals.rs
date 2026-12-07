//! The Colonists' portals from the command panel: a selected Robo Portal or Bio Portal shows the production panel built
//! from its `ProductionDef`, as the Barracks does (`production`, `rally`): Q trains its unit (the Drone, the Sabre
//! Legionnaire), X cancels the last one queued, and C or a right-click sets its rally point. At the Beacon Capacity a
//! Train stays available and queues, and the portal waits for room and starts by itself once there is.

use bevy::prelude::*;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerId, ProductionCommand, Rally, SpawnAt};
use space_crystals::command_ui::{ButtonLook, PanelButton, PanelCommand};
use space_crystals::hud::command_panel::CommandButton;

use super::*;
use KeyCode::{KeyC, KeyQ, KeyW, KeyX};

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

/// `factions/colonists/structures/robo_portal.md > Produces` and `factions/colonists/structures/bio_portal.md >
/// Produces`, in the production panel, with the units not in the game yet unavailable in their slots (the Bio Portal's
/// W Slinger and E psionic unit; the Robo Portal's W Observer is greyed without a Relay Array): Q queues the unit and pays, X takes it off the queue and
/// refunds it, C then a click sets the rally point, and so does a right-click (`systems/controls/interface.md >
/// Production Building Default Right-Click`).
#[test]
fn a_portal_trains_in_q_cancels_in_x_and_rallies_in_c() {
    use ButtonLook::{Common, Disabled, Unavailable};
    use PanelCommand::{CancelProduction, Planned as P, SetRallyPoint, Train};
    use space_crystals::command_ui::interface::templates::Planned::{PsionicUnit, Transporter};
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
                (slot(0, 2), c(P(Transporter)), Unavailable, "TP"),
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
                (slot(0, 2), c(P(PsionicUnit)), Unavailable, "PU"),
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
/// where W queues it and pays 75 Space Crystals. A selected Observer's panel has Move, Hold Position, Patrol and Stop
/// live, Reverse greyed, and no Attack or Attack Ground.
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
    assert_eq!(bank(&app), 1000 - 75);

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
