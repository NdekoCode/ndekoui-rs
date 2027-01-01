use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::textarea::Textarea;

use super::parts::submit_content::{SubmitContent, SubmitIcon, SubmitView};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubmitState {
    Idle,
    Sending,
    Sent,
}

const SENDING_DURATION_MS: u64 = 1000;

const SCORES: [usize; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];

fn segment_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_8()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .bg(theme().card)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .rounded_none()
        .first(|look| look.rounded_l_full())
        .last(|look| look.rounded_r_full())
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .has_data("checked", |look| {
            look.z(10)
                .bg(theme().primary)
                .text_color(theme().primary_foreground)
                .ring_color(mix(black(), theme().primary, 0.15))
        })
        .has_focus_visible(|look| look.z(10).ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| {
            look.has_data("checked", |look| {
                look.ring_color(mix(white(), theme().primary, 0.15))
            })
        })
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

pub struct Dialog11 {
    key: Key,
}

component!(Dialog11);
ndekoui_gpui::default_new!(Dialog11);

#[allow(dead_code)]
impl Dialog11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let submit_state: Signal<SubmitState> = use_signal(window, cx, || SubmitState::Idle);
        let submit_view = submit_view_of(submit_state());
        let id = use_id(window, cx);
        let reason_id = format!("{id}-reason");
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
            .child(DialogTrigger::new().look(look).child("Rate your setup"))
            .child(
                DialogContent::new()
                    .child(DialogHeader::new().child(DialogTitle::new().child("Help us improve")))
                    .child(control::form(
                        send_feedback,
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .text_size(px(13.0))
                                                    .line_height(relative(1.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("How hard was it to set up your account?"),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_2())
                                            .child(
                                                RadioGroup::new()
                                                    .look(Look::new().flex().gap_0().children_look(
                                                        |look| {
                                                            look.not_first(|look| look.ml_neg_px())
                                                        },
                                                    ))
                                                    .children(SCORES.into_iter().map(|score| {
                                                        html::label()
                                                            .key(score)
                                                            .look(segment_look())
                                                            .child(
                                                                RadioGroupItem::new()
                                                                    .look(Look::new().sr_only())
                                                                    .value(score.to_string()),
                                                            )
                                                            .child(score.to_string())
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
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(div().child("0 is very easy"))
                                                    .child(div().child("8 is very hard")),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().grid().gap_2())
                                    .child(
                                        Label::new()
                                            .r#for(reason_id.clone())
                                            .child("Why did you give this rating?"),
                                    )
                                    .child(
                                        Textarea::new()
                                            .id(reason_id)
                                            .placeholder("The step that took the longest was...")
                                            .readonly(readonly),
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
                    )),
            )
    }
}
