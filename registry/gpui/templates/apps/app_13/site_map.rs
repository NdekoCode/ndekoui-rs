use gpui::{Bounds, Pixels, Role};
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use super::data::{PLACES, Place, ROADS};
use super::model::{Fleet, Mark, Status};
use super::route::Point;

const MAP_WIDTH: f64 = 160.0;

const MAP_HEIGHT: f64 = 100.0;

const MARK_RADIUS: f64 = 4.0;

const MARK_STROKE: f64 = 1.2;

const HALO_RADIUS: f64 = 6.4;

/// The whole map, as large as its box lets it be and in the middle of it.
#[derive(Clone, Copy)]
struct View {
    left: f64,
    top: f64,
    unit: f64,
}

impl View {
    fn within(bounds: Bounds<Pixels>) -> Self {
        let width = f64::from(bounds.size.width);
        let height = f64::from(bounds.size.height);
        let across = width / MAP_WIDTH;
        let down = height / MAP_HEIGHT;
        let unit = across.min(down);
        let spare_width = width - MAP_WIDTH * unit;
        let spare_height = height - MAP_HEIGHT * unit;
        Self {
            left: spare_width / 2.0,
            top: spare_height / 2.0,
            unit,
        }
    }

    fn length(self, units: f64) -> Pixels {
        let length = units * self.unit;
        px(length as f32)
    }

    fn look(self) -> Look {
        Look::new()
            .absolute()
            .left(px(self.left as f32))
            .top(px(self.top as f32))
            .w(self.length(MAP_WIDTH))
            .h(self.length(MAP_HEIGHT))
    }
}

fn mark_tone_of(status: Status) -> Hsla {
    match status {
        Status::Working => theme().primary_ink,
        Status::Idle => theme().foreground,
        Status::Returning | Status::Charging => theme().muted_foreground,
        Status::Held => theme().warning_foreground,
        Status::Blocked => theme().destructive_ink,
    }
}

/// A place of the map, as shares of it.
fn place_look_of(place: Point) -> Look {
    let left = place.x / MAP_WIDTH;
    let top = place.y / MAP_HEIGHT;
    Look::new()
        .absolute()
        .left(relative(left as f32))
        .top(relative(top as f32))
}

/// A disc around the middle of its mark.
fn disc_look(view: View, radius: f64) -> Look {
    let corner = view.length(-radius);
    Look::new()
        .absolute()
        .left(corner)
        .top(corner)
        .size(view.length(radius * 2.0))
        .rounded_full()
}

fn building_of(place: &Place) -> paint::Shape {
    let shape = paint::rect(
        place.corner.x as f32,
        place.corner.y as f32,
        place.width as f32,
        place.height as f32,
        2.0,
    );
    let look = Look::new()
        .fill(theme().card)
        .stroke(theme().border)
        .stroke_width(px(0.4));
    shape.look(look)
}

fn line_look(color: Hsla, width: f32) -> Look {
    Look::new()
        .fill_none()
        .stroke(color)
        .stroke_width(px(width))
}

fn building_name(view: View, place: &Place) -> impl IntoElement {
    let across = place.width / MAP_WIDTH;
    let down = place.height / MAP_HEIGHT;
    let narrow = view.length(4.8);
    let wide = view.length(4.2);
    div()
        .look(
            place_look_of(place.corner)
                .w(relative(across as f32))
                .h(relative(down as f32))
                .flex()
                .items_center()
                .justify_center()
                .whitespace_nowrap()
                .text_color(theme().muted_foreground)
                .font_weight(FontWeight::MEDIUM)
                .text_size(narrow)
                .line_height(relative(1.0))
                .at_container(px(1024.0), move |look| look.text_size(wide)),
        )
        .child(place.name)
}

fn drawing() -> paint::Vector {
    let look = Look::new()
        .absolute()
        .inset_0()
        .size_full()
        .pointer_events_none();
    paint::vector(MAP_WIDTH as f32, MAP_HEIGHT as f32)
        .look(look)
        .data("aria-hidden", true)
}

struct VehicleMark {
    key: Key,
    mark: Mark,
    view: View,
    fleet: Signal<Fleet>,
}

component!(VehicleMark);

impl VehicleMark {
    #[track_caller]
    pub fn new(mark: Mark, view: View, fleet: Signal<Fleet>) -> Self {
        Self {
            key: Key::here(),
            mark,
            view,
            fleet,
        }
    }
}

impl RenderOnce for VehicleMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            mark, view, fleet, ..
        } = self;

        let id = mark.id;
        let tone = mark_tone_of(mark.status);
        let ring = disc_look(view, MARK_RADIUS + MARK_STROKE / 2.0)
            .bg(theme().card)
            .border(view.length(MARK_STROKE))
            .border_color(tone)
            .flex()
            .items_center()
            .justify_center()
            .text_color(theme().foreground)
            .text_size(view.length(4.0))
            .line_height(relative(1.0))
            .font_weight(FontWeight::SEMIBOLD)
            .tabular();
        let look = place_look_of(mark.place)
            .size_0()
            .transition(Moves::SIZE, 500, Curve::Linear)
            .motion_reduce(|look| look.no_transition());
        div()
            .look(look)
            .when(mark.is_selected, |parent| {
                let halo = disc_look(view, HALO_RADIUS).bg(tone.opacity(0.2));
                parent.child(div().look(halo))
            })
            .child(
                html::tag()
                    .look(ring.cursor_pointer())
                    .on_click(move |_| fleet.write().selected = Some(id))
                    .child(id.to_string()),
            )
    }
}

pub struct SiteMap {
    key: Key,
    fleet: Signal<Fleet>,
}

component!(SiteMap);

#[allow(dead_code)]
impl SiteMap {
    #[track_caller]
    pub fn new(fleet: Signal<Fleet>) -> Self {
        Self {
            key: Key::here(),
            fleet,
        }
    }
}

impl RenderOnce for SiteMap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { fleet, .. } = self;

        let frame = use_box(window, cx);
        let view = frame.get().map(View::within);
        let marks = fleet.read().marks();
        let line = fleet.read().selected_line();
        let roads = paint::path(ROADS)
            .look(line_look(theme().foreground.opacity(0.08), 7.0))
            .attribute("stroke-linecap", "round");
        let way = paint::path(&line)
            .look(line_look(theme().primary, MARK_STROKE as f32))
            .attribute("stroke-linecap", "round")
            .attribute("stroke-linejoin", "round");
        let ground = PLACES.iter().fold(drawing().shape(roads), |ground, place| {
            ground.shape(building_of(place))
        });
        div()
            .look(Look::new().relative().size_full().select_none())
            .role(Role::Image)
            .aria_label("Site map with every vehicle, the list holds the same information")
            .child(frame.probe())
            .children(view.map(|view| {
                div()
                    .look(view.look())
                    .child(ground)
                    .children(PLACES.iter().map(|place| building_name(view, place)))
                    .when(!line.is_empty(), |parent| {
                        parent.child(drawing().shape(way))
                    })
                    .children(marks.into_iter().map(|mark| {
                        let key = mark.id.to_string();
                        VehicleMark::new(mark, view, fleet).key(key)
                    }))
            }))
    }
}
