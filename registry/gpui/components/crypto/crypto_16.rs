use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::crypto::parts::panel::{Callout, DetailRow, Illustrative, Panel};
use crate::components::crypto::parts::wallet::{MONEY, usd_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;
use crate::components::ui::switch::Switch;

const FEES: [f64; 12] = [
    0.62, 0.48, 0.44, 0.71, 1.35, 1.9, 2.4, 2.15, 1.72, 1.24, 0.96, 0.8,
];

const NOW: usize = 9;

const TALLEST: f64 = 2.6;

fn bar_look() -> Look {
    Look::new()
        .group("bar")
        .flex()
        .h_full()
        .min_w_0()
        .flex_1()
        .cursor_default()
        .items_end()
        .rounded(theme().radius_sm)
}

fn bar_fill_look() -> Look {
    Look::new()
        .w_full()
        .rounded(theme().radius_sm)
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_focus_visible("bar", |look| look.ring(px(3.0), theme().ring.opacity(0.4)))
}

#[derive(Clone)]
struct Action {
    name: &'static str,
    weight: f64,
}

const ACTIONS: [Action; 3] = [
    Action {
        name: "Send a token",
        weight: 1.0,
    },
    Action {
        name: "Swap",
        weight: 3.4,
    },
    Action {
        name: "Bridge",
        weight: 5.1,
    },
];

fn hour_of(index: usize) -> String {
    let hour = index * 2;
    format!("{hour:02}:00")
}

fn cheapest() -> usize {
    let mut best = 0;
    for (index, fee) in FEES.iter().enumerate() {
        if *fee < FEES[best] {
            best = index;
        }
    }
    best
}

fn level_of(fee: f64) -> &'static str {
    if fee < 0.8 {
        return "Calm";
    }
    if fee < 1.8 {
        return "Usual";
    }
    "Busy"
}

fn variant_of(fee: f64) -> BadgeVariant {
    match level_of(fee) {
        "Calm" => BadgeVariant::Success,
        "Busy" => BadgeVariant::Warning,
        _ => BadgeVariant::Secondary,
    }
}

fn height_of(fee: f64) -> Look {
    let share = fee / TALLEST * 100.0;
    Look::new().h(relative(share as f32 / 100.0))
}

fn fill_of(is_shown: bool) -> Look {
    if is_shown {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().foreground.opacity(0.15))
}

fn bar_label_of(index: usize) -> String {
    let hour = hour_of(index);
    let fee = usd_of(FEES[index]);
    format!("{hour}, {fee}")
}

fn when_words_of(index: usize) -> String {
    if index == NOW {
        return "Right now".to_string();
    }
    format!("At {}", hour_of(index))
}

fn advice() -> String {
    let best = cheapest();
    let hour = hour_of(best);
    let fee = usd_of(FEES[best]);
    format!("Cheapest around {hour}, near {fee}.")
}

fn alert_words_of(limit: f64) -> String {
    let limit = usd_of(limit);
    format!("Tell me when a transfer costs under {limit}")
}

pub struct Crypto16 {
    key: Key,
}

component!(Crypto16);
ndekoui_gpui::default_new!(Crypto16);

#[allow(dead_code)]
impl Crypto16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = use_signal(window, cx, || NOW);
        let limit = use_signal(window, cx, || 0.6_f64);
        let is_watching = use_signal(window, cx, || false);
        let switch_id = use_id(window, cx);
        let fee = FEES[shown()];

        Panel::new()
            .title("Network fees")
            .hint("Tarnway, a simple transfer, today")
            .action(
                Badge::new()
                    .variant(variant_of(fee))
                    .child(level_of(fee))
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_3xl()
                                    .line_height(rems(2.25))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .value(fee)
                            .format(MONEY),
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
                            .child(when_words_of(shown())),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        html::tag()
                            .look(Look::new().flex().h_24().items_end().gap_1())
                            .role(Role::Group)
                            .aria_label("Fee every two hours")
                            .on_mouse_leave({
                                let shown = shown.clone();
                                move |_| shown.set(NOW)
                            })
                            .children(FEES.into_iter().enumerate().map(|(index, fee)| {
                                html::button()
                                    .key(index)
                                    .look(bar_look())
                                    .aria_label(bar_label_of(index))
                                    .on_mouse_enter({
                                        let index = index.clone();
                                        let shown = shown.clone();
                                        move |_| shown.set(index)
                                    })
                                    .on_focus({
                                        let index = index.clone();
                                        let shown = shown.clone();
                                        move |_| shown.set(index)
                                    })
                                    .on_click({
                                        let index = index.clone();
                                        let shown = shown.clone();
                                        move |_| shown.set(index)
                                    })
                                    .child(div().look(cn([
                                        cn([bar_fill_look(), fill_of(index == shown())]),
                                        height_of(fee),
                                    ])))
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .justify_between()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(div().child("00:00"))
                            .child(div().child("12:00"))
                            .child(div().child("22:00")),
                    ),
            )
            .child(div().look(Look::new().flex().flex_col().gap_2()).children(
                ACTIONS.into_iter().map(|action| {
                    DetailRow::new()
                        .key(action.name)
                        .label(action.name)
                        .child(usd_of(fee * action.weight))
                }),
            ))
            .child(Callout::new().child(advice()))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_3())
                            .child(
                                Label::new()
                                    .look(
                                        Look::new()
                                            .line_height(relative(1.375))
                                            .font_weight(FontWeight::NORMAL),
                                    )
                                    .r#for(switch_id.clone())
                                    .child(alert_words_of(limit())),
                            )
                            .child(
                                Switch::new()
                                    .id(switch_id)
                                    .checked(is_watching())
                                    .on_checked_change({
                                        let is_watching = is_watching.clone();
                                        move |next: bool| is_watching.set(next)
                                    }),
                            ),
                    )
                    .child(
                        Fold::new().open(is_watching()).child(
                            div().look(Look::new().px_2().py_1p5()).child(
                                Slider::new()
                                    .value(vec![limit()])
                                    .min(0.3)
                                    .max(1.2)
                                    .step(0.1)
                                    .thumb_labels(vec!["Fee limit".to_string()])
                                    .on_value_change(move |next: Vec<f64>| {
                                        let first = next.first().copied();
                                        limit.set(first.unwrap_or(0.6));
                                    }),
                            ),
                        ),
                    ),
            )
            .child(Illustrative::new().text("Illustrative fees"))
    }
}
