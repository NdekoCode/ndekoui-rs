use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};

pub const CODE_LENGTH: usize = 6;

const SEPARATOR_AFTER: usize = 2;

const FOCUS_FIRST_SLOT: &str = "document.getElementById(__ID__)?.querySelector('input')?.focus()";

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

fn focus_first_slot(field_id: &str) {
    let id = format!("{field_id:?}");
    let script = FOCUS_FIRST_SLOT.replace("__ID__", &id);
    document::eval(&script);
}

#[component]
pub fn CodeField(
    #[props(default = "Six-digit code")] label: &'static str,
    mut value: Signal<String>,
    mut error: Signal<Option<String>>,
    #[props(default)] read_only: bool,
    on_complete: EventHandler<()>,
) -> Element {
    let field_id = use_id();
    let focused_id = field_id.clone();
    let has_error = error.read().is_some();
    let change = move |next: String| {
        value.set(next);
        error.set(None);
    };
    let complete = move |next: String| {
        value.set(next);
        on_complete.call(());
    };
    rsx! {
        div {
            id: "{field_id}",
            onmounted: move |_| focus_first_slot(&focused_id),
            Field { invalid: has_error, class: "gap-0",
                FieldLabel { class: "mb-1.5", "{label}" }
                OtpField {
                    length: CODE_LENGTH,
                    value: value(),
                    autocomplete: "one-time-code",
                    read_only,
                    on_value_change: change,
                    on_value_complete: complete,
                    class: "gap-1.5 sm:gap-2",
                    for index in 0..CODE_LENGTH {
                        OtpFieldInput {
                            key: "{index}",
                            aria_label: slot_label_of(index),
                            class: "size-9 sm:size-11",
                        }
                        if index == SEPARATOR_AFTER {
                            OtpFieldSeparator {}
                        }
                    }
                }
                ErrorPresence { error: error() }
            }
        }
    }
}
