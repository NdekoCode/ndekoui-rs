use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::icons::{BoxIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::auth_kit::parts::account_chip::AccountChip;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::skeleton::Skeleton;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

const WORK_MS: u64 = 1200;

const LEAVE_MS: u64 = 1800;

const EMAIL: &str = "imani.keza@fernhollow.example";

fn stage_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .h(rems(28.0))
        .w_full()
        .min_w_0()
        .max_w(rems(56.0))
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
}

fn prompt_look() -> Look {
    Look::new()
        .bg(theme().popover)
        .ring(theme().hairline, theme().border)
        .absolute()
        .left_3()
        .right_3()
        .bottom_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(12.0), black().opacity(0.2))
            .blur_radius(px(32.0))
            .spread_radius(px(-8.0))])
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .sm(|look| look.left_auto().top_16().right_4().bottom_auto().w_80())
}

fn prompt_shut_look() -> Look {
    Look::new()
        .pointer_events_none()
        .translate_y(rems(0.5))
        .opacity(0.0)
        .motion_reduce(|look| look.translate_y(px(0.0)))
        .sm(|look| look.translate_y(rems(-0.5)))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PromptState {
    Offered,
    Working,
    SignedIn,
    Closed,
}

fn is_open(state: PromptState, is_settled: bool) -> bool {
    match state {
        PromptState::Offered | PromptState::Working => true,
        PromptState::SignedIn => !is_settled,
        PromptState::Closed => false,
    }
}

fn prompt_look_of(is_shown: bool) -> Look {
    if is_shown {
        return prompt_look();
    }
    cn([prompt_look(), prompt_shut_look()])
}

fn key_of(state: PromptState) -> &'static str {
    match state {
        PromptState::SignedIn => "signed-in",
        _ => "offer",
    }
}

struct PageLines {
    key: Key,
}

component!(PageLines);

impl PageLines {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PageLines {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .gap_3()
                    .p_4()
                    .sm(|look| look.p_6()),
            )
            .data("aria-hidden", true)
            .child(Skeleton::new().look(Look::new().h_6().w_2_5().animate(Animation::None)))
            .child(Skeleton::new().look(Look::new().h_3().w_3_5().animate(Animation::None)))
            .child(Skeleton::new().look(Look::new().h_3().w_1_2().animate(Animation::None)))
            .child(
                Skeleton::new().look(
                    Look::new()
                        .mt_3()
                        .h_40()
                        .w_full()
                        .animate(Animation::None)
                        .rounded(theme().radius_lg),
                ),
            )
    }
}

pub struct AuthKit07 {
    key: Key,
}

component!(AuthKit07);
ndekoui_gpui::default_new!(AuthKit07);

#[allow(dead_code)]
impl AuthKit07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_signal(window, cx, || PromptState::Offered);
        let is_settled = use_signal(window, cx, || false);
        let current = state();
        let is_signed_in = current == PromptState::SignedIn;
        let is_working = current == PromptState::Working;
        let is_shown = is_open(current, is_settled());
        let is_hidden = !is_shown;

        use_after(
            window,
            cx,
            {
                let state = state.clone();
                move || state() == PromptState::Working
            },
            WORK_MS,
            {
                let state = state.clone();
                move || state.set(PromptState::SignedIn)
            },
        );
        use_after(
            window,
            cx,
            {
                let state = state.clone();
                move || state() == PromptState::SignedIn
            },
            LEAVE_MS,
            {
                let is_settled = is_settled.clone();
                move || is_settled.set(true)
            },
        );

        let submit = {
            let state = state.clone();
            move |_: FormEvent| {
                prevent_default();
                state.set(PromptState::Working);
            }
        };
        let offer = {
            let is_settled = is_settled.clone();
            let state = state.clone();
            move |_: ClickEvent| {
                is_settled.set(false);
                state.set(PromptState::Offered);
            }
        };
        let close = move |_: ClickEvent| {
            let is_welcoming = *state.peek() == PromptState::SignedIn;
            if is_welcoming {
                is_settled.set(true);
                return;
            }
            state.set(PromptState::Closed);
        };

        let shown_step = Drawing::new({
            let is_signed_in = is_signed_in.clone();
            move || match is_signed_in {
                true => div()
                    .look(Look::new().flex().items_center().gap_3().py_1())
                    .role(Role::Status)
                    .child(
                        StatusOrb::new()
                            .tone(StatusOrbTone::Success)
                            .size(StatusOrbSize::Sm),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Welcome back, Imani"),
                    )
                    .into_any_element(),
                false => control::form(
                    submit.clone(),
                    div()
                        .look(Look::new().flex().flex_col().gap_3())
                        .child(AccountChip::new().name("Imani Keza").email(EMAIL))
                        .child(
                            SubmitButton::new()
                                .label("Continue as Imani")
                                .working_label("Signing in")
                                .is_working(is_working),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Halden receives your name, email and picture."),
                        ),
                )
                .into_any_element(),
            }
        });

        div()
            .look(stage_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .border_color(theme().border)
                            .flex()
                            .h(rems(3.5))
                            .flex_shrink_0()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .border_b_1()
                            .px_4(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(BoxIcon::new().look(Look::new().size_4()))
                            .child("Halden"),
                    )
                    .map(|parent| {
                        if is_signed_in {
                            return parent.child(
                                Button::new()
                                    .look(Look::new().gap_2().px_2())
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .on_click(offer)
                                    .child(Avatar::new().look(Look::new().size_6()).seed(EMAIL))
                                    .child("Sign out"),
                            );
                        }
                        parent.child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .disabled(is_shown)
                                .on_click(offer)
                                .child("Sign in"),
                        )
                    }),
            )
            .child(PageLines::new())
            .child(
                html::tag()
                    .look(prompt_look_of(is_shown))
                    .role(Role::Region)
                    .aria_label("Quick sign in")
                    .inert(is_hidden)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mb_3()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Use your saved account"),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("Close quick sign in")
                                    .on_click(close)
                                    .child(XIcon::new()),
                            ),
                    )
                    .child(
                        AnimatedSize::new()
                            .content_look(Look::new().relative())
                            .child(
                                StepSwap::new()
                                    .step_key(key_of(current))
                                    .content(move || shown_step.clone()),
                            ),
                    ),
            )
    }
}
