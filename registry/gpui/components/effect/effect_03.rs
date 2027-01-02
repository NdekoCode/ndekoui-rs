use gpui::{Bounds, Point, point};
use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::frames::{BoxProbe, use_box};
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::FileTextIcon;
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::follower::{Follower, use_follower};
use super::parts::rounded::hundredths_of;
use super::parts::use_hover::use_hover;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CursorMode {
    Name,
    Label,
    Crosshair,
}

/// Where the cursor is, and what lies under it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Presence {
    is_inside: bool,
    /// Over a field, which keeps the pointer of the system.
    is_native: bool,
    label: Option<&'static str>,
}

const AWAY: Presence = Presence {
    is_inside: false,
    is_native: false,
    label: None,
};

const INSIDE: Presence = Presence {
    is_inside: true,
    is_native: false,
    label: None,
};

const POINTER_STIFFNESS: f64 = 650.0;

const DEMO_STIFFNESS: f64 = 70.0;

const PRECISION: f64 = 0.2;

const ARRIVAL_MS: u64 = 420;

const FLIP_ACROSS_PX: f64 = 128.0;

const FLIP_DOWN_PX: f64 = 44.0;

const FADE_MS: u64 = 150;

const ARROW_BOX: &str = "-1 -1 16 21";

const ARROW_PATH: &str = "M0 0v15.2l4-3.9 2.6 5.9 2.7-1.2-2.6-5.8h5.6Z";

#[derive(Clone, Copy)]
struct CursorAreaHandle {
    follower: Follower<2>,
    presence: Signal<Presence>,
    last_label: Signal<&'static str>,
    arrival: CopyValue<Option<Timer>>,
    area: BoxProbe,
    tiles: [BoxProbe; 2],
    field: BoxProbe,
    is_still: bool,
}

fn is_over(place: BoxProbe, at: Point<Pixels>) -> bool {
    place.get().is_some_and(|bounds| bounds.contains(&at))
}

impl CursorAreaHandle {
    fn show(&self, next: Presence) {
        let new_label = next.label.filter(|label| self.last_label.get() != *label);
        if let Some(label) = new_label {
            self.last_label.set(label);
        }
        if self.presence.get() != next {
            self.presence.set(next);
        }
    }

    /// `at` is a place in the window.
    fn presence_at(&self, at: Point<Pixels>) -> Presence {
        if !is_over(self.area, at) {
            return AWAY;
        }
        let mut found = INSIDE;
        found.is_native = is_over(self.field, at);
        for (tile, place) in TILES.iter().zip(self.tiles) {
            if is_over(place, at) {
                found.label = Some(tile.action);
            }
        }
        found
    }

    fn forget_arrival(&self) {
        let waiting = self.arrival.with_mut(|arrival| arrival.take());
        if let Some(waiting) = waiting {
            waiting.clear();
        }
    }

    fn move_to(&self, at: Point<f64>, stiffness: f64) {
        let is_inside = self.presence.get().is_inside;
        if !is_inside {
            self.follower.place([at.x, at.y]);
            return;
        }
        self.follower.follow([at.x, at.y], stiffness);
    }

    fn leave(&self) {
        self.forget_arrival();
        self.show(AWAY);
    }

    fn follow_pointer(&self, event: &PointerEvent) {
        let Some(bounds) = self.area.get() else {
            return;
        };
        if self.is_still {
            return;
        }
        self.forget_arrival();
        let spot = event.element_coordinates();
        self.move_to(point(spot.x, spot.y), POINTER_STIFFNESS);
        let next = self.presence_at(on_window(bounds, point(spot.x, spot.y)));
        self.show(next);
    }

    fn leave_with_pointer(&self) {
        if !self.is_still {
            self.leave();
        }
    }

    fn glide_to(&self, place: Waypoint) {
        self.forget_arrival();
        let Some(bounds) = self.area.get() else {
            return;
        };
        let x = place.across * f64::from(bounds.size.width);
        let y = place.down * f64::from(bounds.size.height);
        let at = point(x, y);
        let on_window = on_window(bounds, at);
        if self.is_still {
            self.follower.place([x, y]);
            self.show(self.presence_at(on_window));
            return;
        }
        self.move_to(at, DEMO_STIFFNESS);
        self.show(INSIDE);
        let handle = *self;
        let arrive = move || {
            handle.arrival.set(None);
            handle.show(handle.presence_at(on_window));
        };
        let waiting = start_timeout(arrive, ARRIVAL_MS);
        self.arrival.set(Some(waiting));
    }
}

fn on_window(bounds: Bounds<Pixels>, at: Point<f64>) -> Point<Pixels> {
    bounds.origin + point(px(at.x as f32), px(at.y as f32))
}

#[track_caller]
fn use_cursor_area(window: &mut Window, cx: &mut App) -> CursorAreaHandle {
    let handle = CursorAreaHandle {
        follower: use_follower(window, cx, POINTER_STIFFNESS, PRECISION),
        presence: use_signal(window, cx, || AWAY),
        last_label: use_signal(window, cx, || ""),
        arrival: use_hook(window, cx, || CopyValue::new(None)),
        area: use_box(window, cx),
        tiles: [use_box(window, cx), use_box(window, cx)],
        field: use_box(window, cx),
        is_still: prefers_reduced_motion(cx),
    };
    use_drop(window, cx, move || handle.forget_arrival());
    handle
}

fn shown_look(is_shown: bool) -> Look {
    let opacity = f32::from(u8::from(is_shown));
    Look::new()
        .opacity(opacity)
        .transition(Moves::OPACITY, FADE_MS, Curve::Default)
}

/// Goes to the other side of the cursor near the right edge and near the bottom one.
fn flipped_look(is_near_right: bool, is_near_bottom: bool, across: Pixels, down: Pixels) -> Look {
    let mut look = Look::new();
    if is_near_right {
        look = look.translate_x_calc(-1.0, -across);
    }
    if is_near_bottom {
        look = look.translate_y_calc(-1.0, -down);
    }
    look
}

fn arrow(color: Hsla) -> impl IntoElement {
    let ink = Look::new().fill(color).stroke(white()).stroke_width(1.25);
    let shape = paint::path(ARROW_PATH)
        .look(ink)
        .attribute("stroke-linejoin", "round");
    let place = Look::new()
        .absolute()
        .top_neg_px()
        .left_neg_px()
        .w(px(16.0))
        .h(px(21.0));
    paint::vector_in(ARROW_BOX).look(place).shape(shape)
}

fn name_tag(name: &'static str, flip: Look) -> impl IntoElement {
    let tag = Look::new()
        .surface_raised()
        .absolute()
        .top(px(18.0))
        .left_3()
        .flex()
        .h_6()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .pl_0p5()
        .pr_2()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap();
    div()
        .look(cn([tag, flip]))
        .child(Avatar::new().seed(name).look(Look::new().size_5()))
        .child(name)
}

fn figure(value: f64) -> impl IntoElement {
    let text = value.round().to_string();
    div()
        .look(Look::new().min_w(px(20.0)).text_right())
        .child(text)
}

fn position_tag(x: f64, y: f64, flip: Look, is_shown: bool) -> impl IntoElement {
    let tag = Look::new()
        .surface_raised()
        .absolute()
        .top_2p5()
        .left_2p5()
        .flex()
        .h_5()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_size(px(11.0))
        .whitespace_nowrap()
        .tabular();
    let quiet = Look::new().text_color(theme().muted_foreground);
    div()
        .look(cn([tag, flip, shown_look(is_shown)]))
        .child(div().look(quiet.clone()).child("x"))
        .child(figure(x))
        .child(div().look(quiet.ml_1()).child("y"))
        .child(figure(y))
}

fn dot_look(is_shown: bool, has_label: bool) -> Look {
    let look = Look::new()
        .bg(theme().foreground)
        .absolute()
        .size_2p5()
        .translate(relative(-0.5), relative(-0.5))
        .rounded_full()
        .transition(Moves::OPACITY | Moves::MOVE, FADE_MS, Curve::OutStrong);
    if is_shown && has_label {
        return look.opacity(0.0).scale(2.6);
    }
    if is_shown {
        return look;
    }
    look.opacity(0.0)
}

fn label_look(is_shown: bool) -> Look {
    let look = Look::new()
        .bg(theme().foreground)
        .text_color(theme().background)
        .absolute()
        .flex()
        .h_7()
        .translate(relative(-0.5), relative(-0.5))
        .items_center()
        .rounded_full()
        .px_3()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .transition(Moves::OPACITY | Moves::MOVE, FADE_MS, Curve::OutStrong);
    if is_shown {
        return look;
    }
    look.opacity(0.0).scale(0.75)
}

/// A surface with a cursor of its own, which follows the pointer. The pointer of the system stays: GPUI
/// cannot hide it.
struct CursorArea {
    key: Key,
    handle: CursorAreaHandle,
    mode: CursorMode,
    name: &'static str,
    color: Hsla,
    look: Look,
    children: Vec<AnyElement>,
}

component!(CursorArea);

impl CursorArea {
    #[track_caller]
    fn new(handle: CursorAreaHandle, mode: CursorMode) -> Self {
        Self {
            key: Key::here(),
            handle,
            mode,
            name: "",
            color: theme().primary,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    fn color(mut self, color: Hsla) -> Self {
        self.color = color;
        self
    }

    fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for CursorArea {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CursorArea {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            handle,
            mode,
            name,
            color,
            look,
            children,
            ..
        } = self;

        let presence = handle.presence.get();
        let last_label = handle.last_label.get();
        let is_shown = presence.is_inside && !presence.is_native;
        let has_label = presence.label.is_some();
        let shows_arrow = is_shown && mode == CursorMode::Name;
        let shows_dot = is_shown && mode == CursorMode::Label;
        let shows_label = shows_dot && has_label;
        let shows_crosshair = is_shown && mode == CursorMode::Crosshair;

        let [x, y] = handle.follower.values(window);
        let left = px(hundredths_of(x) as f32);
        let top = px(hundredths_of(y) as f32);
        let room = handle.area.get().unwrap_or_default().size;
        let is_near_right = x > f64::from(room.width) - FLIP_ACROSS_PX;
        let is_near_bottom = y > f64::from(room.height) - FLIP_DOWN_PX;
        let name_flip = flipped_look(is_near_right, is_near_bottom, px(20.0), px(22.0));
        let position_flip = flipped_look(is_near_right, is_near_bottom, px(20.0), px(20.0));
        let line = Look::new().bg(theme().primary.opacity(0.45)).absolute();
        let column = line.clone().top_0().bottom_0().left(left).w_px();
        let row = line.left_0().right_0().top(top).h_px();
        let point_dot = Look::new()
            .bg(theme().primary)
            .absolute()
            .size_1p5()
            .translate(relative(-0.5), relative(-0.5))
            .rounded_full();
        let overlay = Look::new()
            .pointer_events_none()
            .absolute()
            .inset_0()
            .overflow_hidden()
            .rounded(theme().radius_xl);

        html::tag()
            .look(cn([Look::new().relative(), look]))
            .on_pointer_move(move |event: PointerEvent| handle.follow_pointer(&event))
            .on_pointer_leave(move |_| handle.leave_with_pointer())
            .child(handle.area.probe())
            .children(children)
            .child(
                div()
                    .look(overlay)
                    .data("aria-hidden", true)
                    .child(div().look(cn([column, shown_look(shows_crosshair)])))
                    .child(div().look(cn([row, shown_look(shows_crosshair)])))
                    .child(
                        div()
                            .look(Look::new().absolute().top(top).left(left))
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().absolute().top_0().left_0(),
                                        shown_look(shows_arrow),
                                    ]))
                                    .child(arrow(color))
                                    .child(name_tag(name, name_flip)),
                            )
                            .child(div().look(dot_look(shows_dot, has_label)))
                            .child(div().look(label_look(shows_label)).child(
                                Swap::new().swap_key(last_label).content(move || last_label),
                            ))
                            .child(div().look(cn([point_dot, shown_look(shows_crosshair)])))
                            .child(position_tag(x, y, position_flip, shows_crosshair)),
                    ),
            )
    }
}

#[derive(Clone, Copy, PartialEq)]
struct BoardTile {
    id: &'static str,
    name: &'static str,
    action: &'static str,
    picture: Option<&'static str>,
}

#[derive(Clone, Copy)]
struct Waypoint {
    across: f64,
    down: f64,
}

#[derive(Clone, Copy)]
enum DemoBeat {
    Mode(CursorMode),
    Glide(Waypoint),
    Leave,
}

const TILES: [BoardTile; 2] = [
    BoardTile {
        id: "moodboard",
        name: "Moodboard",
        action: "Select",
        picture: Some("/images/scenes/scene-06.svg"),
    },
    BoardTile {
        id: "brief",
        name: "Launch brief",
        action: "Select",
        picture: None,
    },
];

const ROUND_MODES: [CursorMode; 3] = [CursorMode::Name, CursorMode::Label, CursorMode::Crosshair];

const ENTRY: Waypoint = Waypoint {
    across: 0.12,
    down: 0.18,
};

const OVER_PICTURE: Waypoint = Waypoint {
    across: 0.28,
    down: 0.38,
};

const OVER_BRIEF: Waypoint = Waypoint {
    across: 0.73,
    down: 0.3,
};

const OVER_FIELD: Waypoint = Waypoint {
    across: 0.42,
    down: 0.87,
};

const ON_THE_WAY_OUT: Waypoint = Waypoint {
    across: 0.62,
    down: 0.62,
};

const STILL_AT: Waypoint = Waypoint {
    across: 0.66,
    down: 0.34,
};

fn round_of(mode: CursorMode) -> [(f64, DemoBeat); 7] {
    [
        (700.0, DemoBeat::Mode(mode)),
        (300.0, DemoBeat::Glide(ENTRY)),
        (900.0, DemoBeat::Glide(OVER_PICTURE)),
        (1300.0, DemoBeat::Glide(OVER_BRIEF)),
        (1300.0, DemoBeat::Glide(OVER_FIELD)),
        (1300.0, DemoBeat::Glide(ON_THE_WAY_OUT)),
        (1100.0, DemoBeat::Leave),
    ]
}

fn mode_value_of(mode: CursorMode) -> &'static str {
    if mode == CursorMode::Label {
        return "label";
    }
    if mode == CursorMode::Crosshair {
        return "crosshair";
    }
    "name"
}

fn mode_of(value: &str) -> CursorMode {
    if value == "label" {
        return CursorMode::Label;
    }
    if value == "crosshair" {
        return CursorMode::Crosshair;
    }
    CursorMode::Name
}

fn mode_segments() -> Vec<Segment> {
    vec![
        Segment::new("name", "Name"),
        Segment::new("label", "Label"),
        Segment::new("crosshair", "Crosshair"),
    ]
}

fn toggled_selection(current: Option<&'static str>, id: &'static str) -> Option<&'static str> {
    if current == Some(id) {
        return None;
    }
    Some(id)
}

fn tile_face(picture: Option<&'static str>) -> impl IntoElement {
    let face = Look::new()
        .aspect_ratio(4.0 / 3.0)
        .rounded(theme().radius_md);
    let Some(picture) = picture else {
        let plain = face
            .bg(theme().muted)
            .text_color(theme().muted_foreground)
            .flex()
            .items_center()
            .justify_center();
        return div()
            .look(plain)
            .child(FileTextIcon::new().look(Look::new().size_5()));
    };
    div().look(face.picture(picture).object_fit(ObjectFit::Cover))
}

fn tile_look(is_selected: bool) -> Look {
    let look = Look::new()
        .bg(theme().card)
        .relative()
        .flex()
        .min_w_0()
        .flex_col()
        .items_stretch()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .p_1p5()
        .text_left()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::MOVE | Moves::SHADOW, 150, Curve::OutStrong)
        .focus_visible(|look| {
            look.ring_offset(px(2.0), theme().background)
                .ring(px(2.0), theme().ring)
        })
        .active(|look| look.scale(0.97));
    if is_selected {
        return look.ring(px(1.5), theme().primary);
    }
    look.ring(theme().hairline, theme().border)
}

struct BoardTileButton {
    key: Key,
    tile: BoardTile,
    place: BoxProbe,
    is_selected: bool,
    on_toggle: Callback<()>,
}

component!(BoardTileButton);

impl BoardTileButton {
    #[track_caller]
    fn new(tile: BoardTile, place: BoxProbe) -> Self {
        Self {
            key: Key::here(),
            tile,
            place,
            is_selected: false,
            on_toggle: Callback::new(|()| {}),
        }
    }

    fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for BoardTileButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tile,
            place,
            is_selected,
            on_toggle,
            ..
        } = self;

        html::button()
            .look(tile_look(is_selected))
            .aria_pressed(is_selected)
            .on_click(move |_| on_toggle.call(()))
            .child(place.probe())
            .child(tile_face(tile.picture))
            .child(
                div()
                    .look(
                        Look::new()
                            .truncate()
                            .px_0p5()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(tile.name),
            )
    }
}

/// What the demonstration does, one mode after another.
fn demo_steps(mode: Signal<CursorMode>, area: CursorAreaHandle) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for round_mode in ROUND_MODES {
        for (after, beat) in round_of(round_mode) {
            let step = AutoplayStep::new(after, move || match beat {
                DemoBeat::Mode(next) => mode.set(next),
                DemoBeat::Glide(place) => area.glide_to(place),
                DemoBeat::Leave => area.leave(),
            });
            steps.push(step);
        }
    }
    steps
}

pub struct Effect03 {
    key: Key,
}

component!(Effect03);
ndekoui_gpui::default_new!(Effect03);

impl Effect03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Effect03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mode = use_signal(window, cx, || CursorMode::Name);
        let selected_id = use_signal(window, cx, || None::<&'static str>);
        let area = use_cursor_area(window, cx);
        let hover = use_hover(window, cx);
        let is_hovered = hover.is_hovered();
        let autoplay = use_autoplay(
            window,
            cx,
            demo_steps(mode, area),
            AutoplayOptions::new()
                .loop_after(900.0)
                .on_reset(move || area.leave())
                .enabled(!is_hovered),
        );
        let is_still = area.is_still;
        let is_demo_stopped = !autoplay.is_autoplaying() && !is_hovered;
        let leaves_demo_cursor = is_demo_stopped && !is_still;
        use_reactive_effect(window, cx, leaves_demo_cursor, move |leaves_demo_cursor| {
            if leaves_demo_cursor {
                area.leave();
            }
        });
        let has_room = area.area.get().is_some();
        let shows_still_cursor = is_still && has_room;
        use_reactive_effect(window, cx, shows_still_cursor, move |shows_still_cursor| {
            if shows_still_cursor {
                area.glide_to(STILL_AT);
            }
        });
        let current_mode = mode.get();
        let chosen = selected_id.get();
        let toggle = move |id: &'static str| {
            let current = selected_id.get();
            selected_id.set(toggled_selection(current, id));
        };

        let tiles = TILES.into_iter().zip(area.tiles).map(|(tile, place)| {
            BoardTileButton::new(tile, place)
                .key(tile.id)
                .is_selected(chosen == Some(tile.id))
                .on_toggle(move |()| toggle(tile.id))
        });
        let field = div()
            .look(Look::new().relative().col_span(2))
            .child(area.field.probe())
            .child(
                Input::new()
                    .aria_label("Comment on the board")
                    .placeholder("Leave a comment"),
            );
        let board = Look::new().grid().grid_cols(2).gap_2().p_2p5();
        let surface = Look::new()
            .bg(theme().foreground.opacity(0.04))
            .rounded(theme().radius_xl);

        div()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .w_full()
                    .max_w(rems(22.0))
                    .flex_col()
                    .items_center()
                    .gap_3(),
            )
            .child(
                html::tag()
                    .look(Look::new().w_full())
                    .on_pointer_enter(move |event| hover.starts(event))
                    .on_pointer_leave(move |_| hover.ends())
                    .child(
                        CursorArea::new(area, current_mode)
                            .name("Ines Duarte")
                            .color(series_color_of(SeriesSlot::Two))
                            .look(surface)
                            .child(div().look(board).children(tiles).child(field)),
                    ),
            )
            .child(
                Segments::new()
                    .value(mode_value_of(current_mode))
                    .segments(mode_segments())
                    .on_value_change(move |value: String| mode.set(mode_of(&value)))
                    .label("Cursor"),
            )
            .child(autoplay.probe())
    }
}
