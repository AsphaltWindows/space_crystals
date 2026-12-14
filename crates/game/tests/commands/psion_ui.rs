//! The Psion's R, F and D in the client (`factions/colonists/units/psion.md > Placeholder stats`): R awaits an enemy
//! ground vehicle, a click on one disabling it at once, while infantry and an own vehicle are invalid targets; F
//! awaits a point, where a click launches the anchor, and while it flies F is Phase Shift; D casts Preserve. With
//! Shift, each is queued as a step instead (`systems/mechanics/energy_and_effects.md > Queueing`). The panel as plain
//! data is `command_ui::interface::tests::psion`'s, the casts the sim's.

use sc_sim::defs::{OnSelfEffect, OnUnitEffect};
use sc_sim::testing::ScenarioBuilder;
use sc_sim::{Ability, Faction};
use space_crystals::command_ui::PanelCommand;
use space_crystals::command_ui::feedback::{IN_STASIS_TEXT, INVALID_TARGET_TEXT, TargetFeedback};
use space_crystals::hud::command_panel::{CommandButton, CooldownSeconds};
use space_crystals::hud::progress_bar::ProgressFill;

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
pub(super) const GROUND: Vec2 = Vec2::new(1200.0, 1200.0);

/// A game of the Colonists against the Syndicate on a flat 64 × 48 map, as [`game`] sets it up, with the Psion
/// selected.
pub(super) fn psion_game() -> App {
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

/// The Disable is Shift-queueable (`systems/mechanics/disable.md > Rules`): a Shift-click queues it as an order step,
/// casting nothing at once.
#[test]
fn a_shift_click_queues_the_disable() {
    let mut app = psion_game();
    tap(&mut app, &[], KeyR);
    press_keys(&mut app, &[ShiftLeft]);
    app.update();
    let bike_at = pos(&app, BIKE);
    bare_click(&mut app, bike_at);
    release_keys(&mut app, &[ShiftLeft]);
    app.update();
    assert_eq!(abilities(&app), []);
    let queued = sc_sim::OrderKind::CastOn {
        spell: OnUnitEffect::Disable,
        target: ObjectId(BIKE),
    };
    assert_eq!(orders(&app), [given(&[PSION], queued, true)]);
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
    assert!(sim.object(ObjectId(BIKE)).is_some_and(sc_sim::disabled::holds));
}

/// The cooldown `slot`'s button draws, if any: its bar's fill and the share it shows, and its seconds' text and what it
/// says.
fn drawn_cooldown(app: &mut App, slot: CommandSlot) -> Option<((Entity, f32), (Entity, String))> {
    let mut buttons = app.world_mut().query::<(Entity, &CommandButton)>();
    let mut fills = app.world_mut().query::<(Entity, &ProgressFill, &ChildOf)>();
    let mut seconds = app
        .world_mut()
        .query_filtered::<(Entity, &Text, &ChildOf), With<CooldownSeconds>>();
    let mut parents = app.world_mut().query::<&ChildOf>();
    let world = app.world();
    let (button, _) = buttons.iter(world).find(|(_, b)| b.slot == slot)?;
    let fill = (fills.iter(world))
        .find(|(_, _, track)| parents.get(world, track.parent()).is_ok_and(|on| on.parent() == button))
        .map(|(fill, shown, _)| (fill, shown.0))?;
    let text = (seconds.iter(world))
        .find(|(_, _, on)| on.parent() == button)
        .map(|(text, shown, _)| (text, shown.0.clone()))?;
    Some((fill, text))
}

/// After the Disable, R draws its cooldown, a bar and the whole seconds left, both counting down in place, the button
/// not rebuilt; R pressed says the Disable is cooling down, and in Preserve's stasis that the Psion is in stasis. Once
/// the cooldown ends, R draws none.
#[test]
fn r_draws_the_disables_cooldown_and_says_why_it_is_greyed() {
    let mut app = psion_game();
    let r = slot(0, 3);
    assert_eq!(drawn_cooldown(&mut app, r), None);
    tap(&mut app, &[], KeyR);
    let bike_at = pos(&app, BIKE);
    click(&mut app, bike_at, &[]);
    updates(&mut app, 2);
    let ((fill, first), (text, said)) = drawn_cooldown(&mut app, r).expect("R draws its cooldown");
    assert!(first > 0.9 && first <= 1.0, "{first}");
    let left = |app: &App| {
        let sim = app.world().resource::<SimRes>();
        let psion = sim.object(ObjectId(PSION)).unwrap();
        sc_sim::ability_cooldown::left(psion, sc_sim::defs::SpellKey::OnUnit(OnUnitEffect::Disable)).unwrap()
    };
    let seconds = |ticks: u32| ticks.div_ceil(sc_sim::units::TICKS_PER_SECOND).to_string();
    assert_eq!(said, seconds(left(&app)));
    updates(&mut app, 40);
    let ((moved, later), (counted, now)) = drawn_cooldown(&mut app, r).expect("still cooling down");
    assert_eq!((moved, counted), (fill, text), "drawn in place");
    assert!(later < first, "{first} then {later}");
    assert_eq!(now, seconds(left(&app)));
    assert_ne!(now, said);
    app.world_mut().resource_mut::<TargetFeedback>().since = None;
    tap(&mut app, &[], KeyR);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    let feedback = |app: &App| {
        let feedback = app.world().resource::<TargetFeedback>();
        feedback.since.map(|_| feedback.text)
    };
    assert_eq!(feedback(&app), Some("Disable is cooling down"));
    tap(&mut app, &[], KeyD);
    updates(&mut app, 2);
    tap(&mut app, &[], KeyR);
    assert_eq!(feedback(&app), Some(IN_STASIS_TEXT));
    let sim = app.world().resource::<SimRes>();
    let ends = sim.tick() + 2000;
    while app.world().resource::<SimRes>().tick() < ends && drawn_cooldown(&mut app, r).is_some() {
        updates(&mut app, 16);
    }
    assert_eq!(drawn_cooldown(&mut app, r), None);
}

/// Unit `id`'s orders in the sim: its current one, then those queued behind it.
pub(super) fn steps(app: &App, id: u32) -> Vec<sc_sim::OrderKind> {
    let sim = app.world().resource::<SimRes>();
    let Some(orders) = sim.object(ObjectId(id)).and_then(|o| o.orders.as_ref()) else {
        return Vec::new();
    };
    let current = orders.current.iter().map(|active| active.order.kind);
    current.chain(orders.queue.iter().map(|order| order.kind)).collect()
}

/// Shift with F and a click, then with D, after a Move (`systems/mechanics/anchored_teleport.md > Stage 2: teleport`,
/// `factions/colonists/units/psion.md > Preserve`): the launch and Preserve go to the Psion as queued steps behind its
/// Move, nothing cast at once. A launch merely queued flies nothing, so F is still the Phase Anchor.
#[test]
fn shift_queues_the_launch_and_preserve_behind_a_move() {
    use sc_sim::OrderKind;
    let mut app = psion_game();
    right_click(&mut app, Vec2::new(900.0, 1000.0), &[]);
    tap(&mut app, &[ShiftLeft], KeyF);
    assert_eq!(interface(&app), InterfaceState::awaiting(PanelCommand::PhaseAnchor));
    press_keys(&mut app, &[ShiftLeft]);
    app.update();
    bare_click(&mut app, GROUND);
    let queued = InterfaceState::AwaitingTarget {
        pending: PanelCommand::PhaseAnchor,
        queued: true,
    };
    assert_eq!(interface(&app), queued, "kept awaited while Shift is held");
    release_keys(&mut app, &[ShiftLeft]);
    app.update();
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    tap(&mut app, &[ShiftLeft], KeyD);
    assert_eq!(abilities(&app), [], "nothing at once");
    let given = orders(&app);
    let preserve = OrderKind::CastSelf {
        spell: OnSelfEffect::Stasis,
    };
    assert!(
        matches!(&given[..], [moved, launch, last]
            if matches!(moved.kind, OrderKind::Move(_)) && !moved.queue
            && launch.units == [PSION] && launch.queue
            && matches!(launch.kind, OrderKind::PhaseAnchor { at } if near(at, GROUND))
            && *last == super::given(&[PSION], preserve, true)),
        "{given:?}"
    );
    updates(&mut app, 1);
    let queue = steps(&app, PSION);
    assert!(
        matches!(
            queue[..],
            [
                OrderKind::Move(_),
                OrderKind::PhaseAnchor { .. },
                OrderKind::CastSelf { .. }
            ]
        ),
        "{queue:?}"
    );
    let flying = app.world().resource::<SimRes>().anchor_of(ObjectId(PSION)).is_some();
    assert!(!flying, "not launched yet");
    tap(&mut app, &[], KeyF);
    assert_eq!(
        interface(&app),
        InterfaceState::awaiting(PanelCommand::PhaseAnchor),
        "F is not Phase Shift"
    );
}

/// While the anchor flies, Shift with F queues the Phase Shift behind the Psion's Move, nothing at once; without Shift
/// it shifts at once (`r_f_f_and_d_disable_launch_shift_and_preserve`).
#[test]
fn while_the_anchor_flies_shift_f_queues_the_phase_shift() {
    use sc_sim::OrderKind;
    let mut app = psion_game();
    right_click(&mut app, Vec2::new(900.0, 1000.0), &[]);
    tap(&mut app, &[], KeyF);
    click(&mut app, GROUND, &[]);
    let flying = app.world().resource::<SimRes>().anchor_of(ObjectId(PSION)).is_some();
    assert!(flying, "flying");
    tap(&mut app, &[ShiftLeft], KeyF);
    assert_eq!(abilities(&app).len(), 1, "the launch alone: nothing at once");
    assert_eq!(
        orders(&app).last(),
        Some(&super::given(&[PSION], OrderKind::PhaseShift, true))
    );
    updates(&mut app, 1);
    let queue = steps(&app, PSION);
    assert!(
        matches!(queue[..], [OrderKind::Move(_), OrderKind::PhaseShift]),
        "{queue:?}"
    );
}
