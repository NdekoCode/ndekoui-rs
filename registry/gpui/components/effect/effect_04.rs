use std::f64::consts::PI;

use gpui::{Bounds, MouseMoveEvent, PathBuilder, Point, canvas, point};
use ndekoui_gpui::aria_interactions::use_focus_ring;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};

use super::parts::use_hover::use_hover;

const PILL: &str = "pill";

/// The light sets off when the pointer comes this close to the pill.
const REACH_PX: f64 = 120.0;

/// It can set off again once the pointer has been this far.
const REARM_PX: f64 = 160.0;

const SHORTEST_LAP_MS: f64 = 900.0;

const LONGEST_LAP_MS: f64 = 1400.0;

const LAP_MS_PER_PX: f64 = 1.9;

const LAP_CURVE: Curve = Curve::Bezier(0.45, 0.0, 0.2, 1.0);

const FADE_IN_SHARE: f64 = 0.08;

const FADE_OUT_SHARE: f64 = 0.2;

const LIGHT_RADIUS: f64 = 24.0;

const BORDER_PX: f64 = 1.5;

/// The length of the pieces of the border that the light falls on.
const PIECE_PX: f64 = 2.0;

/// The edge of a pill, walked clockwise from the left end of its top side.
#[derive(Clone, Copy)]
struct Stadium {
    width: f64,
    height: f64,
    radius: f64,
    straight: f64,
}

fn point_on_cap(centre_x: f64, radius: f64, reach: f64, angle: f64) -> Point<f64> {
    point(centre_x + angle.cos() * reach, radius + angle.sin() * reach)
}

impl Stadium {
    fn new(width: f64, height: f64) -> Self {
        let short_side = width.min(height);
        Self {
            width,
            height,
            radius: short_side / 2.0,
            straight: (width - short_side).max(0.0),
        }
    }

    fn cap_length(&self) -> f64 {
        PI * self.radius
    }

    fn perimeter(&self) -> f64 {
        2.0 * self.straight + 2.0 * self.cap_length()
    }

    /// The place at `distance` along the edge, `inset` pixels inside it.
    fn at(&self, distance: f64, inset: f64) -> Point<f64> {
        let radius = self.radius;
        let reach = radius - inset;
        let mut left = distance.rem_euclid(self.perimeter());
        if left <= self.straight {
            return point(radius + left, inset);
        }
        left -= self.straight;
        if left <= self.cap_length() {
            let angle = left / radius - PI / 2.0;
            return point_on_cap(self.width - radius, radius, reach, angle);
        }
        left -= self.cap_length();
        if left <= self.straight {
            return point(self.width - radius - left, self.height - inset);
        }
        left -= self.straight;
        point_on_cap(radius, radius, reach, left / radius + PI / 2.0)
    }

    /// How far along the edge the point nearest to `from` is.
    fn distance_nearest(&self, from: Point<f64>) -> f64 {
        let radius = self.radius;
        let is_past_left_end = from.x < radius;
        let is_past_right_end = from.x > self.width - radius;
        if is_past_right_end {
            let angle = (from.y - radius).atan2(from.x - (self.width - radius));
            return self.straight + (angle + PI / 2.0) * radius;
        }
        if is_past_left_end {
            let mut angle = (from.y - radius).atan2(from.x - radius);
            if angle < 0.0 {
                angle += 2.0 * PI;
            }
            let before = 2.0 * self.straight + self.cap_length();
            return before + (angle - PI / 2.0) * radius;
        }
        let is_above = from.y < radius;
        if is_above {
            return from.x - radius;
        }
        self.straight + self.cap_length() + (self.width - radius - from.x)
    }
}

fn fade_at(share: f64) -> f64 {
    if share < FADE_IN_SHARE {
        return share / FADE_IN_SHARE;
    }
    if share > 1.0 - FADE_OUT_SHARE {
        return (1.0 - share) / FADE_OUT_SHARE;
    }
    1.0
}

/// One turn of the light around the pill.
#[derive(Clone, Copy)]
struct Lap {
    start: f64,
    started_at: f64,
    ms: f64,
}

/// What the pill remembers of its light.
#[derive(Clone, Copy)]
struct PillLight {
    lap: CopyValue<Option<Lap>>,
    place: CopyValue<Option<Bounds<Pixels>>>,
    is_armed: CopyValue<bool>,
    told: Signal<u32>,
    is_still: bool,
}

fn gap_to(bounds: Bounds<Pixels>, position: Point<Pixels>) -> f64 {
    let before = bounds.origin - position;
    let after = position - bounds.bottom_right();
    let across = f64::from(before.x.max(after.x)).max(0.0);
    let down = f64::from(before.y.max(after.y)).max(0.0);
    across.hypot(down)
}

fn stadium_of(bounds: Bounds<Pixels>) -> Stadium {
    let width = f64::from(bounds.size.width);
    let height = f64::from(bounds.size.height);
    Stadium::new(width, height)
}

impl PillLight {
    /// Sets the light off from the point of the edge nearest to `from`, in shares of the pill.
    fn reach(self, across: f64, down: f64) {
        let Some(bounds) = self.place.get() else {
            return;
        };
        if self.is_still {
            return;
        }
        let stadium = stadium_of(bounds);
        let from = point(across * stadium.width, down * stadium.height);
        let by_length = stadium.perimeter() * LAP_MS_PER_PX;
        self.lap.set(Some(Lap {
            start: stadium.distance_nearest(from),
            started_at: now_ms(),
            ms: by_length.clamp(SHORTEST_LAP_MS, LONGEST_LAP_MS),
        }));
        self.told.with_mut(|told| *told = told.wrapping_add(1));
    }

    fn watch(self, bounds: Bounds<Pixels>, position: Point<Pixels>) {
        let gap = gap_to(bounds, position);
        if gap > REARM_PX {
            self.is_armed.set(true);
            return;
        }
        let is_too_far = gap > REACH_PX;
        let is_spent = !self.is_armed.get();
        if is_too_far || is_spent {
            return;
        }
        self.is_armed.set(false);
        let from = position - bounds.origin;
        let across = from.x / bounds.size.width;
        let down = from.y / bounds.size.height;
        self.reach(f64::from(across), f64::from(down));
    }

    fn listen(self, bounds: Bounds<Pixels>, window: &mut Window) {
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, _| {
            if phase.capture() {
                self.watch(bounds, event.position);
            }
        });
    }

    /// Lights the pieces of the border around the place that the light has reached.
    fn paint(self, bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
        let Some(lap) = self.lap.get() else {
            return;
        };
        let progress = (now_ms() - lap.started_at) / lap.ms;
        let is_over = progress >= 1.0;
        if is_over || self.is_still {
            self.lap.set(None);
            return;
        }
        window.request_animation_frame();
        let share = f64::from(LAP_CURVE.ease(progress as f32));
        let stadium = stadium_of(bounds);
        let middle = lap.start + stadium.perimeter() * share;
        let light = stadium.at(middle, 0.0);
        let strength = fade_at(share);
        let on_window =
            |place: Point<f64>| bounds.origin + point(px(place.x as f32), px(place.y as f32));
        let reach = LIGHT_RADIUS * PI / 2.0;
        let count = (reach * 2.0 / PIECE_PX).ceil() as usize;
        for index in 0..count {
            let from = middle - reach + index as f64 * PIECE_PX;
            let place = stadium.at(from + PIECE_PX / 2.0, BORDER_PX / 2.0);
            let distance = (place.x - light.x).hypot(place.y - light.y);
            let nearness = 1.0 - distance / LIGHT_RADIUS;
            if nearness <= 0.0 {
                continue;
            }
            let mut piece = PathBuilder::stroke(px(BORDER_PX as f32));
            piece.move_to(on_window(stadium.at(from, BORDER_PX / 2.0)));
            piece.line_to(on_window(stadium.at(from + PIECE_PX, BORDER_PX / 2.0)));
            if let Ok(piece) = piece.build() {
                window.paint_path(piece, color.opacity((nearness * strength) as f32));
            }
        }
    }
}

#[track_caller]
fn use_pill_light(window: &mut Window, cx: &mut App) -> PillLight {
    PillLight {
        lap: use_hook(window, cx, || CopyValue::new(None)),
        place: use_hook(window, cx, || CopyValue::new(None)),
        is_armed: use_hook(window, cx, || CopyValue::new(true)),
        told: use_signal(window, cx, || 0),
        is_still: prefers_reduced_motion(cx),
    }
}

fn pill_look() -> Look {
    let ink = theme().foreground;
    let mut paper = theme().card;
    let mut hovered = ink.opacity(0.02);
    if theme().is_dark {
        paper = ink.opacity(0.04);
        hovered = ink.opacity(0.06);
    }
    Look::new()
        .bg(paper)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .h_8()
        .max_w_full()
        .items_center()
        .gap_2()
        .rounded_full()
        .pl_3()
        .pr_1()
        .text_size(px(13.0))
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| look.bg(hovered))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn arrow_look(is_nudged: bool) -> Look {
    let nudged = |look: Look| look.translate_x(px(2.0));
    let look = Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .group_hover(PILL, nudged)
        .group_focus_visible(PILL, nudged);
    if is_nudged {
        return nudged(look);
    }
    look
}

struct AnnouncementPill {
    key: Key,
    light: PillLight,
    href: &'static str,
    text: &'static str,
    action: &'static str,
    is_nudged: bool,
}

component!(AnnouncementPill);

impl AnnouncementPill {
    #[track_caller]
    fn new(light: PillLight) -> Self {
        Self {
            key: Key::here(),
            light,
            href: "",
            text: "",
            action: "",
            is_nudged: false,
        }
    }

    fn href(mut self, href: &'static str) -> Self {
        self.href = href;
        self
    }

    fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }

    fn action(mut self, action: &'static str) -> Self {
        self.action = action;
        self
    }

    fn is_nudged(mut self, is_nudged: bool) -> Self {
        self.is_nudged = is_nudged;
        self
    }
}

impl RenderOnce for AnnouncementPill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            light,
            href,
            text,
            action,
            is_nudged,
            ..
        } = self;

        let ring = use_focus_ring(window, cx);
        let color = theme().primary;
        let border = canvas(
            move |bounds, _, _| light.place.set(Some(bounds)),
            move |bounds, (), window, _| {
                if !light.is_still {
                    light.listen(bounds, window);
                }
                light.paint(bounds, color, window);
            },
        );
        html::anchor()
            .href(href)
            .group(PILL)
            .look(pill_look())
            .on_focus(move |()| {
                ring.focus();
                if ring.is_focus_visible() {
                    light.reach(0.0, 0.5);
                }
            })
            .on_blur(move |()| ring.blur())
            .child(div().look(Look::new().min_w_0().truncate()).child(text))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .flex()
                            .h_6()
                            .flex_shrink_0()
                            .items_center()
                            .gap_1()
                            .rounded_full()
                            .pl_2p5()
                            .pr_2()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(action)
                    .child(ArrowRightIcon::new().look(arrow_look(is_nudged))),
            )
            .child(border.absolute().inset_0().size_full())
    }
}

pub struct Effect04 {
    key: Key,
}

component!(Effect04);
ndekoui_gpui::default_new!(Effect04);

impl Effect04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Effect04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let light = use_pill_light(window, cx);
        let is_nudged = use_signal(window, cx, || false);
        let hover = use_hover(window, cx);
        let is_hovered = hover.is_hovered();
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(1200.0, move || light.reach(0.14, 2.4)),
                AutoplayStep::new(1000.0, move || is_nudged.set(true)),
                AutoplayStep::new(1600.0, move || is_nudged.set(false)),
            ],
            AutoplayOptions::new()
                .loop_after(2200.0)
                .on_reset(move || is_nudged.set(false))
                .enabled(!is_hovered),
        );
        let is_demo_stopped = !autoplay.is_autoplaying() && !is_hovered;
        let shows_nudge = is_nudged.get() && !is_demo_stopped;

        html::tag()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .w_full()
                    .max_w(rems(22.0))
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .text_center(),
            )
            .on_pointer_enter(move |event| hover.starts(event))
            .on_pointer_leave(move |_| hover.ends())
            .child(
                AnnouncementPill::new(light)
                    .href("#")
                    .text("Shared inboxes are here")
                    .action("Read the post")
                    .is_nudged(shows_nudge),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_xl()
                            .line_height(relative(1.25))
                            .font_weight(FontWeight::SEMIBOLD)
                            .balance(),
                    )
                    .child("Answer every customer from one inbox"),
            )
            .child(autoplay.probe())
    }
}
