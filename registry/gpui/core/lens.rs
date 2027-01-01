use std::f64::consts::FRAC_PI_2;

use gpui::{
    Bounds, Hitbox, HitboxBehavior, KeyDownEvent, MouseDownEvent, MouseMoveEvent, Pixels, Point,
    Role, canvas, point,
};
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::motion::{CubicBezier, Transition, use_moving_value};
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LensPosition {
    pub x: f64,
    pub y: f64,
}

const RESTING_SCALE: f64 = 0.9;

const STEP: f64 = 12.0;

const LONG_STEP: f64 = 48.0;

const EASE: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const GLIDE: Transition = Transition::tween(0.16, EASE);

const FADE_IN: Transition = Transition::tween(0.18, EASE);

const FADE_OUT: Transition = Transition::tween(0.12, EASE);

/// GPUI clips to a box: the round glass is cut in strips, this many from its middle to its edge.
const STRIPS: usize = 12;

/// Wide enough to hide the steps of the strips.
const RIM: f32 = 5.0;

const HINT: &str = "Use the arrow keys to move the magnifier, and Escape to hide it";

fn direction_of(key: &str) -> Option<(f64, f64)> {
    match key {
        "left" => Some((-1.0, 0.0)),
        "right" => Some((1.0, 0.0)),
        "up" => Some((0.0, -1.0)),
        "down" => Some((0.0, 1.0)),
        _ => None,
    }
}

/// Where the magnifier is, and who keeps it open.
#[derive(Clone, Copy)]
struct Glass {
    place: Signal<Option<LensPosition>>,
    is_gliding: CopyValue<bool>,
    is_pointer_inside: Signal<bool>,
    is_keyboard_active: Signal<bool>,
}

impl Glass {
    fn follow(self, event_at: Point<Pixels>, area: Bounds<Pixels>) {
        let at = event_at - area.origin;
        self.is_gliding.set(false);
        self.place.set(Some(LensPosition {
            x: f64::from(at.x),
            y: f64::from(at.y),
        }));
    }

    fn set_pointer_inside(self, is_inside: bool) {
        let was_inside = *self.is_pointer_inside.peek();
        if is_inside != was_inside {
            self.is_pointer_inside.set(is_inside);
        }
    }

    fn move_by(self, direction: (f64, f64), step: f64, from: LensPosition, area: Bounds<Pixels>) {
        let width = f64::from(area.size.width);
        let height = f64::from(area.size.height);
        let x = from.x + direction.0 * step;
        let y = from.y + direction.1 * step;
        self.is_gliding.set(true);
        self.is_keyboard_active.set(true);
        self.place.set(Some(LensPosition {
            x: x.clamp(0.0, width),
            y: y.clamp(0.0, height),
        }));
    }

    fn listen(self, area: Bounds<Pixels>, hitbox: Hitbox, window: &mut Window) {
        let pressed_box = hitbox.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
            if !phase.capture() {
                return;
            }
            let is_over = hitbox.is_hovered(window);
            self.set_pointer_inside(is_over);
            if is_over {
                self.follow(event.position, area);
            }
        });
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
            let is_over = pressed_box.is_hovered(window);
            if phase.capture() && is_over {
                self.follow(event.position, area);
                self.set_pointer_inside(true);
            }
        });
    }
}

/// The boxes that make a disc together, from the middle of each side to the other.
fn strips_of(center: Point<Pixels>, radius: f64) -> Vec<Bounds<Pixels>> {
    let mut strips = Vec::new();
    let step = FRAC_PI_2 / STRIPS as f64;
    for index in 0..STRIPS {
        let from = index as f64 * step;
        let to = from + step;
        let near = px((radius * from.sin()) as f32);
        let far = px((radius * to.sin()) as f32);
        let half_width = px((radius * to.cos()) as f32);
        let left = center.x - half_width;
        let right = center.x + half_width;
        let above =
            Bounds::from_corners(point(left, center.y - far), point(right, center.y - near));
        let below =
            Bounds::from_corners(point(left, center.y + near), point(right, center.y + far));
        strips.push(above);
        strips.push(below);
    }
    strips
}

struct Zoomed {
    content: Callback<(), AnyElement>,
    area: Bounds<Pixels>,
    center: Point<Pixels>,
    zoom: f32,
}

impl Zoomed {
    /// The enlarged content, seen through one box.
    fn through(&self, strip: Bounds<Pixels>) -> impl IntoElement + use<> {
        let size = self.area.size;
        let look = Look::new()
            .absolute()
            .left(-strip.left())
            .top(-strip.top())
            .w(size.width)
            .h(size.height)
            .origin(self.center.x / size.width, self.center.y / size.height)
            .scale(self.zoom);
        div()
            .absolute()
            .left(strip.left())
            .top(strip.top())
            .w(strip.size.width)
            .h(strip.size.height)
            .overflow_hidden()
            .child(div().look(look).child(self.content.call(())))
    }
}

fn ring_look(center: Point<Pixels>, radius: f64) -> Look {
    let radius = px(radius as f32);
    let shade = BoxShadow::new(px(0.0), px(8.0), black().opacity(0.3))
        .blur_radius(px(24.0))
        .spread_radius(px(-6.0));
    Look::new()
        .absolute()
        .left(center.x - radius)
        .top(center.y - radius)
        .size(radius * 2.0)
        .rounded_full()
        .border(px(RIM))
        .border_color(theme().card)
        .hairline_ring()
        .ring_color(theme().border)
        .shadow_css(&[shade])
}

/// The content is drawn several times: once on the page, and once in each strip of the glass.
pub struct Lens {
    key: Key,
    content: Option<Callback<(), AnyElement>>,
    zoom: f64,
    size: f64,
    default_position: Option<LensPosition>,
    always_visible: bool,
    label: SharedString,
    look: Look,
}

component!(Lens);
ndekoui_gpui::default_new!(Lens);

impl Lens {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            content: None,
            zoom: 2.0,
            size: 160.0,
            default_position: None,
            always_visible: false,
            label: SharedString::from("Magnifier"),
            look: Look::new(),
        }
    }

    pub fn content<E: IntoElement>(mut self, content: impl Fn() -> E + 'static) -> Self {
        let content = Callback::new(move |()| content().into_any_element());
        self.content = Some(content);
        self
    }

    pub fn zoom(mut self, zoom: f64) -> Self {
        self.zoom = zoom;
        self
    }

    pub fn size(mut self, size: f64) -> Self {
        self.size = size;
        self
    }

    pub fn default_position(mut self, default_position: LensPosition) -> Self {
        self.default_position = Some(default_position);
        self
    }

    pub fn always_visible(mut self, always_visible: bool) -> Self {
        self.always_visible = always_visible;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

fn root_look() -> Look {
    let ring = theme().ring;
    Look::new()
        .relative()
        .cursor(CursorStyle::Crosshair)
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .focus_visible(move |look| look.outline(px(2.0), ring).outline_offset(px(2.0)))
}

/// Shows the magnifier when the keyboard reaches it, and hides it when the focus goes away.
fn follow_focus(glass: Glass, was_focused: CopyValue<bool>, is_focused: bool) {
    let had_focus = was_focused.get();
    was_focused.set(is_focused);
    if had_focus != is_focused {
        glass.is_keyboard_active.set(is_focused);
    }
}

impl RenderOnce for Lens {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = use_prefers_reduced_motion(cx);
        let focus = use_focus_handle(window, cx);
        let root = use_box(window, cx);
        let default_position = self.default_position;
        let glass = Glass {
            place: use_signal(window, cx, || default_position),
            is_gliding: use_hook(window, cx, || CopyValue::new(false)),
            is_pointer_inside: use_signal(window, cx, || false),
            is_keyboard_active: use_signal(window, cx, || false),
        };
        let was_focused = use_hook(window, cx, || CopyValue::new(false));
        let is_focused = focus.is_focused(window) && window.last_input_was_keyboard();
        follow_focus(glass, was_focused, is_focused);

        let area = root.get().unwrap_or_default();
        let middle = area.size.center();
        let middle = LensPosition {
            x: f64::from(middle.x),
            y: f64::from(middle.y),
        };
        let place = glass.place.get().unwrap_or(middle);
        let is_held = glass.is_pointer_inside.get() || glass.is_keyboard_active.get();
        let is_shown = is_held || self.always_visible;

        let mut glide = Transition::Instant;
        if glass.is_gliding.get() && !is_still {
            glide = GLIDE;
        }
        let mut fade = FADE_OUT;
        let mut target_openness = 0.0;
        if is_shown {
            fade = FADE_IN;
            target_openness = 1.0;
        }
        let mut target_scale = RESTING_SCALE;
        if is_shown || is_still {
            target_scale = 1.0;
        }
        let x = use_moving_value(window, cx, place.x, &glide, 0.0);
        let y = use_moving_value(window, cx, place.y, &glide, 0.0);
        let scale = use_moving_value(window, cx, target_scale, &fade, 0.0);
        let openness = use_moving_value(window, cx, target_openness, &fade, 0.0);

        let center = point(px(x as f32), px(y as f32));
        let radius = self.size / 2.0 * scale;
        let content = self
            .content
            .unwrap_or_else(|| Callback::new(|()| div().into_any_element()));
        let watcher = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, _| glass.listen(bounds, hitbox, window),
        );
        let press = move |event: &KeyDownEvent, _: &mut Window, cx: &mut App| {
            let key = event.keystroke.key.as_str();
            if key == "escape" {
                glass.is_keyboard_active.set(false);
                return;
            }
            let Some(direction) = direction_of(key) else {
                return;
            };
            cx.stop_propagation();
            let mut step = STEP;
            if event.keystroke.modifiers.shift {
                step = LONG_STEP;
            }
            glass.move_by(direction, step, LensPosition { x, y }, area);
        };
        let page = content.call(());
        let is_drawn = openness > 0.0 && root.get().is_some();
        div()
            .id("lens")
            .role(Role::Group)
            .aria_label(self.label)
            .aria_description(HINT)
            .track_focus(&focus.tab_stop(true))
            .on_key_down(press)
            .look(cn([root_look(), self.look]))
            .child(page)
            .child(root.probe())
            .when(is_drawn, |lens| {
                let zoomed = Zoomed {
                    content,
                    area,
                    center,
                    zoom: self.zoom as f32,
                };
                let strips = strips_of(center, radius);
                let strips = strips.into_iter().map(|strip| zoomed.through(strip));
                let strips: Vec<_> = strips.collect();
                let glass = div()
                    .absolute()
                    .inset_0()
                    .opacity(openness as f32)
                    .children(strips)
                    .child(div().look(ring_look(center, radius)));
                lens.child(glass)
            })
            .child(watcher.absolute().inset_0())
    }
}
