//! The Transporter's Transport in the client (`factions/colonists/units/transporter.md > Transport`;
//! `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`;
//! `systems/mechanics/energy_and_effects.md > Queueing`): F awaits a unit, under the Attack pointer over one the cast may take; a click on it casts at once, a Shift-click queues the cast and
//! keeps the target awaited until Shift is let go (`systems/controls/interface.md > AwaitingTarget`). A click on the
//! ground, on an enemy or on the Transporter itself is an invalid target, and one on a unit it lacks the energy for is
//! refused, the target still awaited either way. The panel as plain data is
//! `command_ui::interface::tests::transporter`'s, the cast the sim's.

use sc_sim::defs::OnUnitEffect;
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Ability, Faction};
use space_crystals::command_ui::PanelCommand;
use space_crystals::command_ui::feedback::{INVALID_TARGET_TEXT, NOT_ENOUGH_ENERGY_TEXT, TargetFeedback};

use super::detection::drawn_at;
use super::shift_targeting::bare_click;
use super::*;
use KeyCode::{Escape, KeyF, ShiftLeft};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const TRANSPORT: PanelCommand = PanelCommand::CastOn(OnUnitEffect::Transport);

// The objects of [`transporter_game`], by id.
/// Player 1's Transporter, in the air, with its starting 50 energy.
const TRANSPORTER: u32 = 1;
/// Player 1's Drone (a Transport on it costs 25) and its Lancer (50).
const DRONE: u32 = 2;
const LANCER: u32 = 3;
/// Player 2's Drone.
const ENEMY: u32 = 4;
/// A point of the ground in the world view, with nothing on it.
const GROUND: Vec2 = Vec2::new(1500.0, 1050.0);

/// A game of the Colonists against the Colonists on a flat 64 × 48 map, as [`game`] sets it up (no fog, no
/// auto-targeting, the camera at [`VIEW_CENTER`]): player 1's Transporter, Drone and Lancer, and player 2's Drone, in
/// a row.
fn transporter_game() -> App {
    let point = |x, y| SpawnAt::Point(Vec2::new(x, y));
    let builder = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Colonists)
        .spawn(ObjectKind::Transporter, Some(P1), point(1200.0, 1000.0))
        .spawn(ObjectKind::Drone, Some(P1), point(1400.0, 900.0))
        .spawn(ObjectKind::Lancer, Some(P1), point(1600.0, 900.0))
        .spawn(ObjectKind::Drone, Some(P2), point(2000.0, 900.0));
    game_of(builder.build())
}

/// [`transporter_game`] with the Transporter selected and F pressed: the Transport awaits its target.
fn awaiting_transport() -> App {
    let mut app = transporter_game();
    let at = drawn_at(&mut app, TRANSPORTER);
    select_around(&mut app, &[at], &[TRANSPORTER]);
    tap(&mut app, &[], KeyF);
    assert_eq!(interface(&app), InterfaceState::awaiting(TRANSPORT));
    app
}

/// The Transport on unit `id`.
fn cast_on(id: u32) -> Ability {
    Ability::CastOn {
        spell: OnUnitEffect::Transport,
        target: ObjectId(id),
    }
}

/// The feedback message a click shows: it is cleared first, so that one left by an earlier click doesn't count.
fn said_after_click(app: &mut App, view: Vec2) -> Option<&'static str> {
    app.world_mut().resource_mut::<TargetFeedback>().since = None;
    click(app, view, &[]);
    let feedback = app.world().resource::<TargetFeedback>();
    feedback.since.map(|_| feedback.text)
}

/// Whether unit `id` is in a Transport's delay.
fn in_delay(app: &App, id: u32) -> bool {
    let sim = app.world().resource::<SimRes>();
    sim.object(ObjectId(id)).is_some_and(sc_sim::transport::in_delay)
}

/// A click on an own Drone casts the Transport on it at once, from the Transporter, and the targeting ends; the Drone
/// is in its delay.
#[test]
fn a_click_on_an_own_drone_transports_it() {
    let mut app = awaiting_transport();
    let drone_at = pos(&app, DRONE);
    click(&mut app, drone_at, &[]);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    assert_eq!(abilities(&app), [(P1, vec![TRANSPORTER], cast_on(DRONE))]);
    assert!(in_delay(&app, DRONE));
}

/// Shift held over clicks on the Drone and the Lancer queues two Transports, one order each, and the target stays
/// awaited, queued, until Shift is let go. A queued cast's energy is judged at its turn, not at the click: the Lancer's,
/// for which the 25 energy the Drone's leaves fall short, is taken too.
#[test]
fn shift_clicks_queue_transports_until_shift_is_let_go() {
    let mut app = awaiting_transport();
    press_keys(&mut app, &[ShiftLeft]);
    app.update();
    let queued = InterfaceState::AwaitingTarget {
        pending: TRANSPORT,
        queued: true,
    };
    let targets = [DRONE, LANCER];
    for (n, &target) in targets.iter().enumerate() {
        let target_at = pos(&app, target);
        bare_click(&mut app, target_at);
        pause(&mut app);
        assert_eq!(interface(&app), queued, "after click {n}");
    }
    let kind = |id| OrderKind::CastOn {
        spell: OnUnitEffect::Transport,
        target: ObjectId(id),
    };
    let expected = targets.map(|id| given(&[TRANSPORTER], kind(id), true));
    assert_eq!(orders(&app), expected);
    assert_eq!(abilities(&app), []);
    release_keys(&mut app, &[ShiftLeft]);
    app.update();
    assert_eq!(interface(&app), InterfaceState::DefaultState);
}

/// A right-click, and Escape, end the targeting, casting nothing.
#[test]
fn a_right_click_and_escape_cancel_the_transport() {
    let mut app = awaiting_transport();
    let drone_at = pos(&app, DRONE);
    right_click(&mut app, drone_at, &[]);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    tap(&mut app, &[], KeyF);
    assert_eq!(interface(&app), InterfaceState::awaiting(TRANSPORT));
    tap(&mut app, &[], Escape);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    assert_eq!(abilities(&app), []);
    assert_eq!(orders(&app), []);
}

/// A click on the ground, on player 2's Drone and on the Transporter itself is an invalid target: nothing is cast, the
/// invalid-target feedback shows and the target is still awaited.
#[test]
fn the_ground_an_enemy_and_the_transporter_itself_are_invalid_targets() {
    let mut app = awaiting_transport();
    let enemy_at = pos(&app, ENEMY);
    let itself = drawn_at(&mut app, TRANSPORTER);
    for (what, at) in [("ground", GROUND), ("enemy", enemy_at), ("itself", itself)] {
        assert_eq!(said_after_click(&mut app, at), Some(INVALID_TARGET_TEXT), "{what}");
        assert_eq!(interface(&app), InterfaceState::awaiting(TRANSPORT), "{what}");
    }
    assert_eq!(abilities(&app), []);
    assert_eq!(orders(&app), []);
}

/// A Transport on a Drone leaves the Transporter 25 energy: a click on the Lancer, which costs 50, is refused with the
/// refusal's feedback, and the target is still awaited.
#[test]
fn a_click_on_a_unit_the_transporter_lacks_the_energy_for_is_refused() {
    let mut app = awaiting_transport();
    let drone_at = pos(&app, DRONE);
    click(&mut app, drone_at, &[]);
    tap(&mut app, &[], KeyF);
    let lancer_at = pos(&app, LANCER);
    assert_eq!(said_after_click(&mut app, lancer_at), Some(NOT_ENOUGH_ENERGY_TEXT));
    assert_eq!(interface(&app), InterfaceState::awaiting(TRANSPORT));
    assert_eq!(abilities(&app), [(P1, vec![TRANSPORTER], cast_on(DRONE))]);
}

/// The pointer: Attack over an own Drone and over the Lancer (energy aside, a target the cast may take); Inactive over
/// the ground, over player 2's Drone and over the Transporter itself.
#[test]
fn the_pointer_shows_attack_over_a_valid_target_only() {
    let mut app = awaiting_transport();
    let (drone_at, lancer_at) = (pos(&app, DRONE), pos(&app, LANCER));
    assert_eq!(pointer_over(&mut app, drone_at), Some(PointerDisplay::Attack));
    assert_eq!(pointer_over(&mut app, lancer_at), Some(PointerDisplay::Attack));
    let enemy_at = pos(&app, ENEMY);
    let itself = drawn_at(&mut app, TRANSPORTER);
    for (what, at) in [("ground", GROUND), ("enemy", enemy_at), ("itself", itself)] {
        assert_eq!(pointer_over(&mut app, at), Some(PointerDisplay::Inactive), "{what}");
    }
}
