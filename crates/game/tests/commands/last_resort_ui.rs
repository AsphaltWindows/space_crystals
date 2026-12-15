//! The Seeker's and the Sparrow's Last Resort in the client (`factions/cults/units/seeker.md > Last Resort (ability)`,
//! `factions/cults/units/sparrow.md > Last Resort (ability)`): F awaits an object and gives every selected unit of the
//! kind a suicide charge on it, the gate judging the target, a refusal saying why; the ground is an invalid target.
//! The panels as plain data are `command_ui::interface::tests::cults`'s.

use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Faction, Reject, Tech};
use space_crystals::command_ui::feedback::{INVALID_TARGET_TEXT, TargetFeedback, reject_text};
use space_crystals::command_ui::{ButtonLook, PanelButton, PanelCommand};
use space_crystals::hud::command_panel::CommandButton;

use super::detection::drawn_at;
use super::*;
use KeyCode::KeyF;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

// The objects of [`last_resort_game`], by id.
/// Player 1's three Seekers.
const SEEKERS: [u32; 3] = [1, 2, 3];
/// Player 1's Sparrow.
const SPARROW: u32 = 4;
/// Player 2's Storage, east of the Seekers, and its Pilgrim, an aircraft, north-east of them.
const STORAGE: u32 = 5;
const PILGRIM: u32 = 6;
/// A point of the ground in the world view, with nothing on it.
const GROUND: Vec2 = Vec2::new(1500.0, 1100.0);

/// The Cults against the Cults on a flat 64 × 48 map, as [`game_of`] sets it up, player 1 given Last Resort: the
/// objects above.
fn last_resort_game() -> App {
    let point = |x, y| SpawnAt::Point(Vec2::new(x, y));
    let scenario = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Cults)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::Seeker, Some(P1), point(1000.0, 900.0))
        .spawn(ObjectKind::Seeker, Some(P1), point(1000.0, 980.0))
        .spawn(ObjectKind::Seeker, Some(P1), point(1000.0, 1060.0))
        .spawn(ObjectKind::Sparrow, Some(P1), point(900.0, 1200.0))
        .spawn(ObjectKind::Storage, Some(P2), SpawnAt::Tile(TilePos::new(20, 14)))
        .spawn(ObjectKind::Pilgrim, Some(P2), point(1300.0, 700.0))
        .build();
    let mut app = game_of(scenario);
    let tech = Tech::LastResort;
    submit(
        &mut app,
        P1,
        Command::Debug(DebugCommand::CompleteResearch { player: P1, tech }),
    );
    updates(&mut app, 2);
    app
}

/// The button the HUD shows in `slot`: its command, its look and its label.
fn shown_in(app: &mut App, slot: CommandSlot) -> Option<(PanelButton, ButtonLook, &'static str)> {
    let mut query = app.world_mut().query::<&CommandButton>();
    let mut shown = query.iter(app.world()).filter(|b| b.slot == slot);
    shown.next().map(|b| (b.shown.button, b.shown.look, b.shown.label()))
}

/// The feedback message that shows.
fn said(app: &App) -> Option<&'static str> {
    let feedback = app.world().resource::<TargetFeedback>();
    feedback.since.map(|_| feedback.text)
}

/// F, Last Resort, labelled "LastR.", is common to the three Seekers. A click on the ground is an invalid target, which
/// keeps the target awaited and gives nothing; a click on the enemy Storage gives the three one suicide charge on it,
/// and the targeting ends.
#[test]
fn f_sends_every_selected_seeker_to_charge_the_building_clicked() {
    let mut app = last_resort_game();
    select_units(&mut app, &SEEKERS);
    let charge = PanelButton::Command(PanelCommand::LastResort);
    assert_eq!(
        shown_in(&mut app, slot(1, 3)),
        Some((charge, ButtonLook::Common, "LastR."))
    );
    tap(&mut app, &[], KeyF);
    let awaiting = InterfaceState::awaiting(PanelCommand::LastResort);
    assert_eq!(interface(&app), awaiting);
    click(&mut app, GROUND, &[]);
    assert_eq!(interface(&app), awaiting);
    assert_eq!(orders(&app), []);
    assert_eq!(said(&app), Some(INVALID_TARGET_TEXT));

    let storage_at = pos(&app, STORAGE);
    click(&mut app, storage_at, &[]);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    let order = OrderKind::SuicideCharge(ObjectId(STORAGE));
    assert_eq!(orders(&app), [given(&SEEKERS, order, false)]);
}

/// The Sparrow's F on the enemy Storage, a ground object, is refused, the message saying why (`Reject::CannotHit`),
/// and the target stays awaited; on the enemy Pilgrim, an aircraft, it gives the Sparrow its charge.
#[test]
fn a_sparrows_charge_takes_an_aircraft_not_a_building() {
    let mut app = last_resort_game();
    select_units(&mut app, &[SPARROW]);
    tap(&mut app, &[], KeyF);
    let awaiting = InterfaceState::awaiting(PanelCommand::LastResort);
    assert_eq!(interface(&app), awaiting);
    let storage_at = pos(&app, STORAGE);
    click(&mut app, storage_at, &[]);
    assert_eq!(interface(&app), awaiting);
    assert_eq!(orders(&app), []);
    assert_eq!(said(&app), Some(reject_text(Reject::CannotHit(ObjectId(STORAGE)))));

    let pilgrim_at = drawn_at(&mut app, PILGRIM);
    click(&mut app, pilgrim_at, &[]);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    let order = OrderKind::SuicideCharge(ObjectId(PILGRIM));
    assert_eq!(orders(&app), [given(&[SPARROW], order, false)]);
}
