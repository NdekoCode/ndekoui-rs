use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ClockIcon, MailIcon, MailOpenIcon};
use ndekoui_gpui::prelude::*;

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::auth_card::{AuthCard, AuthHead, StepSwap, clock_of, use_countdown};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const LINK_SECONDS: u32 = 90;

const EMAIL: &str = "amara.diallo@halden.example";

fn message_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LinkState {
    Waiting,
    Opened,
    Expired,
}

fn key_of(state: LinkState) -> &'static str {
    match state {
        LinkState::Waiting => "waiting",
        LinkState::Opened => "opened",
        LinkState::Expired => "expired",
    }
}

pub struct AuthKit05 {
    key: Key,
}

component!(AuthKit05);
ndekoui_gpui::default_new!(AuthKit05);

#[allow(dead_code)]
impl AuthKit05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_signal(window, cx, || LinkState::Waiting);
        let has_started = use_signal(window, cx, || false);
        let seconds = use_countdown(window, cx);

        use_effect(window, cx, {
            let has_started = has_started.clone();
            let seconds = seconds.clone();
            move || {
                seconds.set(LINK_SECONDS);
                has_started.set(true);
            }
        });
        use_effect(window, cx, {
            let seconds = seconds.clone();
            let state = state.clone();
            move || {
                let is_waiting = state() == LinkState::Waiting;
                let is_over = seconds() == 0;
                let has_run_out = is_over && *has_started.peek();
                if is_waiting && has_run_out {
                    state.set(LinkState::Expired);
                }
            }
        });

        let send_link = {
            let seconds = seconds.clone();
            let state = state.clone();
            move |_: ()| {
                seconds.set(LINK_SECONDS);
                state.set(LinkState::Waiting);
            }
        };
        let open_link = {
            let state = state.clone();
            move |_: ClickEvent| state.set(LinkState::Opened)
        };
        let expire = {
            let state = state.clone();
            move |_: ()| state.set(LinkState::Expired)
        };

        let current = state();
        let clock = clock_of(seconds());
        let shown_step = Drawing::new({
            let current = current.clone();
            move || {
                match current {
                LinkState::Waiting => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .mark(
                                    StatusOrb::new()
                                        .tone(StatusOrbTone::Info)
                                        .glyph(MailIcon::new().into_any_element())
                                        .into_any_element(),
                                )
                                .title("Open the link we sent")
                                .child("It went to ")
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().foreground))
                                        .child(EMAIL),
                                )
                                .child(". Keep this page open, it signs you in by itself."),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_2())
                                .child(
                                    html::button()
                                        .look(cn([message_look(), focus_ring()]))
                                        .on_click(open_link.clone())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .bg(theme().primary)
                                                        .size_2()
                                                        .flex_shrink_0()
                                                        .rounded_full(),
                                                )
                                                .data("aria-hidden", true),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .truncate()
                                                                .text_size(px(13.0))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child("Sign in to Halden"),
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
                                                        .child("Preview inbox, open this message"),
                                                ),
                                        )
                                        .child(
                                            MailOpenIcon::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .size_4()
                                                        .flex_shrink_0(),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .gap_1p5()
                                                .pt_1()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(ClockIcon::new().look(Look::new().size_3p5()))
                                        .child(
                                            html::inline()
                                                .child("The link works for ")
                                                .child(
                                                    div()
                                                        .look(Look::new().text_color(theme().foreground).tabular())
                                                        .child(clock.clone()),
                                                ),
                                        ),
                                ),
                        )
                        .child(
                            StepAction::new()
                                .is_quiet(true)
                                .on_action(expire.clone())
                                .child("See the expired link"),
                        )
                        .into_any_element()
                }
                LinkState::Opened => {
                    DoneStep::new()
                        .title("Link opened, you are in")
                        .action("Send another link")
                        .on_action(send_link.clone())
                        .child("This page noticed it. The link cannot be used twice.")
                        .into_any_element()
                }
                LinkState::Expired => {
                    Roots::new()
                        .child(
                            div()
                                .look(Look::new())
                                .role(Role::Status)
                                .child(
                                    AuthHead::new()
                                        .mark(
                                            StatusOrb::new()
                                                .tone(StatusOrbTone::Warning)
                                                .into_any_element(),
                                        )
                                        .title("That link has expired")
                                        .child(
                                            "Links stop working after a short while, so an old email cannot open your account.",
                                        ),
                                ),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().w_full())
                                .r#type("button")
                                .size(ButtonSize::Lg)
                                .on_click({
                                    let seconds = seconds.clone();
                                    let state = state.clone();
                                    move |_| {
                                        seconds.set(LINK_SECONDS);
                                        state.set(LinkState::Waiting);
                                    }
                                })
                                .child("Send a new link"),
                        )
                        .into_any_element()
                }
            }
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(current))
                .content(move || shown_step.clone()),
        )
    }
}
