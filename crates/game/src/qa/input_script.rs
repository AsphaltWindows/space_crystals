//! `--input-script`: the virtual keyboard and mouse ([`InjectedInput`]) driven at given ticks, for QA screenshots of
//! what only input shows, such as a selection box being dragged. The sim waits at each step's tick until the step
//! has been applied ([`super::QaState::next_stop`]), so a step lands at its tick however the frames fall, and a frame
//! more ([`input_read`]), in which a tapped button is read in full: a button that goes down and up
//! before a frame is held in it and ends in the next (`crate::input`), where a tapped click becomes a click. So a
//! step's input acts at its tick at any pace. Without that frame, under `--fast` the sim ran on to the next stop
//! before a tapped click was read, the click's order with it: a click right after a menu's keys placed no building
//! in time for the next screenshot.
//!
//! One step a frame while the sim runs: the steps of one tick apply in consecutive frames, in file order, the sim
//! waiting at the tick for the last of them. A step that opens the playtest menu (F10, `crate::playtest_menu`)
//! pauses the game, and the one that clicks in the menu comes at the same tick, once the menu holds the input.
//!
//! On a screen whose sim stands still, its ticks don't keep the steps apart: a menu (no sim runs there, tick 0), a
//! paused sim (the Arena setup, the map editor, the playtest menu) or a game that is over. There each step leaves
//! [`MENU_SETTLE_FRAMES`] after itself, so that its input is read in full and what it opened is laid out before the
//! next step's input lands. Bevy's picking needs both: a tapped click reaches it as a press and, a frame later, a
//! release ([`send_pointer_input`]); a widget's press is taken by what the pointer is over in its own frame, and a
//! button pressed again in the frame of its last click's release is still held, so that click is lost. A new screen
//! settles as long before its first step: the one the run opens on, and the one a step leads to.
//!
//! On the menus the steps are written at tick 0 and apply in file order; a game or replay a click starts has a sim of
//! its own from tick 0, whose ticks the later steps wait for. A step that leaves the game (the playtest menu's Quit,
//! to the main menu, or an Arena fight's Edit, to its setup) brings the sim of the screen it leads to, back at tick 0:
//! the steps after it are written at that screen's tick, 0 on a menu or the Arena setup, and apply once it has
//! settled. A step's `screenshot` is taken once its input has been read and the screen has settled, wherever the sim
//! then stands (on the screen a leaving step led to), the sim held there meanwhile ([`super::QaState::next_stop`]);
//! the next step waits for the file, as for a seek under way.

use std::path::{Path, PathBuf};

use bevy::picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use sc_sim::Tick;
use serde::Deserialize;

use super::QaState;
use crate::front_end::AppScreen;
use crate::input::InjectedInput;
use crate::platform::RenderSurface;
use crate::sim_driver::{SimControl, SimRes};

/// Frames a step leaves before the next one on a screen whose sim stands still, and a new screen before its first
/// step (module docs): a click that opens another screen or a panel takes a frame or two to show it, and the next
/// step's click must meet its widgets.
const MENU_SETTLE_FRAMES: u32 = 3;

/// One entry of an `--input-script` file: what the virtual keyboard and mouse do in the first frame at `tick`, in
/// this order: the cursor moves, buttons go down, buttons are tapped (down and up before the frame), buttons go up.
/// A button stays down until a later step releases it. E.g. `{"tick": 3, "cursor": [640, 300], "press":
/// ["MouseLeft"]}`, then `{"tick": 5, "cursor": [800, 420]}`, then `{"tick": 8, "release": ["MouseLeft"]}` drags a
/// box; `{"tick": 9, "press": ["ControlLeft"], "tap": ["Digit1"], "release": ["ControlLeft"]}` is Ctrl+1.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputStep {
    pub tick: Tick,
    /// Where the cursor goes, in logical pixels from the surface's top-left corner.
    #[serde(default)]
    pub cursor: Option<Vec2>,
    #[serde(default)]
    pub press: Vec<ScriptButton>,
    #[serde(default)]
    pub tap: Vec<ScriptButton>,
    #[serde(default)]
    pub release: Vec<ScriptButton>,
    /// A screenshot to save once this step's input has been read and the screen has settled, wherever the sim then
    /// stands: after a step that leaves the game, of the screen it leads to. The next step waits until the file is
    /// written.
    #[serde(default)]
    pub screenshot: Option<PathBuf>,
}

/// A key or mouse button, by name: `MouseLeft`, `MouseRight`, `MouseMiddle`, or a key as Bevy's `KeyCode` names it,
/// among `KeyA`–`KeyZ`, `Digit0`–`Digit9`, `F1`–`F12`, `ShiftLeft`, `ControlLeft`, `AltLeft` (and their `Right`
/// twins), `Tab`, `Escape`, `Enter`, `Space`, `Period`, `Minus`, `Equal` and `ArrowLeft`/`Right`/`Up`/`Down`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum ScriptButton {
    Key(KeyCode),
    Mouse(MouseButton),
}

impl TryFrom<String> for ScriptButton {
    type Error = String;

    fn try_from(name: String) -> Result<Self, String> {
        match name.as_str() {
            "MouseLeft" => Ok(ScriptButton::Mouse(MouseButton::Left)),
            "MouseRight" => Ok(ScriptButton::Mouse(MouseButton::Right)),
            "MouseMiddle" => Ok(ScriptButton::Mouse(MouseButton::Middle)),
            _ => key_named(&name)
                .map(ScriptButton::Key)
                .ok_or_else(|| format!("unknown button {name:?}")),
        }
    }
}

impl ScriptButton {
    fn press(self, input: &mut InjectedInput) {
        match self {
            ScriptButton::Key(key) => input.keys.press(key),
            ScriptButton::Mouse(button) => input.mouse.press(button),
        }
    }

    fn release(self, input: &mut InjectedInput) {
        match self {
            ScriptButton::Key(key) => input.keys.release(key),
            ScriptButton::Mouse(button) => input.mouse.release(button),
        }
    }
}

/// The key a script names ([`ScriptButton`]).
fn key_named(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    const DIGITS: [KeyCode; 10] = [
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    ];
    const LETTERS: [KeyCode; 26] = [
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR,
        KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
    ];
    const FUNCTION: [KeyCode; 12] = [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12];
    let indexed = |prefix: &str, base: usize| {
        name.strip_prefix(prefix)
            .filter(|n| !n.starts_with('0') || n.len() == 1)
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|n| n.checked_sub(base))
    };
    if let Some(d) = indexed("Digit", 0) {
        return DIGITS.get(d).copied();
    }
    if let Some(f) = indexed("F", 1) {
        return FUNCTION.get(f).copied();
    }
    if let Some(letter) = name.strip_prefix("Key")
        && let [c @ b'A'..=b'Z'] = letter.as_bytes()
    {
        return Some(LETTERS[usize::from(c - b'A')]);
    }
    Some(match name {
        "ShiftLeft" => ShiftLeft,
        "ShiftRight" => ShiftRight,
        "ControlLeft" => ControlLeft,
        "ControlRight" => ControlRight,
        "AltLeft" => AltLeft,
        "AltRight" => AltRight,
        "Tab" => Tab,
        "Escape" => Escape,
        "Enter" => Enter,
        "Space" => Space,
        "Period" => Period,
        "Minus" => Minus,
        "Equal" => Equal,
        "ArrowLeft" => ArrowLeft,
        "ArrowRight" => ArrowRight,
        "ArrowUp" => ArrowUp,
        "ArrowDown" => ArrowDown,
        _ => return None,
    })
}

/// Reads an `--input-script` file: a JSON list of [`InputStep`]s, applied in file order, each once the sim has reached
/// its tick.
pub fn load_input_script(path: &Path) -> Result<Vec<InputStep>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} is not a list of input steps: {e}", path.display()))
}

/// Applies the next step of the sim's tick to the virtual keyboard and mouse, before the input layer reads them: one
/// a frame, in file order, a screen whose sim stands still settling after each (module docs). The sim waits where it
/// stands through the next frame ([`input_read`]), and till the step's screenshot is saved.
pub(super) fn apply_input_script(
    mut qa: ResMut<QaState>,
    sim: Res<SimRes>,
    control: Res<SimControl>,
    screen: Option<Res<State<AppScreen>>>,
    mut input: ResMut<InjectedInput>,
    mut started: Local<bool>,
) {
    // The first frame, whose screen is laid out only at its end, and a new screen (seen a frame after it came): the
    // next step waits as after a step on a menu.
    let first = !std::mem::replace(&mut *started, true);
    if first || screen.as_ref().is_some_and(|screen| screen.is_changed()) {
        qa.settle = MENU_SETTLE_FRAMES;
    }
    let tick = sim.tick();
    // Waiting: the screen still settling, the last step's screenshot not yet saved (the next step's input must not
    // reach it), a replay's seek under way (the sim is about to be replaced).
    let waiting = if qa.settle > 0 {
        qa.settle -= 1;
        true
    } else {
        control.seeking || qa.step_shot.is_some()
    };
    let step = if waiting {
        None
    } else {
        qa.input_steps.pop_front_if(|s| s.tick <= tick)
    };
    qa.input_applied = step.is_some();
    if let Some(step) = step {
        qa.input_unread = true;
        let menu = screen.as_ref().is_some_and(|screen| !screen.shows_world());
        if menu || control.paused || sim.outcome().is_some() {
            qa.settle = MENU_SETTLE_FRAMES;
        }
        if let Some(cursor) = step.cursor {
            input.cursor = Some(cursor);
        }
        for &button in &step.press {
            button.press(&mut input);
        }
        for &button in &step.tap {
            button.press(&mut input);
            button.release(&mut input);
        }
        for &button in &step.release {
            button.release(&mut input);
        }
        qa.step_shot = step.screenshot;
    }
}

/// What Bevy's picking was last told of the script's mouse ([`send_pointer_input`]).
#[derive(Default, Debug)]
pub(super) struct ScriptPointer {
    at: Option<Vec2>,
    /// Buttons tapped in the last frame, released for picking in this one.
    releases: Vec<PointerButton>,
}

/// Mirrors the step's mouse into Bevy's picking as [`PointerInput`]s of the mouse pointer on the frame's render
/// target, so that a widget reacting to picking's events (a `bevy::ui_widgets::Button`'s `Activate`) takes a
/// scripted click as a real one. Runs after [`apply_input_script`] and before picking reads its input. A tapped
/// button is released for picking a frame later, as the input layer holds it (module docs): picking clicks what the
/// pointer hovered in the frame before the release, so a press and release in one frame from a new position
/// would click nothing. Only in a run with an input script, whose mouse is picking's only one
/// ([`super::QaPlugin`]).
pub(super) fn send_pointer_input(
    input: Res<InjectedInput>,
    surface: Res<RenderSurface>,
    primary: Query<Entity, With<PrimaryWindow>>,
    mut pointer: Local<ScriptPointer>,
    mut out: MessageWriter<PointerInput>,
) {
    let Some(target) = surface.target.normalize(primary.single().ok()) else {
        return;
    };
    let Some(at) = input.cursor.or(pointer.at) else {
        return;
    };
    let location = Location { target, position: at };
    let mut send = |action| out.write(PointerInput::new(PointerId::Mouse, location.clone(), action));
    for button in std::mem::take(&mut pointer.releases) {
        send(PointerAction::Release(button));
    }
    if pointer.at != Some(at) {
        let delta = pointer.at.map_or(Vec2::ZERO, |last| at - last);
        send(PointerAction::Move { delta });
        pointer.at = Some(at);
    }
    let buttons = [
        (MouseButton::Left, PointerButton::Primary),
        (MouseButton::Right, PointerButton::Secondary),
        (MouseButton::Middle, PointerButton::Middle),
    ];
    for (mouse, button) in buttons {
        let tapped = input.mouse.just_pressed(mouse) && !input.mouse.pressed(mouse);
        if input.mouse.just_pressed(mouse) {
            send(PointerAction::Press(button));
        }
        if tapped {
            pointer.releases.push(button);
        } else if input.mouse.just_released(mouse) {
            send(PointerAction::Release(button));
        }
    }
}

/// The end of a frame that applied no step: the last step's input has been read in full, a tapped
/// click's too, and the sim may go on from where it stands (module docs). Before [`super::QaState::next_stop`] is
/// read.
pub(super) fn input_read(mut qa: ResMut<QaState>) {
    if !qa.input_applied {
        qa.input_unread = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_go_by_their_names() {
        let button = |name: &str| ScriptButton::try_from(name.to_string());
        assert_eq!(button("MouseLeft"), Ok(ScriptButton::Mouse(MouseButton::Left)));
        assert_eq!(button("Digit0"), Ok(ScriptButton::Key(KeyCode::Digit0)));
        assert_eq!(button("Digit9"), Ok(ScriptButton::Key(KeyCode::Digit9)));
        assert_eq!(button("KeyQ"), Ok(ScriptButton::Key(KeyCode::KeyQ)));
        assert_eq!(button("F2"), Ok(ScriptButton::Key(KeyCode::F2)));
        assert_eq!(button("F12"), Ok(ScriptButton::Key(KeyCode::F12)));
        assert_eq!(button("ControlLeft"), Ok(ScriptButton::Key(KeyCode::ControlLeft)));
        for bad in ["Digit10", "Digit01", "F0", "F13", "Keyq", "KeyAB", "Mouse", "Shift"] {
            assert!(button(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn steps_read_from_json_with_defaults() {
        let steps: Vec<InputStep> = serde_json::from_str(
            r#"[{"tick": 3, "cursor": [640, 300], "press": ["MouseLeft"]}, {"tick": 9, "tap": ["Tab"]}]"#,
        )
        .unwrap();
        assert_eq!(steps[0].cursor, Some(Vec2::new(640.0, 300.0)));
        assert_eq!(steps[0].press, [ScriptButton::Mouse(MouseButton::Left)]);
        assert!(steps[1].press.is_empty() && steps[1].release.is_empty());
        assert_eq!(steps[1].tap, [ScriptButton::Key(KeyCode::Tab)]);
        let unknown = serde_json::from_str::<Vec<InputStep>>(r#"[{"tick": 1, "click": []}]"#);
        assert!(unknown.is_err());
    }

    /// The pointer actions picking gets in each of the next frames, the script's mouse set before each.
    fn pointer_frames(steps: &[fn(&mut InjectedInput)]) -> Vec<Vec<String>> {
        let mut app = App::new();
        let target = bevy::camera::RenderTarget::Image(Handle::<Image>::default().into());
        app.init_resource::<InjectedInput>()
            .insert_resource(RenderSurface { target })
            .add_message::<PointerInput>()
            .add_systems(Update, send_pointer_input);
        let mut frames = Vec::new();
        for step in steps {
            step(&mut app.world_mut().resource_mut::<InjectedInput>());
            app.update();
            let mut input = app.world_mut().resource_mut::<InjectedInput>();
            input.mouse.clear();
            let mut sent = app.world_mut().resource_mut::<Messages<PointerInput>>();
            frames.push(sent.drain().map(|m| format!("{:?}", m.action)).collect());
        }
        frames
    }

    /// A scripted click reaches picking: the move and the press in its frame, the release in the next, as a real click
    /// is seen over two frames; a press held across steps is released with its step.
    #[test]
    fn scripted_mouse_input_reaches_picking() {
        let frames = pointer_frames(&[
            |input| {
                input.cursor = Some(Vec2::new(10.0, 20.0));
                input.mouse.press(MouseButton::Left);
                input.mouse.release(MouseButton::Left);
            },
            |_| {},
            |_| {},
            |input| input.mouse.press(MouseButton::Right),
            |input| input.mouse.release(MouseButton::Right),
        ]);
        let expected: [&[&str]; 5] = [
            &["Move { delta: Vec2(0.0, 0.0) }", "Press(Primary)"],
            &["Release(Primary)"],
            &[],
            &["Press(Secondary)"],
            &["Release(Secondary)"],
        ];
        assert_eq!(
            frames,
            expected.map(|f| f.iter().map(|s| s.to_string()).collect::<Vec<_>>())
        );
    }

    /// What picking gets in each of `frames` frames on an Arena setup, a world screen whose sim stands still (paused),
    /// from a script of two clicks on one spot in consecutive steps.
    fn still_screen_frames(frames: usize) -> Vec<Vec<String>> {
        let click = InputStep {
            tick: 0,
            cursor: Some(Vec2::new(650.0, 670.0)),
            press: Vec::new(),
            tap: vec![ScriptButton::Mouse(MouseButton::Left)],
            release: Vec::new(),
            screenshot: None,
        };
        let config = super::super::QaConfig {
            input_script: vec![click.clone(), click],
            ..default()
        };
        let sim = sc_sim::Sim::new(&crate::front_end::idle_scenario());
        let target = bevy::camera::RenderTarget::Image(Handle::<Image>::default().into());
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .insert_state(AppScreen::ArenaSetup)
            .insert_resource(QaState::new(config))
            .insert_resource(SimRes::new(sim))
            .insert_resource(SimControl {
                paused: true,
                ..default()
            })
            .init_resource::<InjectedInput>()
            .insert_resource(RenderSurface { target })
            .add_message::<PointerInput>()
            .add_systems(Update, (apply_input_script, send_pointer_input, input_read).chain());
        (0..frames)
            .map(|_| {
                app.update();
                app.world_mut().resource_mut::<InjectedInput>().mouse.clear();
                let mut sent = app.world_mut().resource_mut::<Messages<PointerInput>>();
                sent.drain().map(|m| format!("{:?}", m.action)).collect()
            })
            .collect()
    }

    /// On a screen whose sim stands still, each of two clicks on one button in consecutive steps reaches picking in
    /// full, the first one's release in a frame before the second one's press: a press in the frame of the last
    /// click's release finds the button still held, and its click activates nothing.
    #[test]
    fn on_a_still_screen_a_click_is_released_before_the_next_steps_press() {
        let frames = still_screen_frames(20);
        let count = |action: &str| frames.iter().flatten().filter(|a| a.starts_with(action)).count();
        assert_eq!((count("Press"), count("Release")), (2, 2), "{frames:?}");
        let has = |frame: &Vec<String>, action: &str| frame.iter().any(|a| a.starts_with(action));
        assert!(
            frames.iter().all(|f| !(has(f, "Press") && has(f, "Release"))),
            "a release shares its frame with the next press: {frames:?}"
        );
    }
}
