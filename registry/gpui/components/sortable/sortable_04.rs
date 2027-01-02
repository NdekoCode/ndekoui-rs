use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{MapPinIcon, PlusIcon, XIcon};
use ndekoui_gpui::paint::Shape;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, paint};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::sortable::Sortable;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .grid()
        .w_full()
        .min_w_0()
        .max_w(rems(48.0))
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .md(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(14.0)]))
}

fn map_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .h_56()
        .w_full()
        .rounded(theme().radius_lg)
        .md(|look| look.h_full())
}

const LONGEST_NAME: usize = 40;

#[derive(Clone, Debug, PartialEq)]
struct Stop {
    id: u32,
    name: String,
    x: f64,
    y: f64,
}

fn stop_of(id: u32, name: &str) -> Stop {
    let spread = f64::from(id * 53 % 160);
    let drop = f64::from(id * 37 % 140);
    Stop {
        id,
        name: name.to_string(),
        x: 20.0 + spread,
        y: 30.0 + drop,
    }
}

fn first_stops() -> Vec<Stop> {
    vec![
        stop_of(1, "Depot, Mill Road"),
        stop_of(5, "Flower market"),
        stop_of(3, "Hotel Aurel"),
        stop_of(4, "Saint Ivo church"),
    ]
}

fn next_id_of(stops: &[Stop]) -> u32 {
    let highest = stops.iter().map(|stop| stop.id).max();
    highest.unwrap_or_default() + 1
}

fn distance_between(first: &Stop, second: &Stop) -> f64 {
    let across = first.x - second.x;
    let down = first.y - second.y;
    across.hypot(down) / 10.0
}

fn distance_of(stops: &[Stop]) -> f64 {
    let legs = stops
        .windows(2)
        .map(|pair| distance_between(&pair[0], &pair[1]));
    legs.sum()
}

fn nearest_of(from: &Stop, stops: &[Stop]) -> usize {
    let mut nearest = 0;
    let mut shortest = f64::MAX;
    for (index, stop) in stops.iter().enumerate() {
        let distance = distance_between(from, stop);
        if distance < shortest {
            nearest = index;
            shortest = distance;
        }
    }
    nearest
}

fn shorter_order_of(stops: &[Stop]) -> Vec<Stop> {
    let mut left = stops.to_vec();
    if left.is_empty() {
        return left;
    }
    let mut order = vec![left.remove(0)];
    while !left.is_empty() {
        let from = &order[order.len() - 1];
        let next = nearest_of(from, &left);
        order.push(left.remove(next));
    }
    order
}

fn path_of(stops: &[Stop]) -> String {
    let points = stops.iter().map(|stop| format!("{},{}", stop.x, stop.y));
    let points: Vec<String> = points.collect();
    points.join(" ")
}

fn stop_mark(number: usize, stop: &Stop) -> [Shape; 2] {
    let x = stop.x as f32;
    let y = stop.y as f32;
    let disc = Look::new()
        .fill(theme().card)
        .stroke(theme().primary)
        .stroke_width(px(1.5));
    let figure = Look::new().fill(theme().foreground);
    [
        paint::circle(x, y, 9.0).look(disc),
        paint::text(x, y + 3.0, 9.0, &number.to_string()).look(figure),
    ]
}

fn summary_of(stops: &[Stop]) -> String {
    let count = count_of(stops.len(), "stop", None);
    let distance = distance_of(stops);
    format!("{count}, {distance:.1} km")
}

pub struct Sortable04 {
    key: Key,
}

component!(Sortable04);
ndekoui_gpui::default_new!(Sortable04);

#[allow(dead_code)]
impl Sortable04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sortable04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stops = use_signal(window, cx, first_stops);
        let draft = use_signal(window, cx, String::new);
        let is_blank = draft.read().trim().is_empty();
        let add = {
            let draft = draft.clone();
            let stops = stops.clone();
            move |_: FormEvent| {
                prevent_default();
                let name = draft.read().trim().to_string();
                if name.is_empty() {
                    return;
                }
                let id = next_id_of(&stops.read());
                stops.write().push(stop_of(id, &name));
                draft.set(String::new());
            }
        };
        let shorten = {
            let stops = stops.clone();
            move |_: ClickEvent| {
                let next = shorter_order_of(&stops.read());
                stops.set(next);
            }
        };
        let is_shortest = shorter_order_of(&stops.read()) == *stops.read();
        let summary = summary_of(&stops.read());
        let is_last = stops.read().len() == 1;
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Delivery round")
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().items_start().justify_between().gap_3())
                            .child(
                                div()
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Saturday round"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(summary.clone()),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .disabled(is_shortest)
                                    .on_click(shorten)
                                    .child("Shorten the round"),
                            ),
                    )
                    .child(
                        Sortable::new()
                            .look(Look::new().gap_1p5())
                            .items(stops())
                            .aria_label("Stops, in order")
                            .has_handle(true)
                            .item_look(Look::new().bg(theme().background).shadow_none())
                            .on_reorder({
                                let stops = stops.clone();
                                move |next: Vec<Stop>| stops.set(next)
                            })
                            .get_key(move |stop: Stop| stop.id.to_string())
                            .get_label(move |stop: Stop| stop.name)
                            .render_item({
                                let stops = stops.clone();
                                move |stop: Stop| {
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .h_10()
                                                .min_w_0()
                                                .flex_1()
                                                .items_center()
                                                .gap_2()
                                                .pr_1p5(),
                                        )
                                        .child(
                                            MapPinIcon::new().look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .size_4()
                                                    .flex_shrink_0(),
                                            ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .min_w_0()
                                                        .flex_1()
                                                        .truncate()
                                                        .text_size(px(13.0)),
                                                )
                                                .child(stop.name.clone()),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::IconSm)
                                                .disabled(is_last)
                                                .aria_label(format!("Remove {}", stop.name))
                                                .on_click({
                                                    let stops = stops.clone();
                                                    move |_| {
                                                        stops
                                                            .write()
                                                            .retain(|listed| listed.id != stop.id)
                                                    }
                                                })
                                                .child(XIcon::new()),
                                        )
                                        .into_any_element()
                                }
                            }),
                    )
                    .child(control::form(
                        add,
                        div()
                            .look(Look::new().flex().gap_2())
                            .child(
                                Input::new()
                                    .look(Look::new().flex_1())
                                    .aria_label("New stop")
                                    .placeholder("Add a stop")
                                    .maxlength(LONGEST_NAME)
                                    .value(draft())
                                    .on_value_change(move |next: String| draft.set(next)),
                            )
                            .child(
                                Button::new()
                                    .r#type("submit")
                                    .variant(ButtonVariant::Outline)
                                    .disabled(is_blank)
                                    .child(PlusIcon::new())
                                    .child("Add"),
                            ),
                    )),
            )
            .child(
                paint::vector(200.0, 200.0)
                    .look(map_look())
                    .aria_label(format!("Path of the round, {summary}"))
                    .shape(
                        paint::points("polyline", &path_of(&stops.read()))
                            .look(
                                Look::new()
                                    .stroke(theme().primary)
                                    .stroke_width(px(2.0))
                                    .stroke_dash(&[4.0, 4.0]),
                            )
                            .attribute("fill", "none")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .shapes(
                        stops
                            .cloned()
                            .into_iter()
                            .enumerate()
                            .flat_map(|(index, stop)| stop_mark(index + 1, &stop)),
                    ),
            )
    }
}
