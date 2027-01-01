use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::MailIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, paint};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::input::Input;

use super::parts::submit_content::{SubmitContent, SubmitIcon, SubmitView};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubmitState {
    Idle,
    Sending,
    Sent,
}

const SENDING_DURATION_MS: u64 = 1000;

fn brand_style_look() -> Look {
    Look::new().var("gem", theme().primary)
}

fn link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .rounded(theme().radius_sm)
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

struct AcmeMark {
    key: Key,
}

component!(AcmeMark);

impl AcmeMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AcmeMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(cn([
                brand_style_look(),
                Look::new()
                    .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
                    .flex()
                    .size_10()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_xl),
            ]))
            .data("aria-hidden", true)
            .child(
                paint::vector(24.0, 24.0)
                    .look(cn([
                        Look::new().stroke_width(px(2.25)),
                        Look::new().using(|look, vars| look.stroke(vars.current())),
                        Look::new().size_5(),
                    ]))
                    .shape(
                        paint::path("M12 4.5 20 19H4l8-14.5Z")
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .shape(
                        paint::path("M8.75 14h6.5")
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    ),
            )
    }
}

fn submit_view_of(state: SubmitState) -> SubmitView {
    match state {
        SubmitState::Sending => SubmitView {
            key: "sending",
            icon: Some(SubmitIcon::Loader),
            label: "Subscribing…".to_string(),
        },
        SubmitState::Sent => SubmitView {
            key: "sent",
            icon: Some(SubmitIcon::Check),
            label: "Subscribed".to_string(),
        },
        SubmitState::Idle => SubmitView {
            key: "idle",
            icon: None,
            label: "Subscribe".to_string(),
        },
    }
}

pub struct Dialog09 {
    key: Key,
}

component!(Dialog09);
ndekoui_gpui::default_new!(Dialog09);

#[allow(dead_code)]
impl Dialog09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let submit_state: Signal<SubmitState> = use_signal(window, cx, || SubmitState::Idle);
        let submit_view = submit_view_of(submit_state());
        let is_idle = submit_state() == SubmitState::Idle;
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let readonly = !is_idle;
        let disabled = !is_idle;
        let reset_on_open = {
            let submit_state = submit_state.clone();
            move |open: bool| {
                if open {
                    submit_state.set(SubmitState::Idle);
                }
            }
        };
        let subscribe = {
            let submit_state = submit_state.clone();
            move |_: FormEvent| {
                prevent_default();
                if !is_idle {
                    return;
                }
                submit_state.set(SubmitState::Sending);
            }
        };
        use_cleanup_effect(window, cx, move || {
            if submit_state() != SubmitState::Sending {
                return;
            }
            let timeout = start_timeout(
                {
                    let submit_state = submit_state.clone();
                    move || submit_state.set(SubmitState::Sent)
                },
                SENDING_DURATION_MS,
            );
            on_cleanup(move || timeout.clear());
        });
        Dialog::new()
            .on_open_change(reset_on_open)
            .child(DialogTrigger::new().look(look).child("Subscribe to updates"))
            .child(
                DialogContent::new()
                    .look(Look::new().max_w(rems(28.0)))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_center().gap_4())
                            .child(AcmeMark::new())
                            .child(
                                DialogHeader::new()
                                    .look(Look::new().px_8().text_center())
                                    .child(DialogTitle::new().child("Never miss a release"))
                                    .child(
                                        DialogDescription::new()
                                            .child(
                                                "One email a month with new features and fixes. Unsubscribe in one click.",
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        control::form(
                            subscribe,
                            div()
                                .look(Look::new().flex().flex_col().gap_3())
                                .child(
                                    div()
                                        .look(Look::new().relative())
                                        .child(
                                            Input::new()
                                                .look(Look::new().peer("peer").pl_8())
                                                .r#type("email")
                                                .aria_label("Email")
                                                .placeholder("you@company.com")
                                                .readonly(readonly)
                                                .required(true),
                                        )
                                        .child(
                                            MailIcon::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground.opacity(0.8))
                                                        .pointer_events_none()
                                                        .absolute()
                                                        .top_0()
                                                        .bottom_0()
                                                        .left_2p5()
                                                        .my_auto()
                                                        .size_4()
                                                        .peer_data("peer", "disabled", |look| look.opacity(0.5)),
                                                ),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .look(
                                            Look::new()
                                                .w_full()
                                                .when_data("disabled", |look| look.opacity(1.0)),
                                        )
                                        .r#type("submit")
                                        .size(ButtonSize::Lg)
                                        .disabled(disabled)
                                        .focusable_when_disabled(true)
                                        .children(SubmitContent::new(submit_view).roots(window, cx)),
                                ),
                        ),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_center()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("By subscribing you agree to our")
                            .child(" ")
                            .child(
                                html::anchor()
                                    .look(link_look())
                                    .href("#")
                                    .child("Privacy Policy"),
                            )
                            .child("."),
                    ),
            )
    }
}
