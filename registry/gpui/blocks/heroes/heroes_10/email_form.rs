use gpui::FocusHandle;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::field::{ErrorMatch, Field, FieldError, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphState};

use super::data::{HERO, button_labels};

fn note_key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "note"
}

fn readonly_if(is_locked: bool) -> Option<bool> {
    if is_locked {
        return Some(true);
    }
    None
}

pub struct EmailForm {
    key: Key,
    email: String,
    status: MorphState,
    error: Option<&'static str>,
    is_pressed: bool,
    input_ref: Signal<Option<FocusHandle>>,
    on_email_change: EventHandler<String>,
    on_submit: EventHandler<()>,
    on_use_another: EventHandler<()>,
}

component!(EmailForm);

#[allow(dead_code)]
impl EmailForm {
    #[track_caller]
    pub fn new(status: MorphState, input_ref: Signal<Option<FocusHandle>>) -> Self {
        Self {
            key: Key::here(),
            email: String::new(),
            status,
            error: None,
            is_pressed: false,
            input_ref,
            on_email_change: Callback::new(|_| {}),
            on_submit: Callback::new(|_| {}),
            on_use_another: Callback::new(|_| {}),
        }
    }

    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = email.into();
        self
    }

    pub fn error(mut self, error: &'static str) -> Self {
        self.error = Some(error);
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_email_change(mut self, on_email_change: impl Fn(String) + 'static) -> Self {
        self.on_email_change = Callback::new(on_email_change);
        self
    }

    pub fn on_submit(mut self, on_submit: impl Fn(()) + 'static) -> Self {
        self.on_submit = Callback::new(on_submit);
        self
    }

    pub fn on_use_another(mut self, on_use_another: impl Fn(()) + 'static) -> Self {
        self.on_use_another = Callback::new(on_use_another);
        self
    }
}

impl RenderOnce for EmailForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            email,
            status,
            error,
            is_pressed,
            input_ref,
            on_email_change,
            on_submit,
            on_use_another,
            ..
        } = self;

        let has_error = error.is_some();
        let is_done = status == MorphState::Done;
        let is_locked = status != MorphState::Idle;
        let note_key = note_key_of(is_done);
        let button_look = pressed_solid_of(is_pressed);
        let error_text = error.unwrap_or_default();
        let input_ref = input_ref;
        control::form(
            move |_: FormEvent| {
                prevent_default();
                on_submit.call(());
            },
            div()
                .look(
                    Look::new()
                        .flex()
                        .w_full()
                        .max_w(rems(28.0))
                        .flex_col()
                        .gap_2(),
                )
                .child(
                    Field::new()
                        .invalid(has_error)
                        .child(
                            FieldLabel::new()
                                .look(Look::new().sr_only())
                                .child(HERO.email_label),
                        )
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
                                    Input::new()
                                        .size(ControlSize::Lg)
                                        .r#type("email")
                                        .placeholder(HERO.email_placeholder)
                                        .value(email)
                                        .on_value_change(move |text: String| {
                                            on_email_change.call(text)
                                        })
                                        .readonly(readonly_if(is_locked).is_some())
                                        .on_mounted(move |event: FocusHandle| {
                                            input_ref.set(Some(event))
                                        }),
                                )
                                .child(
                                    MorphButton::new()
                                        .look(button_look)
                                        .r#type("submit")
                                        .size(ButtonSize::Lg)
                                        .state(status)
                                        .labels(button_labels()),
                                ),
                        )
                        .when(has_error, |parent| {
                            parent.child(
                                FieldError::new()
                                    .matching(ErrorMatch::Always)
                                    .child(error_text),
                            )
                        }),
                )
                .child(
                    Swap::new()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .w_full()
                                .min_h_5()
                                .justify_center()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .swap_key(note_key)
                        .content(move || {
                            Roots::new()
                                .when(!is_done, |parent| parent.child(div().child(HERO.note)))
                                .when(is_done, |parent| {
                                    parent.child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .justify_center()
                                                    .gap_x_2(),
                                            )
                                            .child(div().child(HERO.done_note))
                                            .child(
                                                Button::new()
                                                    .look(
                                                        Look::new()
                                                            .h_auto()
                                                            .p_0()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .r#type("button")
                                                    .variant(ButtonVariant::Link)
                                                    .on_click({
                                                        let on_use_another = on_use_another.clone();
                                                        move |_| on_use_another.call(())
                                                    })
                                                    .child(HERO.use_another),
                                            ),
                                    )
                                })
                        }),
                ),
        )
    }
}
