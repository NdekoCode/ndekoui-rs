use gpui::{Bounds, KeyDownEvent, PathBuilder, Point, Size, canvas, fill, point, size};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::motion::{CubicBezier, Transition, use_moving_value};
use ndekoui_gpui::prelude::*;

use super::data::{PARKS, RIVER_BENDS, RIVER_START, STREETS};
use super::model::{City, Dock};

const MAP_WIDTH: f64 = 160.0;

const MAP_HEIGHT: f64 = 100.0;

const CAMERA_GLIDE: Transition = Transition::tween(0.3, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

fn map_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .absolute()
        .inset_0()
        .overflow_hidden()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn hand_of(is_dragging: bool) -> Look {
    if is_dragging {
        return Look::new().cursor_grabbing();
    }
    Look::new().cursor_grab()
}

/// Where a map unit falls on the screen, from the corner of the map.
#[derive(Clone, Copy)]
struct View {
    left: f64,
    top: f64,
    unit: f64,
}

impl View {
    /// The map covers its box, whatever the shape of the box.
    fn covering(area: Size<Pixels>, camera: (f64, f64, f64)) -> Self {
        let width = f64::from(area.width);
        let height = f64::from(area.height);
        let across = width / MAP_WIDTH;
        let down = height / MAP_HEIGHT;
        let scale = across.max(down);
        let (left, top, zoom) = camera;
        Self {
            left: (width - MAP_WIDTH * scale) / 2.0 + left * scale,
            top: (height - MAP_HEIGHT * scale) / 2.0 + top * scale,
            unit: scale * zoom,
        }
    }

    fn length(&self, units: f64) -> Pixels {
        let length = units * self.unit;
        px(length as f32)
    }

    fn place(&self, (x, y): (f64, f64)) -> Point<Pixels> {
        let left = self.left + x * self.unit;
        let top = self.top + y * self.unit;
        point(px(left as f32), px(top as f32))
    }
}

/// The camera on its way to where the city wants it. A drag moves it at once.
#[track_caller]
fn use_camera(window: &mut Window, cx: &mut App, city: &City) -> (f64, f64, f64) {
    let is_still = prefers_reduced_motion(cx) || city.is_dragging();
    let transition = match is_still {
        true => Transition::Instant,
        false => CAMERA_GLIDE,
    };
    let (left, top, zoom) = city.camera.view();
    let left = use_moving_value(window, cx, left, &transition, 0.0);
    let top = use_moving_value(window, cx, top, &transition, 0.0);
    let zoom = use_moving_value(window, cx, zoom, &transition, 0.0);
    (left, top, zoom)
}

/// Streets are solid, so that two of them make no darker spot where they cross.
fn street_color() -> Hsla {
    let theme = theme();
    let ground = theme.background.blend(theme.foreground.opacity(0.03));
    ground.blend(theme.foreground.opacity(0.08))
}

fn paint_line(path: PathBuilder, color: Hsla, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn paint_map(area: Bounds<Pixels>, camera: (f64, f64, f64), window: &mut Window) {
    let view = View::covering(area.size, camera);
    let at = |place| area.origin + view.place(place);
    for (x, y, width, height) in PARKS {
        let room = size(view.length(width), view.length(height));
        let park = fill(Bounds::new(at((x, y)), room), theme().success.opacity(0.15));
        window.paint_quad(park.corner_radii(view.length(3.0)));
    }
    let mut river = PathBuilder::stroke(view.length(7.0));
    river.move_to(at(RIVER_START));
    for [first, second, end] in RIVER_BENDS {
        river.cubic_bezier_to(at(end), at(first), at(second));
    }
    paint_line(river, theme().info.opacity(0.2), window);
    for [from, to] in STREETS {
        let mut street = PathBuilder::stroke(view.length(1.6));
        street.move_to(at(from));
        street.line_to(at(to));
        paint_line(street, street_color(), window);
    }
}

fn mark_look_of(dock: &Dock) -> Look {
    let look = Look::new().absolute().cursor_pointer();
    if dock.bikes == 0 {
        return look.text_color(theme().muted_foreground);
    }
    look.text_color(theme().primary)
}

/// A round box around the middle of the mark.
fn disc_look(view: &View, radius: f64) -> Look {
    let corner = view.length(-radius);
    Look::new()
        .absolute()
        .left(corner)
        .top(corner)
        .size(view.length(radius * 2.0))
        .rounded_full()
}

struct DockMark {
    key: Key,
    dock: Dock,
    city: Signal<City>,
    view: View,
}

component!(DockMark);

impl DockMark {
    #[track_caller]
    pub fn new(dock: Dock, city: Signal<City>, view: View) -> Self {
        Self {
            key: Key::here(),
            dock,
            city,
            view,
        }
    }
}

impl RenderOnce for DockMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            dock, city, view, ..
        } = self;

        let is_selected = city.read().selected == Some(dock.id);
        let place = view.place((dock.x, dock.y));
        let halo = disc_look(&view, 5.6).using(|look, vars| look.bg(vars.current().opacity(0.2)));
        let ring = disc_look(&view, 3.9)
            .bg(theme().card)
            .border(view.length(1.0))
            .using(|look, vars| look.border_color(vars.current()));
        let figure = Look::new()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .text_color(theme().foreground)
            .text_size(view.length(3.4))
            .line_height(view.length(3.4))
            .font_weight(FontWeight::SEMIBOLD)
            .tabular();
        html::tag()
            .look(mark_look_of(&dock).left(place.x).top(place.y))
            .on_pointer_down(move |_: PointerEvent| stop_propagation())
            .on_click(move |_| city.write().select(dock.id))
            .when(is_selected, |parent| parent.child(div().look(halo)))
            .child(
                div()
                    .look(ring)
                    .child(div().look(figure).child(dock.bikes.to_string())),
            )
    }
}

pub struct CityMap {
    key: Key,
    city: Signal<City>,
}

component!(CityMap);

#[allow(dead_code)]
impl CityMap {
    #[track_caller]
    pub fn new(city: Signal<City>) -> Self {
        Self {
            key: Key::here(),
            city,
        }
    }
}

impl RenderOnce for CityMap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { city, .. } = self;

        let camera = use_camera(window, cx, &city.read());
        let area = use_box(window, cx);
        let view = area.get().map(|area| View::covering(area.size, camera));
        let is_dragging = city.read().is_dragging();
        let docks = city.read().shown();
        let grab = {
            let city = city.clone();
            move |event: PointerEvent| {
                let place = event.client_coordinates();
                city.write().grab(place.x, place.y);
            }
        };
        let drag = {
            let city = city.clone();
            move |event: PointerEvent| {
                let is_dragging = city.peek().is_dragging();
                if !is_dragging {
                    return;
                }
                let place = event.client_coordinates();
                city.write().drag(place.x, place.y);
            }
        };
        let press = {
            let city = city.clone();
            move |event: KeyDownEvent| {
                let modifiers = event.keystroke.modifiers;
                let is_browser_zoom = modifiers.control || modifiers.platform;
                if is_browser_zoom {
                    return;
                }
                let key = html::key_of(&event).to_string();
                let is_used = city.write().press_key(&key);
                if is_used {
                    prevent_default();
                }
            }
        };
        html::tag()
            .look(cn([map_look(), hand_of(is_dragging)]))
            .tabindex(0)
            .aria_label("City map. Arrow keys move it, plus and minus zoom, zero shows everything.")
            .on_pointer_down(grab)
            .on_pointer_move(drag)
            .on_pointer_up({
                let city = city.clone();
                move |_| city.write().release()
            })
            .on_pointer_leave({
                let city = city.clone();
                move |_| city.write().release()
            })
            .on_key_down(press)
            .child(
                canvas(
                    |_, _, _| {},
                    move |area, (), window, _| paint_map(area, camera, window),
                )
                .absolute()
                .inset_0(),
            )
            .children(view.into_iter().flat_map(|view| {
                let marks = docks.iter();
                marks.map(move |dock| DockMark::new(*dock, city, view).key(("dock", dock.id)))
            }))
            .child(area.probe())
    }
}
