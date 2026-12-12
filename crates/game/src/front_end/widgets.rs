//! The widgets of the menu screens (`core/game_flow.md`): a button, a dropdown and a selectable list, in the HUD's
//! colours. Each screen only places them.
//!
//! **Placing.** A widget is an absolute node with a [`WidgetBox`]: its place in percent of the surface's height, x
//! from the surface's horizontal centre. The same box gives the node's place and the rectangle a click is tested
//! against ([`WidgetBox::rect`]), so the widgets work in a window and in a headless test, which has no UI picking:
//! a click is a press of `InputAction::Select` at the cursor ([`ActionState::modal_pressed`]), and a screen that
//! uses widgets holds the input ([`crate::input::Modal`]).
//!
//! **Using.** A screen spawns [`menu_button`], [`dropdown`] and [`select_list`] under its root, and reads
//! [`WidgetEvent`]s: a click on an enabled button, a pick in a dropdown, a pick in a list. A widget's value is its
//! component ([`Dropdown::selected`], [`SelectList::selected`]), which the screen may set; setting it sends no event.
//! A test sends the events itself, or clicks.
//!
//! **Looks.** The widgets' nodes under the component are rebuilt when the component changes or the hovered part
//! does; nothing else holds state.

use bevy::picking::Pickable;
use bevy::prelude::*;

use crate::hud::{BAR_BACKGROUND, LABEL_COLOR, SECTION_BACKGROUND, SECTION_BORDER, TEXT_COLOR};
use crate::input::{ActionState, InputAction};
use crate::platform::SurfaceSize;

/// Placeholder: the text of every widget, in percent of the surface height.
const TEXT_VH: f32 = 2.8;
/// Placeholder: a list's row height, in percent of the surface height, unless the list says otherwise
/// ([`select_list_of_rows`]).
pub const ROW_HEIGHT_VH: f32 = 4.0;
/// Placeholder: padding before a label, in percent of the surface height.
const LABEL_PAD_VH: f32 = 1.0;
const BORDER_PX: f32 = 1.0;
/// The part of a widget under the cursor (placeholder).
const HOVERED_BACKGROUND: Color = Color::srgb(0.20, 0.23, 0.29);
/// The selected row of a list (placeholder).
const SELECTED_BACKGROUND: Color = Color::srgb(0.16, 0.26, 0.38);
/// The label of something that can't be used (placeholder).
pub const GREYED_TEXT: Color = Color::srgb(0.36, 0.39, 0.44);

/// Where a widget is: percent of the surface's height, x from the surface's horizontal centre to the widget's left
/// edge, y from the surface's top to its top.
#[derive(Component, Copy, Clone, Debug, PartialEq)]
pub struct WidgetBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl WidgetBox {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// The rectangle on a surface of `surface` logical pixels, from its top-left corner.
    pub fn rect(self, surface: Vec2) -> Rect {
        let vh = surface.y / 100.0;
        let left = surface.x / 2.0 + self.x * vh;
        Rect::new(left, self.y * vh, left + self.w * vh, (self.y + self.h) * vh)
    }

    pub fn node(self) -> Node {
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            margin: UiRect::left(Val::Vh(self.x)),
            top: Val::Vh(self.y),
            width: Val::Vh(self.w),
            height: Val::Vh(self.h),
            border: UiRect::all(px(BORDER_PX)),
            ..default()
        }
    }
}

/// What a widget tells its screen.
#[derive(Message, Copy, Clone, Debug, PartialEq, Eq)]
pub enum WidgetEvent {
    /// An enabled [`MenuButton`] was clicked.
    Clicked(Entity),
    /// An option of a [`Dropdown`] was picked (it is closed, and holds the option).
    Picked { dropdown: Entity, index: usize },
    /// An available row of a [`SelectList`] was picked (it is the list's selection now).
    Selected { list: Entity, index: usize },
}

/// A button: enabled, or greyed (a click on it does nothing).
#[derive(Component, Clone, Debug)]
pub struct MenuButton {
    pub label: String,
    pub enabled: bool,
}

/// A dropdown: shows `selected`; a click opens `options` below it, over what is there.
#[derive(Component, Clone, Debug)]
pub struct Dropdown {
    pub options: Vec<String>,
    pub selected: usize,
    pub open: bool,
}

impl Dropdown {
    /// The option's text.
    pub fn value(&self) -> &str {
        self.options.get(self.selected).map_or("", String::as_str)
    }

    /// The options' list below `bounds`, the dropdown's own rectangle.
    fn popup(&self, bounds: Rect) -> Rect {
        let h = bounds.height();
        Rect::new(
            bounds.min.x,
            bounds.max.y,
            bounds.max.x,
            bounds.max.y + h * self.options.len() as f32,
        )
    }

    /// The option at `at`, while open.
    fn option_at(&self, bounds: Rect, at: Vec2) -> Option<usize> {
        let popup = self.popup(bounds);
        popup
            .contains(at)
            .then(|| (((at.y - popup.min.y) / bounds.height()) as usize).min(self.options.len().saturating_sub(1)))
            .filter(|_| !self.options.is_empty())
    }
}

/// A row of a [`SelectList`]; one with a reason can't be selected, and shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRow {
    pub text: String,
    pub unavailable: Option<String>,
}

impl ListRow {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            unavailable: None,
        }
    }

    pub fn unavailable(text: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            unavailable: Some(reason.into()),
        }
    }
}

/// A list of rows, one selected; longer than its box, it scrolls with the mouse wheel.
#[derive(Component, Clone, Debug)]
pub struct SelectList {
    pub rows: Vec<ListRow>,
    pub selected: Option<usize>,
    /// The rows scrolled off the top, whole or in part.
    pub scroll: f32,
    /// A row's height, in percent of the surface height: a row of several lines is taller.
    pub row_vh: f32,
}

impl SelectList {
    /// The most the list scrolls in a box `box_h_vh` high.
    pub fn max_scroll(&self, box_h_vh: f32) -> f32 {
        (self.rows.len() as f32 - box_h_vh / self.row_vh).max(0.0)
    }

    /// The row at `at` in `bounds`, on a surface `surface_h` pixels high.
    fn row_at(&self, bounds: Rect, at: Vec2, surface_h: f32) -> Option<usize> {
        if !bounds.contains(at) {
            return None;
        }
        let row_h = self.row_vh * surface_h / 100.0;
        let row = ((at.y - bounds.min.y) / row_h + self.scroll) as usize;
        (row < self.rows.len()).then_some(row)
    }
}

/// The part under the cursor: a widget and its option or row (0 for a button, the dropdown's box).
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub struct WidgetHover(pub Option<(Entity, usize)>);

/// A button at `at`.
pub fn menu_button(at: WidgetBox, label: impl Into<String>, enabled: bool) -> impl Bundle {
    (
        Name::new("Button"),
        at,
        Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..at.node()
        },
        MenuButton {
            label: label.into(),
            enabled,
        },
        BackgroundColor(SECTION_BACKGROUND),
        BorderColor::all(SECTION_BORDER),
        Pickable::IGNORE,
    )
}

/// A dropdown at `at` with `options`, `selected` chosen.
pub fn dropdown(at: WidgetBox, options: Vec<String>, selected: usize) -> impl Bundle {
    (
        Name::new("Dropdown"),
        at,
        Node {
            align_items: AlignItems::Center,
            padding: UiRect::left(Val::Vh(LABEL_PAD_VH)),
            ..at.node()
        },
        Dropdown {
            options,
            selected,
            open: false,
        },
        BackgroundColor(SECTION_BACKGROUND),
        BorderColor::all(SECTION_BORDER),
        Pickable::IGNORE,
    )
}

/// A list at `at` of `rows`, none selected.
pub fn select_list(at: WidgetBox, rows: Vec<ListRow>) -> impl Bundle {
    select_list_of_rows(at, rows, ROW_HEIGHT_VH)
}

/// A list whose rows are `row_vh` high (percent of the surface height), for rows of more than one line.
pub fn select_list_of_rows(at: WidgetBox, rows: Vec<ListRow>, row_vh: f32) -> impl Bundle {
    (
        Name::new("List"),
        at,
        Node {
            overflow: Overflow::clip(),
            ..at.node()
        },
        SelectList {
            rows,
            selected: None,
            scroll: 0.0,
            row_vh,
        },
        BackgroundColor(BAR_BACKGROUND),
        BorderColor::all(SECTION_BORDER),
        Pickable::IGNORE,
    )
}

pub(super) struct WidgetsPlugin;

impl Plugin for WidgetsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<WidgetEvent>()
            .init_resource::<WidgetHover>()
            .add_systems(Update, (use_widgets, rebuild_widgets).chain());
    }
}

/// Hovers, clicks and scrolls the widgets. An open dropdown takes the click: a pick closes it, a click elsewhere
/// closes it and nothing else happens. A widget takes no click in the frame it appears: that press opened its screen
/// (such as the playtest menu's Quit, which shows the main menu before this frame's `Update`).
pub(super) fn use_widgets(
    actions: Res<ActionState>,
    size: Res<SurfaceSize>,
    mut hover: ResMut<WidgetHover>,
    buttons: Query<(Entity, Ref<WidgetBox>, &MenuButton)>,
    mut dropdowns: Query<(Entity, Ref<WidgetBox>, &mut Dropdown)>,
    mut lists: Query<(Entity, Ref<WidgetBox>, &mut SelectList)>,
    mut events: MessageWriter<WidgetEvent>,
) {
    let surface = size.logical();
    let cursor = actions.cursor();
    let click = actions.modal_pressed(InputAction::Select);
    let at = cursor.unwrap_or(Vec2::splat(f32::NEG_INFINITY));

    if let Some((entity, b, mut dropdown)) = dropdowns.iter_mut().find(|(_, _, d)| d.open) {
        let option = dropdown.option_at(b.rect(surface), at);
        hover.set_if_neq(WidgetHover(option.map(|i| (entity, i))));
        if click {
            dropdown.open = false;
            if let Some(index) = option {
                dropdown.selected = index;
                events.write(WidgetEvent::Picked {
                    dropdown: entity,
                    index,
                });
            }
        }
        return;
    }

    let mut over = None;
    for (entity, b, button) in &buttons {
        if button.enabled && b.rect(surface).contains(at) {
            over = Some((entity, 0));
            if click && !b.is_added() {
                events.write(WidgetEvent::Clicked(entity));
            }
        }
    }
    for (entity, b, mut dropdown) in &mut dropdowns {
        if b.rect(surface).contains(at) {
            over = Some((entity, 0));
            if click && !b.is_added() {
                dropdown.open = true;
            }
        }
    }
    let wheel = actions.modal_wheel();
    for (entity, b, mut list) in &mut lists {
        let bounds = b.rect(surface);
        let Some(row) = list.row_at(bounds, at, surface.y) else {
            continue;
        };
        if list.rows[row].unavailable.is_none() {
            over = Some((entity, row));
            if click && !b.is_added() {
                list.selected = Some(row);
                events.write(WidgetEvent::Selected {
                    list: entity,
                    index: row,
                });
            }
        }
        if wheel != 0.0 {
            let max = list.max_scroll(b.h);
            list.scroll = (list.scroll - wheel).clamp(0.0, max);
        }
    }
    hover.set_if_neq(WidgetHover(over));
}

/// Rebuilds the nodes under each widget that changed, and under all when the hovered part changed.
#[allow(clippy::type_complexity)]
fn rebuild_widgets(
    mut commands: Commands,
    hover: Res<WidgetHover>,
    buttons: Query<(Entity, Ref<MenuButton>)>,
    dropdowns: Query<(Entity, &WidgetBox, Ref<Dropdown>)>,
    lists: Query<(Entity, Ref<SelectList>)>,
) {
    let hover_changed = hover.is_changed();
    let hovered = |entity: Entity, part: usize| hover.0 == Some((entity, part));
    for (entity, button) in &buttons {
        if !(hover_changed || button.is_changed()) {
            continue;
        }
        let color = if hovered(entity, 0) {
            HOVERED_BACKGROUND
        } else {
            SECTION_BACKGROUND
        };
        let text = if button.enabled { TEXT_COLOR } else { GREYED_TEXT };
        let mut e = commands.entity(entity);
        e.despawn_children().insert(BackgroundColor(color));
        e.with_child(label(&button.label, text));
    }
    for (entity, b, dropdown) in &dropdowns {
        if !(hover_changed || dropdown.is_changed()) {
            continue;
        }
        let color = if hovered(entity, 0) && !dropdown.open {
            HOVERED_BACKGROUND
        } else {
            SECTION_BACKGROUND
        };
        let mut e = commands.entity(entity);
        // Over the widgets after it while open.
        e.despawn_children()
            .insert((BackgroundColor(color), ZIndex(i32::from(dropdown.open))));
        e.with_child(label(dropdown.value(), TEXT_COLOR));
        if dropdown.open {
            e.with_children(|dd| {
                dd.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(-BORDER_PX),
                        top: Val::Vh(b.h),
                        margin: UiRect::top(px(-BORDER_PX)),
                        width: Val::Vh(b.w),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                    BackgroundColor(SECTION_BACKGROUND),
                    Pickable::IGNORE,
                ))
                .with_children(|popup| {
                    for (i, option) in dropdown.options.iter().enumerate() {
                        let color = if hovered(entity, i) {
                            HOVERED_BACKGROUND
                        } else {
                            SECTION_BACKGROUND
                        };
                        popup.spawn((
                            Node {
                                height: Val::Vh(b.h),
                                align_items: AlignItems::Center,
                                padding: UiRect::left(Val::Vh(LABEL_PAD_VH)),
                                ..default()
                            },
                            BackgroundColor(color),
                            Pickable::IGNORE,
                            children![label(option, TEXT_COLOR)],
                        ));
                    }
                });
            });
        }
    }
    for (entity, list) in &lists {
        if !(hover_changed || list.is_changed()) {
            continue;
        }
        let mut e = commands.entity(entity);
        e.despawn_children();
        e.with_children(|outer| {
            outer
                .spawn((
                    Node {
                        position_type: PositionType::Relative,
                        top: Val::Vh(-list.scroll * list.row_vh),
                        width: percent(100),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|rows| {
                    for (i, row) in list.rows.iter().enumerate() {
                        let color = if list.selected == Some(i) {
                            SELECTED_BACKGROUND
                        } else if hovered(entity, i) {
                            HOVERED_BACKGROUND
                        } else {
                            BAR_BACKGROUND
                        };
                        let text = if row.unavailable.is_some() {
                            GREYED_TEXT
                        } else {
                            TEXT_COLOR
                        };
                        let mut r = rows.spawn((
                            Node {
                                height: Val::Vh(list.row_vh),
                                flex_shrink: 0.0,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                padding: UiRect::horizontal(Val::Vh(LABEL_PAD_VH)),
                                ..default()
                            },
                            BackgroundColor(color),
                            Pickable::IGNORE,
                        ));
                        r.with_child(label(&row.text, text));
                        if let Some(reason) = &row.unavailable {
                            r.with_child(label(reason, LABEL_COLOR));
                        }
                    }
                });
        });
    }
}

fn label(text: &str, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(FontSize::Vh(TEXT_VH)),
        TextColor(color),
        Pickable::IGNORE,
    )
}
