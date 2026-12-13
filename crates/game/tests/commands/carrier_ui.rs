//! The Carrier's F, Launch Talons, in the client (`factions/colonists/units/carrier.md > Launch Talons`;
//! `factions/colonists/units/carrier.md > Placeholder stats`): F awaits a target, where a click on an enemy or on the
//! ground gives every selected Carrier a Launch Talons at it, and Shift queues it; a right-click or Escape cancels the
//! targeting. An empty Carrier's F says why it is greyed and awaits nothing. The panel as plain data is
//! `command_ui::interface::tests::carrier`'s, the launch the sim's.

use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Faction, Target};
use space_crystals::command_ui::PanelCommand;
use space_crystals::command_ui::feedback::NOTHING_INSIDE_TEXT;

use super::armory::until;
use super::detection::drawn_at;
use super::shift_targeting::bare_click;
use super::temple::said;
use super::*;
use KeyCode::{Escape, KeyF, ShiftLeft};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const LAUNCH: PanelCommand = PanelCommand::LaunchTalons;

// The objects of [`carrier_game`], by id.
/// Player 1's Carriers.
const CARRIERS: [u32; 2] = [1, 2];
/// Player 1's Talons, each boarding one of the Carriers when `loaded`.
const TALONS: [u32; 2] = [3, 4];
/// Player 2's Guard.
const ENEMY: u32 = 5;
/// A point of the ground in the world view, with nothing on it: between the Carriers and the Guard.
const GROUND: Vec2 = Vec2::new(1225.0, 850.0);

/// A game of the Colonists against the Syndicate on a flat 64 × 48 map, as [`game`] sets it up, with both Carriers
/// selected: each with a Talon aboard if `loaded`, else empty, its Talon left out.
fn carrier_game(loaded: bool) -> App {
    let point = |x, y| SpawnAt::Point(Vec2::new(x, y));
    let mut builder = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Syndicate)
        .spawn(ObjectKind::Carrier, Some(P1), point(1100.0, 1000.0))
        .spawn(ObjectKind::Carrier, Some(P1), point(1350.0, 1000.0));
    if loaded {
        builder = builder.spawn(ObjectKind::Talon, Some(P1), point(1100.0, 1150.0)).spawn(
            ObjectKind::Talon,
            Some(P1),
            point(1350.0, 1150.0),
        );
    }
    builder = builder.spawn(ObjectKind::Guard, Some(P2), point(1250.0, 700.0));
    let mut app = game_of(builder.build());
    let enemy = if loaded { ENEMY } else { 3 };
    assert_eq!(
        app.world().resource::<SimRes>().object(ObjectId(enemy)).map(|o| o.kind),
        Some(ObjectKind::Guard)
    );
    if loaded {
        for (talon, carrier) in TALONS.into_iter().zip(CARRIERS) {
            let enter = Command::Order {
                units: vec![ObjectId(talon)],
                kind: OrderKind::Enter(ObjectId(carrier)),
                queue: false,
            };
            submit(&mut app, P1, enter);
        }
        let aboard = |app: &App| {
            let sim = app.world().resource::<SimRes>();
            CARRIERS.iter().all(|&id| sim.passengers(ObjectId(id)).len() == 1)
        };
        until(&mut app, 600, aboard);
    }
    let points = CARRIERS.map(|id| drawn_at(&mut app, id));
    select_around(&mut app, &points, &CARRIERS);
    app
}

/// The orders given since the Talons' Enters, if any.
fn launches(app: &App) -> Vec<Given> {
    (orders(app).into_iter())
        .filter(|given| !matches!(given.kind, OrderKind::Enter(_)))
        .collect()
}

/// F awaits a target; a click on the enemy Guard gives both Carriers one Launch Talons on it, and in another game a
/// click on the ground one at the point, the targeting ending each time.
#[test]
fn f_then_a_click_launches_the_talons_of_every_selected_carrier() {
    let mut app = carrier_game(true);
    tap(&mut app, &[], KeyF);
    assert_eq!(interface(&app), InterfaceState::awaiting(LAUNCH));
    let enemy_at = pos(&app, ENEMY);
    click(&mut app, enemy_at, &[]);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    let on_enemy = OrderKind::LaunchTalons(Target::Object(ObjectId(ENEMY)));
    assert_eq!(launches(&app), [given(&CARRIERS, on_enemy, false)]);

    let mut app = carrier_game(true);
    tap(&mut app, &[], KeyF);
    click(&mut app, GROUND, &[]);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    let given_now = launches(&app);
    let [ground] = &given_now[..] else {
        panic!("{given_now:?}")
    };
    assert_eq!((ground.units.clone(), ground.queue), (CARRIERS.to_vec(), false));
    assert!(
        matches!(ground.kind, OrderKind::LaunchTalons(Target::Point(at)) if near(at, GROUND)),
        "{ground:?}"
    );
}

/// A Shift-click queues the Launch Talons and keeps the target awaited until Shift is let go.
#[test]
fn a_shift_click_queues_the_launch() {
    let mut app = carrier_game(true);
    tap(&mut app, &[], KeyF);
    press_keys(&mut app, &[ShiftLeft]);
    app.update();
    let enemy_at = pos(&app, ENEMY);
    bare_click(&mut app, enemy_at);
    assert_eq!(
        interface(&app),
        InterfaceState::AwaitingTarget {
            pending: LAUNCH,
            queued: true
        }
    );
    release_keys(&mut app, &[ShiftLeft]);
    app.update();
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    let on_enemy = OrderKind::LaunchTalons(Target::Object(ObjectId(ENEMY)));
    assert_eq!(launches(&app), [given(&CARRIERS, on_enemy, true)]);
}

/// A right-click or Escape while F's target is awaited cancels the targeting and gives nothing.
#[test]
fn a_right_click_or_escape_cancels_the_targeting() {
    let mut app = carrier_game(true);
    tap(&mut app, &[], KeyF);
    right_click(&mut app, GROUND, &[]);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    tap(&mut app, &[], KeyF);
    assert_eq!(interface(&app), InterfaceState::awaiting(LAUNCH));
    tap(&mut app, &[], Escape);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    assert_eq!(launches(&app), []);
}

/// Empty Carriers' F is greyed: pressed, it says no one is aboard, awaits no target and gives nothing.
#[test]
fn an_empty_carriers_f_says_why_and_gives_nothing() {
    let mut app = carrier_game(false);
    tap(&mut app, &[], KeyF);
    assert_eq!(said(&app), Some(NOTHING_INSIDE_TEXT));
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    assert_eq!(launches(&app), []);
}
