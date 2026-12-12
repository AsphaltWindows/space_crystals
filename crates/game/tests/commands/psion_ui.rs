//! The Psion's R, F and D in the client (`factions/colonists/units/psion.md > Placeholder stats`): R awaits an enemy
//! ground vehicle, a click on one disabling it at once and a Shift-click too, the Disable not being queueable
//! (`systems/mechanics/energy_and_effects.md > Queueing`), while infantry and an own vehicle are invalid targets; F
//! awaits a point, where a click launches the anchor, and while it flies F is Phase Shift; D casts Preserve. The panel
//! as plain data is `command_ui::interface::tests::psion`'s, the casts the sim's.

use sc_sim::defs::{OnSelfEffect, OnUnitEffect};
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Ability, Faction};
use space_crystals::command_ui::PanelCommand;
use space_crystals::command_ui::feedback::{INVALID_TARGET_TEXT, TargetFeedback};

use super::detection::drawn_at;
use super::shift_targeting::bare_click;
use super::*;
use KeyCode::{KeyD, KeyF, KeyR, ShiftLeft};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const DISABLE: PanelCommand = PanelCommand::CastOn(OnUnitEffect::Disable);

// The objects of [`psion_game`], by id.
/// Player 1's Psion.
const PSION: u32 = 1;
/// Player 2's Assault Bike, a wheeled vehicle within the Disable's range, and its Peacekeeper, infantry.
const BIKE: u32 = 2;
const INFANTRY: u32 = 3;
/// Player 1's Lancer, a hover vehicle.
const LANCER: u32 = 4;
/// A point of the ground in the world view (`VIEW_CENTER`), with nothing on it, within the anchor's MaxDistance.
const GROUND: Vec2 = Vec2::new(1200.0, 1200.0);

/// A game of the Colonists against the Syndicate on a flat 64 × 48 map, as [`game`] sets it up, with the Psion
/// selected.
fn psion_game() -> App {
    let point = |x, y| SpawnAt::Point(Vec2::new(x, y));
    let builder = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Syndicate)
        .spawn(ObjectKind::Psion, Some(P1), point(1200.0, 1000.0))
        .spawn(ObjectKind::AssaultBike, Some(P2), point(1400.0, 1000.0))
        .spawn(ObjectKind::Peacekeeper, Some(P2), point(1300.0, 800.0))
        .spawn(ObjectKind::Lancer, Some(P1), point(1000.0, 800.0));
    let mut app = game_of(builder.build());
    let at = drawn_at(&mut app, PSION);
    select_around(&mut app, &[at], &[PSION]);
    app
}

/// The Disable on unit `id`.
fn disable_on(id: u32) -> Ability {
    Ability::CastOn {
        spell: OnUnitEffect::Disable,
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

/// R awaits its target; a click on the enemy Bike disables it at once, from the Psion, and the targeting ends.
#[test]
fn r_then_a_click_on_an_enemy_vehicle_disables_it() {
    let mut app = psion_game();
    tap(&mut app, &[], KeyR);
    assert_eq!(interface(&app), InterfaceState::awaiting(DISABLE));
    let bike_at = pos(&app, BIKE);
    click(&mut app, bike_at, &[]);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    assert_eq!(abilities(&app), [(P1, vec![PSION], disable_on(BIKE))]);
}

/// Enemy infantry and an own vehicle are invalid targets: nothing is cast and the target is still awaited.
#[test]
fn infantry_and_an_own_vehicle_are_invalid_targets() {
    let mut app = psion_game();
    tap(&mut app, &[], KeyR);
    for (what, id) in [("infantry", INFANTRY), ("own vehicle", LANCER)] {
        let at = pos(&app, id);
        assert_eq!(said_after_click(&mut app, at), Some(INVALID_TARGET_TEXT), "{what}");
        assert_eq!(interface(&app), InterfaceState::awaiting(DISABLE), "{what}");
    }
    assert_eq!(abilities(&app), []);
    assert_eq!(orders(&app), []);
}

/// The Disable can't be queued: a Shift-click casts it at once, as a plain click, and ends the targeting.
#[test]
fn a_shift_click_disables_at_once() {
    let mut app = psion_game();
    tap(&mut app, &[], KeyR);
    press_keys(&mut app, &[ShiftLeft]);
    app.update();
    let bike_at = pos(&app, BIKE);
    bare_click(&mut app, bike_at);
    release_keys(&mut app, &[ShiftLeft]);
    app.update();
    assert_eq!(abilities(&app), [(P1, vec![PSION], disable_on(BIKE))]);
    assert_eq!(orders(&app), []);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
}

/// R on the Bike, F and a click on the ground, F again, and D, through the sim: the Bike is disabled, the anchor
/// launched toward the point, the Psion shifted to where it flew, and then in stasis.
#[test]
fn r_f_f_and_d_disable_launch_shift_and_preserve() {
    let mut app = psion_game();
    tap(&mut app, &[], KeyR);
    let bike_at = pos(&app, BIKE);
    click(&mut app, bike_at, &[]);
    tap(&mut app, &[], KeyF);
    assert_eq!(interface(&app), InterfaceState::awaiting(PanelCommand::PhaseAnchor));
    click(&mut app, GROUND, &[]);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    let launched = abilities(&app)
        .into_iter()
        .any(|(_, _, ability)| matches!(ability, Ability::PhaseAnchor { at } if near(at, GROUND)));
    assert!(launched, "{:?}", abilities(&app));
    let flying = |app: &App| app.world().resource::<SimRes>().anchor_of(ObjectId(PSION)).is_some();
    assert!(flying(&app), "the anchor flies");
    tap(&mut app, &[], KeyF);
    assert!(!flying(&app), "the Psion shifted to it");
    tap(&mut app, &[], KeyD);
    updates(&mut app, 2);
    let preserve = Ability::CastSelf {
        spell: OnSelfEffect::Stasis,
    };
    let given: Vec<_> = abilities(&app).into_iter().map(|(_, _, ability)| ability).collect();
    assert_eq!(given[0], disable_on(BIKE));
    assert_eq!(given[2..], [Ability::PhaseShift, preserve]);
    let sim = app.world().resource::<SimRes>();
    let psion = sim.object(ObjectId(PSION)).unwrap();
    assert!(psion.pos.y > 1010.0, "shifted toward the point: {}", psion.pos);
    assert!(sc_sim::stasis::holds(psion));
    assert!(sim.object(ObjectId(BIKE)).is_some_and(sc_sim::disable::holds));
}
