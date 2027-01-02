use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;

pub struct QuestionForm {
    key: Key,
    value: String,
    on_value_change: Callback<String>,
    on_submit: Callback<String>,
    label: String,
    placeholder: String,
    submit_label: String,
    is_submit_disabled: bool,
    is_submit_pressed: bool,
    hint: Option<String>,
}

component!(QuestionForm);
ndekoui_gpui::default_new!(QuestionForm);

#[allow(dead_code)]
impl QuestionForm {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            on_value_change: Callback::new(|_| {}),
            on_submit: Callback::new(|_| {}),
            label: String::new(),
            placeholder: String::new(),
            submit_label: String::new(),
            is_submit_disabled: false,
            is_submit_pressed: false,
            hint: None,
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn on_submit(mut self, on_submit: impl Fn(String) + 'static) -> Self {
        self.on_submit = Callback::new(on_submit);
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn submit_label(mut self, submit_label: impl Into<String>) -> Self {
        self.submit_label = submit_label.into();
        self
    }

    pub fn is_submit_disabled(mut self, is_submit_disabled: bool) -> Self {
        self.is_submit_disabled = is_submit_disabled;
        self
    }

    pub fn is_submit_pressed(mut self, is_submit_pressed: bool) -> Self {
        self.is_submit_pressed = is_submit_pressed;
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

impl RenderOnce for QuestionForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            on_submit,
            label,
            placeholder,
            submit_label,
            is_submit_disabled,
            is_submit_pressed,
            hint,
            ..
        } = self;

        let field_id = use_id(window, cx);
        let submitted = value.clone();
        let submit = move |_: FormEvent| {
            prevent_default();
            on_submit.call(submitted.clone());
        };
        div()
            .child(control::form(
                submit,
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        html::label()
                            .look(Look::new().sr_only())
                            .r#for(field_id.clone())
                            .child(label),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().min_w_0().flex_1())
                            .id(field_id)
                            .value(value)
                            .on_value_change(move |event| on_value_change.call(event))
                            .placeholder(placeholder),
                    )
                    .child(
                        Button::new()
                            .look(pressed_solid_of(is_submit_pressed))
                            .r#type("submit")
                            .disabled(is_submit_disabled)
                            .child(submit_label),
                    ),
            ))
            .when_some(hint, |parent, hint| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(hint),
                )
            })
            .into_any_element()
    }
}
