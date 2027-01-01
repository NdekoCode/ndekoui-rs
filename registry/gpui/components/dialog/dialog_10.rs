use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::textarea::Textarea;

use super::parts::submit_content::{SubmitContent, SubmitIcon, SubmitView};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubmitState {
    Idle,
    Sending,
    Sent,
}

const SENDING_DURATION_MS: u64 = 1000;

fn link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .rounded(theme().radius_sm)
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn submit_view_of(state: SubmitState) -> SubmitView {
    match state {
        SubmitState::Sending => SubmitView {
            key: "sending",
            icon: Some(SubmitIcon::Loader),
            label: "Sending…".to_string(),
        },
        SubmitState::Sent => SubmitView {
            key: "sent",
            icon: Some(SubmitIcon::Check),
            label: "Feedback sent".to_string(),
        },
        SubmitState::Idle => SubmitView {
            key: "idle",
            icon: None,
            label: "Send feedback".to_string(),
        },
    }
}

pub struct Dialog10 {
    key: Key,
}

component!(Dialog10);
ndekoui_gpui::default_new!(Dialog10);

#[allow(dead_code)]
impl Dialog10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog10 {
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
        let send_feedback = {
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
            .child(DialogTrigger::new().look(look).child("Send feedback"))
            .child(
                DialogContent::new()
                    .child(
                        DialogHeader::new()
                            .child(DialogTitle::new().child("Send us feedback"))
                            .child(
                                DialogDescription::new()
                                    .child("Watch the")
                                    .child(" ")
                                    .child(
                                        html::anchor()
                                            .look(link_look())
                                            .href("#")
                                            .child("tutorials"),
                                    )
                                    .child(", read the")
                                    .child(" ")
                                    .child(
                                        html::anchor()
                                            .look(link_look())
                                            .href("#")
                                            .child("documentation"),
                                    )
                                    .child(" ")
                                    .child("or ask the")
                                    .child(" ")
                                    .child(
                                        html::anchor()
                                            .look(link_look())
                                            .href("#")
                                            .child("community forum"),
                                    )
                                    .child(" ")
                                    .child("for help."),
                            ),
                    )
                    .child(control::form(
                        send_feedback,
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                Textarea::new()
                                    .aria_label("Feedback")
                                    .placeholder("What should we improve first?")
                                    .readonly(readonly)
                                    .required(true),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .sm(|look| look.flex_row().justify_end()),
                                    )
                                    .child(
                                        Button::new()
                                            .look(
                                                Look::new()
                                                    .min_w(rems(9.0))
                                                    .when_data("disabled", |look| {
                                                        look.opacity(1.0)
                                                    }),
                                            )
                                            .r#type("submit")
                                            .size(ButtonSize::Lg)
                                            .disabled(disabled)
                                            .focusable_when_disabled(true)
                                            .children(
                                                SubmitContent::new(submit_view).roots(window, cx),
                                            ),
                                    ),
                            ),
                    )),
            )
    }
}
