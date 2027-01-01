use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::{ArrowLeftRightIcon, Trash2Icon};
use ndekoui_gpui::motion::{MeasuredSize, use_measured_size};
use ndekoui_gpui::paint::RadialGradient;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::color_picker::{Color, ColorPicker};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;

use super::parts::surface::card_look;

const MOST_STOPS: usize = 6;

const FEWEST_STOPS: usize = 2;

fn track_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .relative()
        .h_7()
        .cursor_copy()
        .rounded(theme().radius_md)
}

fn handle_look() -> Look {
    Look::new()
        .absolute()
        .top_1_2()
        .size_5()
        .translate(relative(-0.5), relative(-0.5))
        .cursor_grab()
        .rounded_full()
        .border_2()
        .border_color(white())
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(0.0), black().opacity(0.3)).spread_radius(px(1.0)),
            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.3)).blur_radius(px(3.0)),
        ])
        .transition(Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.6)))
        .active(|look| look.scale(1.1).cursor_grabbing())
        .when_data("active", |look| look.scale(1.25))
        .motion_reduce(|look| look.no_transition())
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stop {
    id: u32,
    at: f64,
    color: Color,
}

fn stop_of(id: u32, at: f64, color: Color) -> Stop {
    Stop { id, at, color }
}

fn first_stops() -> Vec<Stop> {
    vec![
        stop_of(1, 0.0, Color::from_rgb(12, 74, 110)),
        stop_of(2, 55.0, Color::from_rgb(217, 119, 6)),
        stop_of(3, 100.0, Color::from_rgb(254, 215, 170)),
    ]
}

fn ordered(stops: &[Stop]) -> Vec<Stop> {
    let mut stops = stops.to_vec();
    stops.sort_by(|first, second| first.at.total_cmp(&second.at));
    stops
}

fn stop_list_of(stops: &[Stop]) -> String {
    let stops = ordered(stops);
    let texts: Vec<String> = stops
        .iter()
        .map(|stop| {
            let css = stop.color.css();
            let at = stop.at.round();
            format!("{css} {at}%")
        })
        .collect();
    texts.join(", ")
}

fn gradient_of(kind: &str, angle: f64, stops: &[Stop]) -> String {
    let list = stop_list_of(stops);
    if kind == "radial" {
        return format!("radial-gradient(circle at center, {list})");
    }
    let angle = angle.round();
    format!("linear-gradient({angle}deg, {list})")
}

fn painted_stops_of(stops: &[Stop]) -> Vec<(Hsla, f32)> {
    let stops = ordered(stops);
    let painted = stops.iter().map(|stop| {
        let color = css_color(&stop.color.css());
        let place = stop.at / 100.0;
        (color, place as f32)
    });
    painted.collect()
}

/// `radial-gradient(circle at center, ..)`: the circle reaches the corners of the box.
fn circle_of(size: Option<MeasuredSize>, stops: Vec<(Hsla, f32)>) -> RadialGradient {
    let mut circle = RadialGradient::new(stops);
    if let Some(size) = size {
        let reach = size.width.hypot(size.height) / 2.0;
        let across = reach / size.width.max(1.0);
        let down = reach / size.height.max(1.0);
        circle.radius = (across as f32, down as f32);
    }
    circle
}

fn preview_look_of(kind: &str, angle: f64, stops: &[Stop], size: Option<MeasuredSize>) -> Look {
    let painted = painted_stops_of(stops);
    if kind == "radial" {
        return Look::new().radial(circle_of(size, painted));
    }
    Look::new().gradient(angle.round() as f32, &painted)
}

fn mixed(first: Color, second: Color, share: f64) -> Color {
    let from = first.rgb();
    let to = second.rgb();
    let channel = |index: usize| {
        let start = f64::from(from[index]);
        let end = f64::from(to[index]);
        (start + (end - start) * share).round() as u8
    };
    Color::from_rgb(channel(0), channel(1), channel(2))
}

fn color_at(stops: &[Stop], at: f64) -> Color {
    let stops = ordered(stops);
    let before = stops.iter().rev().find(|stop| stop.at <= at);
    let after = stops.iter().find(|stop| stop.at >= at);
    match (before, after) {
        (Some(before), Some(after)) => {
            let gap = (after.at - before.at).max(0.01);
            mixed(before.color, after.color, (at - before.at) / gap)
        }
        (Some(only), None) | (None, Some(only)) => only.color,
        (None, None) => Color::from_rgb(0, 0, 0),
    }
}

fn move_stop(stops: &mut [Stop], id: u32, at: f64) {
    let found = stops.iter_mut().find(|stop| stop.id == id);
    if let Some(stop) = found {
        stop.at = at.clamp(0.0, 100.0);
    }
}

fn paint_stop(stops: &mut [Stop], id: u32, color: Color) {
    let found = stops.iter_mut().find(|stop| stop.id == id);
    if let Some(stop) = found {
        stop.color = color;
    }
}

fn reverse(stops: &mut [Stop]) {
    for stop in stops {
        stop.at = 100.0 - stop.at;
    }
}

fn add_stop(stops: &mut Vec<Stop>, at: f64) -> Option<u32> {
    if stops.len() >= MOST_STOPS {
        return None;
    }
    let highest = stops.iter().map(|stop| stop.id).max();
    let id = highest.unwrap_or(0) + 1;
    let color = color_at(stops, at);
    stops.push(stop_of(id, at, color));
    Some(id)
}

fn remove_stop(stops: &mut Vec<Stop>, id: u32) -> Option<u32> {
    if stops.len() <= FEWEST_STOPS {
        return None;
    }
    stops.retain(|stop| stop.id != id);
    ordered(stops).first().map(|stop| stop.id)
}

fn step_of(key: &str) -> Option<f64> {
    match key {
        "ArrowLeft" | "ArrowDown" => Some(-1.0),
        "ArrowRight" | "ArrowUp" => Some(1.0),
        "PageDown" => Some(-10.0),
        "PageUp" => Some(10.0),
        _ => None,
    }
}

fn handle_style_of(stop: Stop) -> Look {
    let at = stop.at;
    let color = stop.color.css();
    Look::new()
        .left(relative(at as f32 / 100.0))
        .bg(css_color(&color))
}

fn kind_segments() -> Vec<Segment> {
    vec![
        Segment::new("linear", "Linear"),
        Segment::new("radial", "Radial"),
    ]
}

pub struct ColorPicker04 {
    key: Key,
}

component!(ColorPicker04);
ndekoui_gpui::default_new!(ColorPicker04);

#[allow(dead_code)]
impl ColorPicker04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ColorPicker04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let track = use_measured_size(window, cx);
        let stops = use_signal(window, cx, first_stops);
        let active = use_signal(window, cx, || 2_u32);
        let kind = use_signal(window, cx, || "linear".to_string());
        let angle = use_signal(window, cx, || 120.0_f64);
        let drag = use_signal(window, cx, || None::<(f64, f64)>);
        let gradient = gradient_of(&kind.read(), angle(), &stops.read());
        let preview = use_measured_size(window, cx);
        let preview_look = preview_look_of(&kind.read(), angle(), &stops.read(), preview.size());
        let bar_look = Look::new().gradient(90.0, &painted_stops_of(&stops.read()));
        let current = stops
            .read()
            .iter()
            .find(|stop| stop.id == active())
            .copied();
        let count = stops.read().len();
        let track_width = {
            let track = track.clone();
            move || track.size().map_or(1.0, |size| size.width.max(1.0))
        };
        let remove = {
            let active = active.clone();
            let stops = stops.clone();
            move || {
                let next = remove_stop(&mut stops.write(), *active.peek());
                if let Some(next) = next {
                    active.set(next);
                }
            }
        };
        let add = {
            let active = active.clone();
            let stops = stops.clone();
            let track_width = track_width.clone();
            move |event: PointerEvent| {
                let is_primary = event.trigger_button() == Some(MouseButton::Left);
                if !is_primary {
                    return;
                }
                let at = event.element_coordinates().x / track_width() * 100.0;
                let added = add_stop(&mut stops.write(), at.clamp(0.0, 100.0));
                if let Some(id) = added {
                    active.set(id);
                }
            }
        };
        let grab = {
            let active = active.clone();
            let drag = drag.clone();
            move |event: PointerEvent, stop: Stop| {
                stop_propagation();
                active.set(stop.id);
                drag.set(Some((event.client_coordinates().x, stop.at)));
            }
        };
        let follow = {
            let drag = drag.clone();
            let stops = stops.clone();
            move |event: PointerEvent, id: u32| {
                let Some((pointer, at)) = drag() else {
                    return;
                };
                let moved = (event.client_coordinates().x - pointer) / track_width() * 100.0;
                move_stop(&mut stops.write(), id, at + moved);
            }
        };
        let press_key = {
            let remove = remove.clone();
            let stops = stops.clone();
            move |event: KeyDownEvent, stop: Stop| {
                let key = html::key_of(&event).to_string();
                let is_removal = key == "Delete" || key == "Backspace";
                if is_removal {
                    prevent_default();
                    remove();
                    return;
                }
                if let Some(step) = step_of(&key) {
                    prevent_default();
                    move_stop(&mut stops.write(), stop.id, stop.at + step);
                }
            }
        };
        div()
            .look(
                cn([
                    card_look(),
                    Look::new()
                        .grid()
                        .w_full()
                        .max_w(rems(42.0))
                        .gap_5()
                        .p_4()
                        .sm(|look| {
                            look.grid_columns(&[Track::Fr(1.0), Track::Rem(15.0)])
                        }),
                ]),
            )
            .role(Role::Region)
            .aria_label("Gradient builder")
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_4())
                    .child(
                        div()
                            .look(
                                cn([
                                    Look::new()
                                        .ring(theme().hairline, theme().foreground.opacity(0.1))
                                        .min_h_40()
                                        .flex_1()
                                        .rounded(theme().radius_lg),
                                    preview_look,
                                ]),
                            )
                            .child(preview.probe()),
                    )
                    .child(
                        div()
                            .look(Look::new().px_2p5())
                            .child(
                                html::tag()
                                    .look(cn([track_look(), bar_look]))
                                    .on_pointer_down(add)
                                    .children(
                                        stops()
                                            .into_iter()
                                            .map(|stop| {
                                                html::tag()
                                                    .key(stop.id.to_string())
                                                    .look(cn([handle_look(), handle_style_of(stop)]))
                                                    .role(Role::Slider)
                                                    .tabindex(0)
                                                    .aria_label(format!("Stop {}", stop.color.hex()))
                                                    .aria_min_numeric_value(0f64)
                                                    .aria_max_numeric_value(100f64)
                                                    .aria_numeric_value(stop.at.round())
                                                    .data("active", active() == stop.id)
                                                    .captures_pointer(true)
                                                    .on_focus({
                                                        let active = active.clone();
                                                        let stop = stop.clone();
                                                        move |_| active.set(stop.id)
                                                    })
                                                    .on_pointer_down({
                                                        let grab = grab.clone();
                                                        let stop = stop.clone();
                                                        move |event| grab(event, stop)
                                                    })
                                                    .on_pointer_move({
                                                        let follow = follow.clone();
                                                        let stop = stop.clone();
                                                        move |event| follow(event, stop.id)
                                                    })
                                                    .on_pointer_up({
                                                        let drag = drag.clone();
                                                        move |_| drag.set(None)
                                                    })
                                                    .on_pointer_cancel({
                                                        let drag = drag.clone();
                                                        move |_| drag.set(None)
                                                    })
                                                    .on_key_down({
                                                        let press_key = press_key.clone();
                                                        move |event| press_key(event, stop)
                                                    })
                                            }),
                                    )
                                    .child(track.probe()),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                "Press the bar to add a stop, drag or use the arrow keys to move it.",
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_2())
                            .child(
                                Segments::new()
                                    .label("Kind of gradient")
                                    .value(kind())
                                    .segments(kind_segments())
                                    .on_value_change({
                                        let kind = kind.clone();
                                        move |next| kind.set(next)
                                    }),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let stops = stops.clone();
                                        move |_| reverse(&mut stops.write())
                                    })
                                    .child(ArrowLeftRightIcon::new())
                                    .child("Reverse"),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .disabled(count <= FEWEST_STOPS)
                                    .on_click(move |_| remove())
                                    .child(Trash2Icon::new())
                                    .child("Remove stop"),
                            ),
                    )
                    .when(
                        kind() == "linear",
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .items_center()
                                                .gap_3()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().text_color(theme().muted_foreground))
                                                .child("Angle"),
                                        )
                                        .child(
                                            Slider::new()
                                                .look(Look::new().flex_1())
                                                .value(vec![angle()])
                                                .max(360.0)
                                                .large_step(15.0)
                                                .thumb_labels(vec!["Angle".to_string()])
                                                .on_value_change({
                                                    let angle = angle.clone();
                                                    move |values: Vec<f64>| {
                                                        angle.set(values.first().copied().unwrap_or_default())
                                                    }
                                                }),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().w(rems(3.5)).text_right().tabular())
                                                .child(format!("{} deg", angle().round())),
                                        ),
                                )
                        },
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_4())
                    .when_some(
                        current,
                        |parent, stop| {
                            parent
                                .child(
                                    ColorPicker::new()
                                        .value(stop.color)
                                        .on_value_change(move |next| paint_stop(
                                            &mut stops.write(),
                                            active(),
                                            next,
                                        )),
                                )
                        },
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .mt_auto()
                                    .flex()
                                    .items_start()
                                    .gap_2()
                                    .rounded(theme().radius_md)
                                    .p_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        cn([
                                            Look::new().font_family(MONO),
                                            Look::new()
                                                .line_clamp(3)
                                                .min_w_0()
                                                .flex_1()
                                                .font_family(MONO)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        ]),
                                    )
                                    .child(gradient.clone()),
                            )
                            .child(
                                CopyButton::new()
                                    .text(gradient.clone())
                                    .label("Copy the gradient"),
                            ),
                    ),
            )
    }
}
