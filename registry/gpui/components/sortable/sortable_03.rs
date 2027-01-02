use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::sortable::Sortable;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn item_look() -> Look {
    Look::new().bg(theme().background).shadow_none()
}

const SAVE_MS: u64 = 900;

const COVERED: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaveState {
    Idle,
    Saving,
    Saved,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Responder {
    name: &'static str,
    detail: &'static str,
}

const RESPONDERS: [Responder; 4] = [
    Responder {
        name: "Halima Doru",
        detail: "Answers within 5 minutes",
    },
    Responder {
        name: "Bram Ostrow",
        detail: "Answers within 15 minutes",
    },
    Responder {
        name: "Yuna Castell",
        detail: "Off on Thursday",
    },
    Responder {
        name: "Pieter Lomax",
        detail: "Manager, last resort",
    },
];

fn rank_of(order: &[Responder], name: &str) -> usize {
    let place = order.iter().position(|responder| responder.name == name);
    place.unwrap_or_default()
}

fn role_of(rank: usize) -> &'static str {
    match rank {
        0 => "Called first",
        1 => "After 10 min",
        2 => "After 20 min",
        _ => "After 30 min",
    }
}

fn role_tone_of(rank: usize) -> BadgeVariant {
    if rank < COVERED {
        return BadgeVariant::Info;
    }
    BadgeVariant::Secondary
}

fn status_of(state: SaveState, is_changed: bool) -> &'static str {
    match state {
        SaveState::Saving => "Saving the new order",
        SaveState::Saved if !is_changed => "Saved, it applies to the next call.",
        _ if is_changed => "The new order is not saved yet.",
        _ => "This order applies to tonight.",
    }
}

fn save_label_of(state: SaveState) -> &'static str {
    match state {
        SaveState::Saving => "Saving",
        _ => "Save the order",
    }
}

pub struct Sortable03 {
    key: Key,
}

component!(Sortable03);
ndekoui_gpui::default_new!(Sortable03);

#[allow(dead_code)]
impl Sortable03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sortable03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let order = use_signal(window, cx, || RESPONDERS.to_vec());
        let saved = use_signal(window, cx, || RESPONDERS.to_vec());
        let state = use_signal(window, cx, || SaveState::Idle);
        use_cleanup_effect(window, cx, {
            let order = order.clone();
            let saved = saved.clone();
            let state = state.clone();
            move || {
                if state() != SaveState::Saving {
                    return;
                }
                let timer = start_timeout(
                    {
                        let order = order.clone();
                        let saved = saved.clone();
                        let state = state.clone();
                        move || {
                            saved.set(order.peek().clone());
                            state.set(SaveState::Saved);
                        }
                    },
                    SAVE_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let is_changed = *order.read() != *saved.read();
        let is_saving = state() == SaveState::Saving;
        let is_still = !is_changed || is_saving;
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Night calls")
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
                            .child("Who is called at night"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("From the first person to the last, until somebody answers."),
                    ),
            )
            .child(
                Sortable::new()
                    .items(order())
                    .aria_label("People to call, in order")
                    .item_look(item_look())
                    .on_reorder({
                        let order = order.clone();
                        move |next: Vec<Responder>| order.set(next)
                    })
                    .get_key(move |responder: Responder| responder.name.to_string())
                    .get_label(move |responder: Responder| responder.name.to_string())
                    .render_item({
                        let order = order.clone();
                        move |responder: Responder| {
                            let rank = rank_of(&order.read(), responder.name);
                            div()
                                .look(Look::new().flex().items_center().gap_3().p_2p5())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .w_4()
                                                .text_center()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child((rank + 1).to_string()),
                                )
                                .child(
                                    Avatar::new()
                                        .look(Look::new().size_8().flex_shrink_0())
                                        .seed(responder.name),
                                )
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .truncate()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(responder.name),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .truncate()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(responder.detail),
                                        ),
                                )
                                .child(
                                    Badge::new()
                                        .variant(role_tone_of(rank))
                                        .child(role_of(rank)),
                                )
                                .into_any_element()
                        }
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_40()
                                    .flex_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(status_of(state(), is_changed)),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .disabled(is_still)
                            .on_click(move |_| order.set(saved.cloned()))
                            .child("Discard"),
                    )
                    .child(
                        Button::new()
                            .disabled(is_still)
                            .on_click({
                                let state = state.clone();
                                move |_| state.set(SaveState::Saving)
                            })
                            .child(save_label_of(state())),
                    ),
            )
    }
}
