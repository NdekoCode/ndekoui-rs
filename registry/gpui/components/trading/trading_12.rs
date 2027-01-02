use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{BellIcon, TrashIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, html, toast};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;
use crate::components::ui::sparkline::{figure_of, percent_change_of, signed_percent_of};
use crate::components::ui::switch::Switch;

use super::parts::live::use_live_board;
use super::parts::panel::{Panel, SIMULATED};
use super::parts::ticket::price_from;

const SYMBOL: &str = "ORTL";

const REACH: f64 = 15.0;

fn alert_row_look() -> Look {
    Look::new()
        .flex()
        .min_h_12()
        .items_center()
        .gap_3()
        .rounded(theme().radius_md)
        .px_2()
        .transition(Moves::OPACITY | Moves::COLORS, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Above,
    Below,
}

fn direction_from(id: &str) -> Direction {
    if id == "below" {
        return Direction::Below;
    }
    Direction::Above
}

fn direction_id_of(direction: Direction) -> &'static str {
    match direction {
        Direction::Above => "above",
        Direction::Below => "below",
    }
}

fn direction_verb_of(direction: Direction) -> &'static str {
    match direction {
        Direction::Above => "Rises to",
        Direction::Below => "Falls to",
    }
}

fn direction_segments() -> Vec<Segment> {
    vec![
        Segment::new("above", "Rises to"),
        Segment::new("below", "Falls to"),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PriceAlert {
    id: u32,
    direction: Direction,
    price: f64,
    is_on: bool,
}

const FIRST_ALERTS: [PriceAlert; 2] = [
    PriceAlert {
        id: 1,
        direction: Direction::Above,
        price: 80.0,
        is_on: true,
    },
    PriceAlert {
        id: 2,
        direction: Direction::Below,
        price: 68.5,
        is_on: false,
    },
];

fn target_of(last: f64, percent: f64) -> f64 {
    let target = last * (1.0 + percent / 100.0);
    (target * 100.0).round() / 100.0
}

fn first_percent_of(direction: Direction) -> f64 {
    match direction {
        Direction::Above => 5.0,
        Direction::Below => -5.0,
    }
}

fn problem_of(
    price: Option<f64>,
    direction: Direction,
    last: f64,
    alerts: &[PriceAlert],
) -> Option<String> {
    let Some(price) = price else {
        return Some("Enter a price above zero".to_string());
    };
    let last_text = figure_of(last, 2);
    if direction == Direction::Above && price <= last {
        return Some(format!("Choose a price above {last_text}"));
    }
    if direction == Direction::Below && price >= last {
        return Some(format!("Choose a price below {last_text}"));
    }
    let is_known = alerts
        .iter()
        .any(|alert| alert.direction == direction && alert.price == price);
    if is_known {
        return Some("You already watch this price".to_string());
    }
    None
}

fn next_id_of(alerts: &[PriceAlert]) -> u32 {
    let highest = alerts.iter().map(|alert| alert.id).max();
    highest.unwrap_or(0) + 1
}

fn alert_words_of(alert: &PriceAlert) -> String {
    let verb = direction_verb_of(alert.direction);
    let price = figure_of(alert.price, 2);
    format!("{verb} {price}")
}

fn distance_words_of(price: f64, last: f64) -> String {
    let percent = percent_change_of(last, price);
    let text = signed_percent_of(percent);
    format!("{text} from the last price")
}

pub struct Trading12 {
    key: Key,
}

component!(Trading12);
ndekoui_gpui::default_new!(Trading12);

#[allow(dead_code)]
impl Trading12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_running = use_signal(window, cx, || true);
        let board = use_live_board(window, cx, is_running);
        let last = board.read().price(SYMBOL);
        let first_last = use_hook(window, cx, || last);
        let direction = use_signal(window, cx, || Direction::Above);
        let price_text = use_signal(window, cx, || format!("{:.2}", target_of(first_last, 5.0)));
        let alerts = use_signal(window, cx, || FIRST_ALERTS.to_vec());
        let price = price_from(&price_text.read());
        let problem = problem_of(price, direction(), last, &alerts.read());
        let is_ready = problem.is_none();
        let percent = price.map_or(0.0, |price| percent_change_of(last, price));
        let slider_value = percent.clamp(-REACH, REACH);
        let change_direction = {
            let direction = direction.clone();
            let last = last.clone();
            let price_text = price_text.clone();
            move |id: String| {
                let next = direction_from(&id);
                direction.set(next);
                let target = target_of(last, first_percent_of(next));
                price_text.set(format!("{target:.2}"));
            }
        };
        let slide = {
            let direction = direction.clone();
            let last = last.clone();
            let price_text = price_text.clone();
            move |values: Vec<f64>| {
                let percent = values.first().copied().unwrap_or(0.0);
                let mut next = Direction::Above;
                if percent < 0.0 {
                    next = Direction::Below;
                }
                direction.set(next);
                price_text.set(format!("{:.2}", target_of(last, percent)));
            }
        };
        let create = {
            let alerts = alerts.clone();
            let direction = direction.clone();
            let is_ready = is_ready.clone();
            let price = price.clone();
            move |_: FormEvent| {
                prevent_default();
                let Some(price) = price.filter(|_| is_ready) else {
                    return;
                };
                let id = next_id_of(&alerts.peek());
                let alert = PriceAlert {
                    id,
                    direction: direction(),
                    price,
                    is_on: true,
                };
                alerts.write().insert(0, alert);
                toast::success(
                    format!("{SYMBOL}: {}", alert_words_of(&alert)),
                    ToastOptions::new(),
                );
            }
        };
        Panel::new()
            .look(Look::new().max_w_96())
            .title("Price alert")
            .note(SIMULATED)
            .child(control::form(
                create,
                div()
                    .look(Look::new().flex().flex_col().gap_4().px_4().pb_4())
                    .child(
                        html::inline()
                            .look(Look::new().text_size(px(13.0)).tabular())
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(format!("Tell me when {SYMBOL}, now at ")),
                            )
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(figure_of(last, 2)),
                            ),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().w_full())
                            .value(direction_id_of(direction()))
                            .segments(direction_segments())
                            .label("Condition")
                            .on_value_change(change_direction),
                    )
                    .child(
                        Field::new()
                            .look(Look::new().gap_0())
                            .invalid(!is_ready)
                            .child(FieldLabel::new().look(Look::new().mb_1p5()).child("Price"))
                            .child(
                                Input::new()
                                    .look(Look::new().tabular())
                                    .value(price_text())
                                    .on_value_change(move |text: String| price_text.set(text)),
                            )
                            .child(ErrorPresence::new().error(problem)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                Slider::new()
                                    .value(vec![slider_value])
                                    .min(-REACH)
                                    .max(REACH)
                                    .step(0.5)
                                    .thumb_labels(vec![
                                        "Distance from the last price, in percent".to_string(),
                                    ])
                                    .on_value_change(slide),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_center()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(distance_words_of(price.unwrap_or(last), last)),
                            ),
                    )
                    .child(
                        Button::new()
                            .r#type("submit")
                            .size(ButtonSize::Lg)
                            .disabled(!is_ready)
                            .child(BellIcon::new())
                            .child("Create alert"),
                    ),
            ))
            .child(
                AnimatedSize::new().child(
                    div()
                        .look(Look::new().flex().flex_col().px_2().pb_2())
                        .role(Role::List)
                        .when(alerts.read().is_empty(), |parent| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_2()
                                            .py_3()
                                            .text_size(px(13.0)),
                                    )
                                    .child(format!("No alerts on {SYMBOL} yet")),
                            )
                        })
                        .children(alerts().into_iter().map(|alert| {
                            div()
                                .id(alert.id.to_string())
                                .look(alert_row_look())
                                .child(
                                    Switch::new()
                                        .checked(alert.is_on)
                                        .aria_label(format!("{SYMBOL}: {}", alert_words_of(&alert)))
                                        .on_checked_change({
                                            let alert = alert.clone();
                                            let alerts = alerts.clone();
                                            move |is_on: bool| {
                                                for kept in alerts.write().iter_mut() {
                                                    if kept.id == alert.id {
                                                        kept.is_on = is_on;
                                                    }
                                                }
                                            }
                                        }),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .min_w_0()
                                                .flex_1()
                                                .flex_col()
                                                .tabular(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(alert_words_of(&alert)),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(distance_words_of(alert.price, last)),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label(format!(
                                            "Delete the alert: {}",
                                            alert_words_of(&alert)
                                        ))
                                        .on_click({
                                            let alerts = alerts.clone();
                                            move |_| {
                                                alerts.write().retain(|kept| kept.id != alert.id)
                                            }
                                        })
                                        .child(TrashIcon::new().look(Look::new().size_3p5())),
                                )
                        })),
                ),
            )
    }
}
