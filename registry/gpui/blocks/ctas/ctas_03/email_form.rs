use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::SECTION;
use super::session::FormStatus;

const fn morph_state_of(form: FormStatus) -> MorphState {
    match form {
        FormStatus::Sending => MorphState::Busy,
        FormStatus::Sent => MorphState::Done,
        FormStatus::Idle | FormStatus::Invalid => MorphState::Idle,
    }
}

fn morph_labels() -> MorphLabels {
    MorphLabels::new("Get started", "Sending", "Sent")
}

fn readonly_if(is_locked: bool) -> Option<bool> {
    if is_locked {
        return Some(true);
    }
    None
}

#[track_caller]
fn use_nudge_on_refusal(window: &mut Window, cx: &mut App, attempts: u32, input_id: String) {
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    use_reactive_effect(window, cx, (attempts,), move |(count,)| {
        let is_still = should_reduce_motion();
        let is_refusal = count > 0;
        if !is_refusal || is_still {
            return;
        }
        nudge_script(&input_id);
    });
}

pub struct EmailForm {
    key: Key,
    email: String,
    form: FormStatus,
    attempts: u32,
    sent_to: String,
    is_pressed: bool,
    on_type: EventHandler<String>,
    on_submit: EventHandler<()>,
    on_reset: EventHandler<()>,
}

component!(EmailForm);

#[allow(dead_code)]
impl EmailForm {
    #[track_caller]
    pub fn new(form: FormStatus) -> Self {
        Self {
            key: Key::here(),
            email: String::new(),
            form,
            attempts: 0,
            sent_to: String::new(),
            is_pressed: false,
            on_type: Callback::new(|_| {}),
            on_submit: Callback::new(|_| {}),
            on_reset: Callback::new(|_| {}),
        }
    }

    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = email.into();
        self
    }

    pub fn attempts(mut self, attempts: u32) -> Self {
        self.attempts = attempts;
        self
    }

    pub fn sent_to(mut self, sent_to: impl Into<String>) -> Self {
        self.sent_to = sent_to.into();
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_submit(mut self, on_submit: impl Fn(()) + 'static) -> Self {
        self.on_submit = Callback::new(on_submit);
        self
    }

    pub fn on_reset(mut self, on_reset: impl Fn(()) + 'static) -> Self {
        self.on_reset = Callback::new(on_reset);
        self
    }
}

impl RenderOnce for EmailForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            email,
            form,
            attempts,
            sent_to,
            is_pressed,
            on_type,
            on_submit,
            on_reset,
            ..
        } = self;

        let hint_id = use_id(window, cx);
        let input_id = use_id(window, cx);
        use_nudge_on_refusal(window, cx, attempts, input_id.clone());
        let is_invalid = form == FormStatus::Invalid;
        let is_sent = form == FormStatus::Sent;
        let is_sending = form == FormStatus::Sending;
        let is_locked = is_sending || is_sent;
        let pressed = pressed_solid_of(is_pressed);
        let button_look = cn([Look::new().flex_shrink_0(), pressed]);
        let label_for = input_id.clone();
        let submit = move |_: FormEvent| {
            prevent_default();
            on_submit.call(());
        };
        control::form(
            submit,
            div()
                .look(Look::new().container().flex().flex_col().gap_2())
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .at_container(px(448.0), |look| look.flex_row()),
                        )
                        .child(
                            div()
                                .look(Look::new().min_w_0().flex_1())
                                .child(
                                    html::label()
                                        .look(Look::new().sr_only())
                                        .r#for(label_for)
                                        .child(SECTION.email_label),
                                )
                                .child(
                                    Input::new()
                                        .id(input_id.clone())
                                        .r#type("email")
                                        .size(ControlSize::Lg)
                                        .placeholder(SECTION.placeholder)
                                        .value(email)
                                        .readonly(readonly_if(is_locked).is_some())
                                        .aria_invalid(is_invalid)
                                        .on_value_change(move |event| on_type.call(event)),
                                )
                                .carried(page::shaken(format!("{}-box", input_id))),
                        )
                        .child(
                            MorphButton::new()
                                .look(button_look)
                                .r#type("submit")
                                .size(ButtonSize::Lg)
                                .state(morph_state_of(form))
                                .labels(morph_labels())
                                .idle_icon(move || ArrowRightIcon::new().into_any_element()),
                        ),
                )
                .child(
                    Fold::new().open(is_invalid).child(
                        html::tag()
                            .look(
                                Look::new()
                                    .text_color(theme().destructive_ink)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .id(hint_id)
                            .child("Enter an address like name@company.com"),
                    ),
                )
                .child(
                    Fold::new().open(is_sent).child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .pt_1()
                                    .text_size(px(13.0)),
                            )
                            .when(is_sent, |parent| {
                                parent.child(
                                    DrawnCheck::new()
                                        .tone(DrawnCheckTone::Success)
                                        .entrance(DrawnCheckEntrance::Draw),
                                )
                            })
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .min_w_0()
                                            .flex_1()
                                            .truncate(),
                                    )
                                    .child(format!("We sent a sign-in link to {sent_to}")),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().flex_shrink_0())
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_reset.call(()))
                                    .child("Use another email"),
                            ),
                    ),
                ),
        )
    }
}

pub(super) fn nudge_script(field_id: &str) {
    page::shake(&format!("{field_id}-box"));
}
