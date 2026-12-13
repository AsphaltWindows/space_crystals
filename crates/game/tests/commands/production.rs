//! Production from the command panel (`factions/gdo/structures/barracks.md > ObjectInterfaceState[Barracks]`): Q trains
//! a Peacekeeper and X cancels the last unit queued, by hotkey and by button, as one `Command::Production` to every
//! selected Barracks (no smart-casting, the sim orders the payments,, and the player hears when crystals fell short). A
//! Train or a Cancel Production that the command gate would refuse shows disabled and does nothing; Unit Control never
//! does: it is checked when production starts, and the player hears when a Barracks waits for it.

use bevy::prelude::*;
use sc_sim::{ArmyResource, Command, ObjectKind, PlayerId, ProductionCommand};
fn unit_control_cap() -> u32 {
    sc_sim::FactionRules::BUILTIN.gdo.unit_control_cap
}
use space_crystals::command_ui::feedback::{NO_CRYSTALS_TEXT, TargetFeedback, TargetFeedbackView, UNIT_CONTROL_TEXT};
use space_crystals::command_ui::{ButtonLook, InterfaceState, PanelButton, PanelCommand};
use space_crystals::hud::command_panel::CommandButton;
use space_crystals::hud::info_panel::InfoText;

use super::*;
use KeyCode::{KeyE, KeyQ, KeyX, ShiftLeft};

const P1: PlayerId = PlayerId(1);
const PK: ObjectKind = ObjectKind::Peacekeeper;
const TRAIN: ProductionCommand = ProductionCommand::Train(PK);
const CANCEL: ProductionCommand = ProductionCommand::CancelProduction;

fn q() -> CommandSlot {
    slot(0, 0)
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

/// The look of the button the HUD shows in `slot`.
fn look(app: &mut App, slot: CommandSlot) -> Option<ButtonLook> {
    let mut query = app.world_mut().query::<&CommandButton>();
    query.iter(app.world()).find(|b| b.slot == slot).map(|b| b.shown.look)
}

/// How many units Barracks `id` has queued, the one in production included.
fn queued(app: &App, id: u32) -> usize {
    production_of(app, id).queue.len()
}

/// The production commands given since the first `from`.
fn given_since(app: &App, from: usize) -> Vec<(PlayerId, Vec<u32>, ProductionCommand)> {
    productions(app)[from..].to_vec()
}

/// `> ObjectInterfaceState[Barracks]` and `systems/controls/interface.md > CommandPanel > Standard Slot Assignments`: a
/// selected Barracks shows Train Peacekeeper in Q, Train Rocketman in W (greyed: its owner has no Arsenal), Train Field
/// Engineer in E (greyed: its owner has no Career Campus), Train Drone Operator in R (greyed: no Career Campus either),
/// Cancel Production in X and Set Rally Point in C. Q pays 50 Space Crystals and queues a Peacekeeper, by hotkey or by
/// button; X takes the last one off the queue and refunds it; Shift queues neither. Cancel Production is disabled while
/// nothing is queued.
#[test]
fn q_trains_and_x_cancels_by_hotkey_and_by_button() {
    use ButtonLook::{Common, Disabled};
    use PanelCommand::{CancelProduction, SetRallyPoint, Train};
    let mut app = production_game(0, 1000);
    click(&mut app, barracks_at(15), &[]);
    assert_eq!(selected(&app), [15]);
    let c = PanelButton::Command;
    assert_eq!(
        buttons(&mut app),
        [
            (q(), c(Train(PK)), Common, "PK"),
            (slot(0, 1), c(Train(ObjectKind::Rocketman)), Disabled, "RN"),
            (slot(0, 2), c(Train(ObjectKind::FieldEngineer)), Disabled, "FEN"),
            (slot(0, 3), c(Train(ObjectKind::DroneOperator)), Disabled, "DO"),
            (CommandSlot::CANCEL_PRODUCTION, c(CancelProduction), Disabled, "Cancel"),
            (CommandSlot::RALLY_POINT, c(SetRallyPoint), Common, "Rally"),
        ]
    );

    tap(&mut app, &[], KeyQ);
    assert_eq!(productions(&app), [(P1, vec![15], TRAIN)]);
    assert_eq!((queued(&app, 15), bank(&app)), (1, 950));
    click_button(&mut app, q(), &[]);
    assert_eq!(given_since(&app, 1), [(P1, vec![15], TRAIN)]);
    assert_eq!((queued(&app, 15), bank(&app)), (2, 900));
    assert_eq!(look(&mut app, CommandSlot::CANCEL_PRODUCTION), Some(Common));

    tap(&mut app, &[], KeyX);
    assert_eq!(given_since(&app, 2), [(P1, vec![15], CANCEL)]);
    assert_eq!((queued(&app, 15), bank(&app)), (1, 950));
    click_button(&mut app, CommandSlot::CANCEL_PRODUCTION, &[]);
    assert_eq!(given_since(&app, 3), [(P1, vec![15], CANCEL)]);
    assert_eq!((queued(&app, 15), bank(&app)), (0, 1000));
    assert_eq!(look(&mut app, CommandSlot::CANCEL_PRODUCTION), Some(Disabled));

    // Production isn't queued like orders: with Shift held, Q still trains at once.
    tap(&mut app, &[ShiftLeft], KeyQ);
    assert_eq!(given_since(&app, 4), [(P1, vec![15], TRAIN)]);
    assert_eq!(queued(&app, 15), 1);
    assert_eq!(interface(&app), InterfaceState::DefaultState);
    assert_eq!(orders(&app), [], "no unit orders");
}

/// What the feedback message says, while one shows.
fn feedback(app: &App) -> Option<&'static str> {
    let feedback = app.world().resource::<TargetFeedback>();
    feedback.since.map(|_| feedback.text)
}

/// No smart-casting: with three Barracks selected, Q and X each go to all of them as one command, by hotkey and by
/// button. With Space Crystals for two Peacekeepers only, Q still goes to all three, the sim queues the unit at the two
/// with the least work queued, ties by id, and the player is told the crystals fell short (first verification and its
/// feedback).
#[test]
fn q_and_x_go_to_every_selected_barracks() {
    let mut app = production_game(0, 1000);
    select_barracks(&mut app, &BARRACKS);
    let queues = |app: &App| BARRACKS.map(|id| queued(app, id));
    tap(&mut app, &[], KeyQ);
    assert_eq!(productions(&app), [(P1, BARRACKS.to_vec(), TRAIN)]);
    assert_eq!((queues(&app), bank(&app)), ([1, 1, 1], 850));
    click_button(&mut app, q(), &[]);
    assert_eq!(given_since(&app, 1), [(P1, BARRACKS.to_vec(), TRAIN)]);
    assert_eq!(queues(&app), [2, 2, 2]);
    assert_eq!(feedback(&app), None);

    set_crystals(&mut app, 100);
    tap(&mut app, &[], KeyQ);
    assert_eq!(given_since(&app, 2), [(P1, BARRACKS.to_vec(), TRAIN)]);
    assert_eq!((queues(&app), bank(&app)), ([3, 3, 2], 0));
    assert_eq!(feedback(&app), Some(NO_CRYSTALS_TEXT));
    let mut texts = app.world_mut().query::<&Text>();
    assert!(texts.iter(app.world()).any(|t| t.0 == NO_CRYSTALS_TEXT));

    tap(&mut app, &[], KeyX);
    assert_eq!(given_since(&app, 3), [(P1, BARRACKS.to_vec(), CANCEL)]);
    assert_eq!((queues(&app), bank(&app)), ([2, 2, 1], 150));
}

/// `> ObjectInterfaceState[Barracks]` (the 20 include the unit in production); X is available only if the BuildQueue is
/// not empty. A disabled Q or X sends nothing, by hotkey or by button. Q is greyed out below 50 SC.
#[test]
fn q_is_disabled_without_the_crystals_or_with_the_queue_full() {
    use ButtonLook::{Common, Disabled};
    let mut app = production_game(0, 49);
    click(&mut app, barracks_at(15), &[]);
    assert_eq!(look(&mut app, q()), Some(Disabled), "below 50 Space Crystals");
    assert_eq!(
        look(&mut app, CommandSlot::CANCEL_PRODUCTION),
        Some(Disabled),
        "nothing queued"
    );
    tap(&mut app, &[], KeyQ);
    click_button(&mut app, q(), &[]);
    tap(&mut app, &[], KeyX);
    click_button(&mut app, CommandSlot::CANCEL_PRODUCTION, &[]);
    assert_eq!(productions(&app), []);

    set_crystals(&mut app, 50);
    assert_eq!(look(&mut app, q()), Some(Common));
    tap(&mut app, &[], KeyQ);
    assert_eq!((queued(&app, 15), bank(&app)), (1, 0));
    assert_eq!(look(&mut app, q()), Some(Disabled), "spent");
    assert_eq!(look(&mut app, CommandSlot::CANCEL_PRODUCTION), Some(Common));

    set_crystals(&mut app, 2000);
    for _ in 0..19 {
        submit(
            &mut app,
            P1,
            Command::Production {
                objects: vec![ObjectId(15)],
                command: TRAIN,
            },
        );
    }
    app.update();
    assert_eq!(queued(&app, 15), 20);
    assert_eq!(look(&mut app, q()), Some(Disabled), "the queue is full");
    let sent = productions(&app).len();
    tap(&mut app, &[], KeyQ);
    assert_eq!(productions(&app).len(), sent);
    tap(&mut app, &[], KeyX);
    assert_eq!(queued(&app, 15), 19);
    assert_eq!(look(&mut app, q()), Some(Common));
}

/// Through the panel (`> ObjectInterfaceState[Barracks]`): at the Unit Control cap (200 of 200)
/// Q stays available, and each press queues and pays. A Barracks whose Peacekeeper at the front has no room waits at
/// 0%, and the player is told, by placeholders for notification: the band names the cap as the wait begins, and the
/// Barracks' InfoPanel says what it waits for. With two Barracks selected, Q queues at both (no longer considers Unit
/// Control), and the second waits as well. (The Barracks here have no power, which makes no difference to a unit
/// without room: the HUD's figure with a unit in production is the sim's, `tests/production/capacity.rs`.)
#[test]
fn q_stays_available_at_the_unit_control_cap() {
    let mut app = production_game(193, 1000);
    let unit_control = |app: &App| app.world().resource::<SimRes>().unit_control(P1);
    let waiting = |app: &App, id| {
        let sim = app.world().resource::<SimRes>();
        sim.production_status(ObjectId(id)).and_then(|status| status.blocked)
    };
    assert_eq!(unit_control(&app), unit_control_cap());
    click(&mut app, barracks_at(15), &[]);
    assert_eq!(look(&mut app, q()), Some(ButtonLook::Common), "at the cap");
    tap(&mut app, &[], KeyQ);
    assert_eq!((queued(&app, 15), bank(&app)), (1, 950), "queued and paid");
    assert_eq!(waiting(&app, 15), Some(ArmyResource::UnitControl));
    assert_eq!(feedback(&app), Some(UNIT_CONTROL_TEXT), "the wait begins");
    let lines = activity(&mut app).expect("the activity area shows");
    assert_eq!(
        lines,
        "Training Peacekeeper: 0%\nWaiting for Unit Control\nQueue: 1 / 20"
    );
    assert_eq!(look(&mut app, q()), Some(ButtonLook::Common));

    select_barracks(&mut app, &[15, 16]);
    tap(&mut app, &[], KeyQ);
    assert_eq!(given_since(&app, 1), [(P1, vec![15, 16], TRAIN)]);
    assert_eq!(([queued(&app, 15), queued(&app, 16)], bank(&app)), ([2, 1], 850));
    assert_eq!(waiting(&app, 16), Some(ArmyResource::UnitControl));
    assert_eq!(unit_control(&app), unit_control_cap());
}

/// `> ObjectInterfaceState[Barracks]`. Without one, E is greyed, says Requires a Career Campus when pressed and sends
/// nothing; with a Career Campus (a debug spawn) it queues a Field Engineer for 75 Space Crystals and its Supply, 1
/// (`factions/gdo/units/field_engineer.md > Placeholder stats`), which the bank holds. The Career Campus lost, E is
/// greyed again, and the Field Engineer stays queued (`core/tech_and_research.md > Tech Prerequisites > Unit
/// Prerequisites`; these Barracks have no power, so it never comes out here: the sim's `field_engineer` tests have it
/// come out).
#[test]
fn e_trains_a_field_engineer_once_a_career_campus_stands() {
    use ButtonLook::{Common, Disabled};
    const FIELD_ENGINEER: ObjectKind = ObjectKind::FieldEngineer;
    let e = slot(0, 2);
    let mut app = production_game(0, 1000);
    let bank_with_a_supply = DebugCommand::SetResources {
        player: P1,
        crystals: 1000,
        supplies: 1,
        alloys: 0,
        essence: 0,
        flux: 0,
    };
    submit(&mut app, P1, Command::Debug(bank_with_a_supply));
    click(&mut app, barracks_at(15), &[]);
    assert_eq!(look(&mut app, e), Some(Disabled), "no Career Campus");
    tap(&mut app, &[], KeyE);
    assert_eq!(feedback(&app), Some("Requires a Career Campus"));
    assert_eq!(productions(&app), []);

    let spawn = DebugCommand::Spawn {
        kind: ObjectKind::CareerCampus,
        owner: Some(P1),
        at: SpawnAt::Tile(TilePos::new(40, 30)),
        orientation: Default::default(),
    };
    submit(&mut app, P1, Command::Debug(spawn));
    updates(&mut app, 2);
    let sim = app.world().resource::<SimRes>();
    let campus = (sim.objects()).find(|o| o.kind == ObjectKind::CareerCampus);
    let campus = campus.expect("spawned").id;
    assert_eq!(look(&mut app, e), Some(Common));
    tap(&mut app, &[], KeyE);
    let train = ProductionCommand::Train(FIELD_ENGINEER);
    assert_eq!(productions(&app), [(P1, vec![15], train)]);
    updates(&mut app, 2);
    assert_eq!((queued(&app, 15), bank(&app)), (1, 925));

    submit(&mut app, P1, Command::Debug(DebugCommand::Remove { id: campus }));
    updates(&mut app, 2);
    assert_eq!(look(&mut app, e), Some(Disabled), "greyed again");
    tap(&mut app, &[], KeyE);
    assert_eq!(feedback(&app), Some("Requires a Career Campus"));
    assert_eq!(productions(&app).len(), 1, "nothing more sent");
    assert_eq!((queued(&app, 15), bank(&app)), (1, 925), "still queued, not refunded");
}

/// Hovering X on the research structures' panels (the Arsenal's, the Career Campus's) reads X: Cancel Upgrade
/// (`core/tech_and_research.md > Research > Shared Rules` 6).
#[test]
fn x_is_named_cancel_upgrade_on_the_arsenal_and_the_career_campus() {
    use sc_sim::Faction;
    use sc_sim::testing::ScenarioBuilder;
    use space_crystals::hud::info_panel::hint::CommandHint;
    let scenario = ScenarioBuilder::new(&vec![".".repeat(64); 48].join("\n"))
        .faction(P1, Faction::Gdo)
        .faction(PlayerId(2), Faction::Gdo)
        .spawn(ObjectKind::Arsenal, Some(P1), SpawnAt::Tile(TilePos::new(30, 12)))
        .spawn(ObjectKind::CareerCampus, Some(P1), SpawnAt::Tile(TilePos::new(40, 12)))
        .spawn(PK, Some(PlayerId(2)), SpawnAt::Point(Vec2::new(3800.0, 2900.0)));
    let mut app = game_of(scenario.build());
    for tile in [Vec2::new(30.0, 12.0), Vec2::new(40.0, 12.0)] {
        click(&mut app, tile * 64.0 + Vec2::splat(40.0), &[]);
        assert_eq!(selected(&app).len(), 1);
        let surface = app.world().resource::<SurfaceSize>().logical();
        input(&mut app).cursor = Some(
            CommandGrid::on(surface)
                .slot_rect(CommandSlot::CANCEL_PRODUCTION)
                .center(),
        );
        app.update();
        let mut query = app.world_mut().query_filtered::<&Text, With<CommandHint>>();
        let text = query.single(app.world()).expect("one hint").0.clone();
        assert_eq!(text, "X: Cancel Upgrade");
    }
}

/// The feedback line belongs to the player who caused it (found by after F2 switches player, player 1's refusal message
/// still shows to player 2). Player 1's greyed E (Requires a Career Campus, a press) and a Train that a Barracks didn't
/// queue for want of Space Crystals (Not enough Space Crystals, the sim's `ProductionRefused`) each show to player 1,
/// and go as the debug player switch (F2) makes player 2 the local player, not to come back as F2 returns to player 1.
/// Player 2's own greyed E, at a Barracks of theirs, shows to player 2, and goes as F2 returns to player 1.
#[test]
fn the_feedback_line_shows_only_to_the_player_who_caused_it() {
    let p2 = PlayerId(2);
    let mut app = production_game(0, 1000);
    click(&mut app, barracks_at(15), &[]);
    tap(&mut app, &[], KeyE);
    assert_eq!(feedback(&app), Some("Requires a Career Campus"));
    tap(&mut app, &[], KeyCode::F2);
    assert_eq!(local_player(&app), p2);
    assert_eq!(feedback(&app), None, "player 1's press, which player 2 never made");
    tap(&mut app, &[], KeyCode::F2);
    assert_eq!(local_player(&app), P1);
    assert_eq!(feedback(&app), None, "gone, not back");

    // Three Barracks and crystals for two Peacekeepers: the third doesn't queue, and the sim says so.
    select_barracks(&mut app, &BARRACKS);
    set_crystals(&mut app, 100);
    tap(&mut app, &[], KeyQ);
    assert_eq!(BARRACKS.map(|id| queued(&app, id)), [1, 1, 0]);
    assert_eq!(feedback(&app), Some(NO_CRYSTALS_TEXT));
    tap(&mut app, &[], KeyCode::F2);
    assert_eq!(feedback(&app), None, "player 1's refusal, not player 2's");
    let mut views = app
        .world_mut()
        .query_filtered::<&Visibility, With<TargetFeedbackView>>();
    assert!(
        views.iter(app.world()).all(|v| *v == Visibility::Hidden),
        "no band shows"
    );

    // Player 2's own: a Barracks of theirs (tiles (30, 12) to (32, 13)), its E greyed, with player 2's camera (F2 took
    // it to their start, `camera::players`) over the field.
    app.world_mut().resource_mut::<CameraView>().center = VIEW_CENTER;
    let spawn = DebugCommand::Spawn {
        kind: ObjectKind::Barracks,
        owner: Some(p2),
        at: SpawnAt::Tile(TilePos::new(30, 12)),
        orientation: Default::default(),
    };
    submit(&mut app, P1, Command::Debug(spawn));
    updates(&mut app, 2);
    click(&mut app, Vec2::new(31.5, 13.0) * 64.0, &[]);
    assert_eq!(selected(&app).len(), 1, "player 2's Barracks");
    tap(&mut app, &[], KeyE);
    assert_eq!(feedback(&app), Some("Requires a Career Campus"));
    tap(&mut app, &[], KeyCode::F2);
    assert_eq!(local_player(&app), P1);
    assert_eq!(feedback(&app), None, "player 2's press");
}

/// The InfoPanel's activity area, while it shows (the Altar's tests' too, `super::altar`).
pub(super) fn activity(app: &mut App) -> Option<String> {
    let mut texts = app.world_mut().query::<(&InfoText, &Text, &Node)>();
    texts
        .iter(app.world())
        .find(|(which, _, node)| **which == InfoText::Activity && node.display != Display::None)
        .map(|(_, text, _)| text.0.clone())
}
