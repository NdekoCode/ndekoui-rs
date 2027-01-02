use gpui::FocusHandle;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};

pub const CODE_LENGTH: usize = 6;

const SEPARATOR_AFTER: usize = 2;

pub fn code_problem_of(code: &str, expected: &str) -> Option<String> {
    let is_complete = code.len() == CODE_LENGTH;
    if !is_complete {
        return Some(format!("Enter the {CODE_LENGTH} digits"));
    }
    let is_right = code == expected;
    if !is_right {
        return Some("That code does not match. Check it and try again".to_string());
    }
    None
}

fn slot_label_of(index: usize) -> String {
    let position = index + 1;
    format!("Digit {position} of {CODE_LENGTH}")
}

fn focus_slot(slot: FocusHandle) {
    control::focus(&slot);
}

pub struct CodeField {
    key: Key,
    label: &'static str,
    value: Signal<String>,
    error: Signal<Option<String>>,
    read_only: bool,
    on_complete: EventHandler<()>,
}

component!(CodeField);

#[allow(dead_code)]
impl CodeField {
    #[track_caller]
    pub fn new(value: Signal<String>, error: Signal<Option<String>>) -> Self {
        Self {
            key: Key::here(),
            label: "Six-digit code",
            value,
            error,
            read_only: false,
            on_complete: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn on_complete(mut self, on_complete: impl Fn(()) + 'static) -> Self {
        self.on_complete = Callback::new(on_complete);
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
            on_complete,
            ..
        } = self;

        let has_error = error.read().is_some();
        let change = {
            let error = error.clone();
            let value = value.clone();
            move |next: String| {
                value.set(next);
                error.set(None);
            }
        };
        let complete = {
            let value = value.clone();
            move |next: String| {
                value.set(next);
                on_complete.call(());
            }
        };
        html::tag().child(
            Field::new()
                .look(Look::new().gap_0())
                .invalid(has_error)
                .child(FieldLabel::new().look(Look::new().mb_1p5()).child(label))
                .child(
                    OtpField::new()
                        .look(Look::new().gap_1p5().sm(|look| look.gap_2()))
                        .length(CODE_LENGTH)
                        .value(value())
                        .autocomplete("one-time-code")
                        .read_only(read_only)
                        .on_value_change(change)
                        .on_value_complete(complete)
                        .children((0..CODE_LENGTH).flat_map(|index| {
                            Roots::new()
                                .child(
                                    OtpFieldInput::new()
                                        .key(index)
                                        .look(Look::new().size_9().sm(|look| look.size_11()))
                                        .aria_label(slot_label_of(index))
                                        .when(index == 0, |slot| slot.on_mounted(focus_slot)),
                                )
                                .when(index == SEPARATOR_AFTER, |parent| {
                                    parent.child(OtpFieldSeparator::new())
                                })
                        })),
                )
                .child(ErrorPresence::new().error(error())),
        )
    }
}
