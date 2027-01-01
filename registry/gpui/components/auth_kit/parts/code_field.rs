use gpui::FocusHandle;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};

pub const CODE_LENGTH: usize = 6;

const SEPARATOR_AFTER: usize = 2;

fn slot_label_of(index: usize) -> String {
    let position = index + 1;
    format!("Digit {position} of {CODE_LENGTH}")
}

fn focus_slot(slot: FocusHandle) {
    control::focus(&slot);
}

pub struct CodeField {
    key: Key,
    label: String,
    value: String,
    error: Option<String>,
    read_only: bool,
    auto_focus: bool,
    on_value_change: EventHandler<String>,
    on_value_complete: EventHandler<String>,
}

component!(CodeField);
ndekoui_gpui::default_new!(CodeField);

#[allow(dead_code)]
impl CodeField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            value: String::new(),
            error: None,
            read_only: false,
            auto_focus: false,
            on_value_change: Callback::new(|_| {}),
            on_value_complete: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn on_value_complete(mut self, on_value_complete: impl Fn(String) + 'static) -> Self {
        self.on_value_complete = Callback::new(on_value_complete);
        self
    }
}

impl RenderOnce for CodeField {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            error,
            read_only,
            auto_focus,
            on_value_change,
            on_value_complete,
            ..
        } = self;

        let has_error = error.is_some();
        html::tag().child(
            Field::new()
                .look(Look::new().gap_0())
                .invalid(has_error)
                .child(FieldLabel::new().look(Look::new().mb_1p5()).child(label))
                .child(
                    OtpField::new()
                        .look(
                            Look::new()
                                .justify_between()
                                .gap_1p5()
                                .sm(|look| look.gap_2()),
                        )
                        .length(CODE_LENGTH)
                        .value(value)
                        .autocomplete("one-time-code")
                        .read_only(read_only)
                        .on_value_change(move |text: String| on_value_change.call(text))
                        .on_value_complete(move |text: String| on_value_complete.call(text))
                        .children((0..CODE_LENGTH).flat_map(|index| {
                            let takes_focus = auto_focus && index == 0;
                            Roots::new()
                                .child(
                                    OtpFieldInput::new()
                                        .key(index)
                                        .look(Look::new().size_9().sm(|look| look.size_11()))
                                        .aria_label(slot_label_of(index))
                                        .when(takes_focus, |slot| slot.on_mounted(focus_slot)),
                                )
                                .when(index == SEPARATOR_AFTER, |parent| {
                                    parent.child(OtpFieldSeparator::new())
                                })
                        })),
                )
                .child(ErrorPresence::new().error(error)),
        )
    }
}
