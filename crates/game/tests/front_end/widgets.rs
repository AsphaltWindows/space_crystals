//! The menus' widgets (`front_end/widgets.rs`) on the QA screen, clicked through the virtual mouse: a button runs
//! only when enabled, a dropdown opens, picks and closes on a click elsewhere, a list selects, refuses a greyed
//! row and scrolls.

use bevy::ecs::message::Messages;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use space_crystals::front_end::AppScreen;
use space_crystals::front_end::widgets::{Dropdown, MenuButton, SelectList, WidgetBox, WidgetEvent};
use space_crystals::input::InjectedInput;
use space_crystals::platform::{DisplayMode, SurfaceSize};
use space_crystals::{AppConfig, build_app};

fn gallery() -> App {
    let mut config = AppConfig::main_menu();
    config.start = AppScreen::Widgets;
    config.display = DisplayMode::Headless;
    let mut app = build_app(config);
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.finish();
    app.cleanup();
    app.update();
    app.update();
    app
}

fn events(app: &App) -> Vec<WidgetEvent> {
    let messages = app.world().resource::<Messages<WidgetEvent>>();
    messages.iter_current_update_messages().copied().collect()
}

/// The widgets of one kind, top down.
fn of<C: Component>(app: &mut App) -> Vec<(Entity, WidgetBox)> {
    let world = app.world_mut();
    let mut q = world.query_filtered::<(Entity, &WidgetBox), With<C>>();
    let mut v: Vec<_> = q.iter(world).map(|(e, b)| (e, *b)).collect();
    v.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
    v
}

fn at(app: &App, b: WidgetBox, dx: f32, dy: f32) -> Vec2 {
    let size = app.world().resource::<SurfaceSize>().logical();
    b.rect(size).center() + Vec2::new(dx, dy)
}

fn click_box(app: &mut App, b: WidgetBox, dx: f32, dy: f32) {
    let to = at(app, b, dx, dy);
    click_at(app, to);
}

fn click_at(app: &mut App, at: Vec2) {
    let mut input = app.world_mut().resource_mut::<InjectedInput>();
    input.cursor = Some(at);
    input.mouse.press(MouseButton::Left);
    input.mouse.release(MouseButton::Left);
    app.update();
}

fn row_height(app: &App) -> f32 {
    app.world().resource::<SurfaceSize>().logical().y * 0.04
}

#[test]
fn a_click_runs_an_enabled_button_and_not_a_greyed_one() {
    let mut app = gallery();
    let buttons = of::<MenuButton>(&mut app);
    let (start, back) = (buttons[0], buttons[1]);
    click_box(&mut app, start.1, 0.0, 0.0);
    assert_eq!(events(&app), [WidgetEvent::Clicked(start.0)]);
    click_box(&mut app, back.1, 0.0, 0.0);
    assert_eq!(events(&app), []);
    click_box(&mut app, start.1, 10_000.0, 0.0);
    assert_eq!(events(&app), [], "beside it");
}

#[test]
fn a_dropdown_opens_picks_and_closes_on_a_click_elsewhere() {
    let mut app = gallery();
    let (entity, b) = of::<Dropdown>(&mut app)[0];
    let value = |app: &mut App| {
        let d = app.world().get::<Dropdown>(entity).unwrap();
        (d.selected, d.open)
    };
    assert_eq!(value(&mut app), (0, false));
    click_box(&mut app, b, 0.0, 0.0);
    assert_eq!(value(&mut app), (0, true), "a click opens it");
    // The third option, below the box.
    let h = b.rect(app.world().resource::<SurfaceSize>().logical()).height();
    click_box(&mut app, b, 0.0, 3.0 * h);
    assert_eq!(value(&mut app), (2, false));
    assert_eq!(
        events(&app),
        [WidgetEvent::Picked {
            dropdown: entity,
            index: 2
        }]
    );
    // Open again, click elsewhere: closed, unchanged.
    click_box(&mut app, b, 0.0, 0.0);
    click_box(&mut app, b, 10_000.0, 0.0);
    assert_eq!(value(&mut app), (2, false));
    assert_eq!(events(&app), []);
    // The screen sets it.
    app.world_mut().get_mut::<Dropdown>(entity).unwrap().selected = 4;
    assert_eq!(value(&mut app), (4, false));
}

#[test]
fn a_list_selects_refuses_a_greyed_row_and_scrolls() {
    let mut app = gallery();
    let (entity, b) = of::<SelectList>(&mut app)[0];
    let rh = row_height(&app);
    let top = b.rect(app.world().resource::<SurfaceSize>().logical()).min;
    let row = |i: f32| top + Vec2::new(10.0, (i + 0.5) * rh);
    let selected = |app: &App| app.world().get::<SelectList>(entity).unwrap().selected;
    click_at(&mut app, row(1.0));
    assert_eq!(selected(&app), Some(1));
    assert_eq!(events(&app), [WidgetEvent::Selected { list: entity, index: 1 }]);
    click_at(&mut app, row(2.0));
    assert_eq!(selected(&app), Some(1), "row 3 is greyed");
    assert_eq!(events(&app), []);
    // Twelve rows in a box of six: the wheel scrolls it, and no further than the last row.
    app.world_mut().resource_mut::<InjectedInput>().wheel = -2.0;
    app.update();
    assert_eq!(app.world().get::<SelectList>(entity).unwrap().scroll, 2.0);
    click_at(&mut app, row(1.0));
    assert_eq!(selected(&app), Some(3), "the second row shown is the fourth");
    app.world_mut().resource_mut::<InjectedInput>().wheel = -50.0;
    app.update();
    assert_eq!(app.world().get::<SelectList>(entity).unwrap().scroll, 6.0);
    app.world_mut().resource_mut::<InjectedInput>().wheel = 50.0;
    app.update();
    assert_eq!(app.world().get::<SelectList>(entity).unwrap().scroll, 0.0);
}
