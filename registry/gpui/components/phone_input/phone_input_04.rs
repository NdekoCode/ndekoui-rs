use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{PhoneIcon, PhoneOffIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::phone_input::{PhoneInput, PhoneNumber};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w_96()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn stage_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_8()
        .items_center()
        .gap_3()
        .text_size(px(13.0))
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn dot_look() -> Look {
    Look::new()
        .size_2()
        .rounded_full()
        .transition(Moves::COLORS | Moves::MOVE, 200, Curve::Default)
}

const STAGE_MS: u64 = 1500;

const STAGES: [&str; 3] = [
    "Your phone rings first",
    "Then the workshop rings",
    "You are both on the line",
];

fn stage_tone_of(index: usize, reached: usize) -> Look {
    if index <= reached {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.45)
}

fn dot_tone_of(index: usize, reached: usize) -> Look {
    if index < reached {
        return Look::new().bg(theme().success);
    }
    if index == reached {
        return Look::new().bg(theme().primary).scale(1.25);
    }
    Look::new().bg(theme().foreground.opacity(0.2))
}

fn title_of(stage: Option<usize>) -> &'static str {
    match stage {
        None => "Talk to the workshop now",
        Some(stage) if stage + 1 < STAGES.len() => "Placing the call",
        Some(_) => "Connected to the workshop",
    }
}

pub struct PhoneInput04 {
    key: Key,
}

component!(PhoneInput04);
ndekoui_gpui::default_new!(PhoneInput04);

#[allow(dead_code)]
impl PhoneInput04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PhoneInput04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let phone = use_signal(window, cx, || PhoneNumber::new("DE", ""));
        let stage = use_signal(window, cx, || None::<usize>);
        use_cleanup_effect(window, cx, {
            let stage = stage.clone();
            move || {
                let Some(current) = stage() else {
                    return;
                };
                let is_last = current + 1 == STAGES.len();
                if is_last {
                    return;
                }
                let timer = start_timeout(
                    {
                        let stage = stage.clone();
                        move || stage.set(Some(current + 1))
                    },
                    STAGE_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let call = {
            let phone = phone.clone();
            let stage = stage.clone();
            move |_: FormEvent| {
                prevent_default();
                if phone.read().is_complete() {
                    stage.set(Some(0));
                }
            }
        };
        let number = phone.read().international();
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Call the workshop")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title_of(stage())),
            )
            .child(AnimatedSize::new().map(|parent| {
                if let Some(reached) = stage() {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .pt_3()
                                    .transition(Moves::OPACITY, 200, Curve::Default)
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .child(div().look(Look::new()).role(Role::List).children(
                                STAGES.into_iter().enumerate().map(|(index, text)| {
                                    div()
                                        .id(text)
                                        .look(cn([stage_look(), stage_tone_of(index, reached)]))
                                        .child(
                                            div()
                                                .look(cn([dot_look(), dot_tone_of(index, reached)]))
                                                .data("aria-hidden", true),
                                        )
                                        .child(text)
                                }),
                            ))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(format!("Calling {number}")),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Destructive)
                                    .on_click(move |_| stage.set(None))
                                    .child(PhoneOffIcon::new())
                                    .child("Hang up"),
                            ),
                    );
                }
                parent.child(control::form(
                    call,
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .gap_4()
                                .pt_1()
                                .transition(Moves::OPACITY, 200, Curve::Default)
                                .starting(|look| look.opacity(0.0)),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("We call you, so the call is free for you."),
                        )
                        .child(
                            PhoneInput::new()
                                .label("Your number")
                                .value(phone())
                                .on_value_change({
                                    let phone = phone.clone();
                                    move |next: PhoneNumber| phone.set(next)
                                }),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .disabled(!phone.read().is_complete())
                                .child(PhoneIcon::new())
                                .child("Call me now"),
                        ),
                ))
            }))
    }
}
