use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};

pub const CODE_LENGTH: usize = 6;

const SEPARATOR_AFTER: usize = 2;

const FOCUS_FIRST_SLOT: &str = "document.getElementById(__ID__)?.querySelector('input')?.focus()";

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
    #[props(into)] label: String,
    value: String,
    error: Option<String>,
    #[props(default)] read_only: bool,
    #[props(default)] auto_focus: bool,
    on_value_change: EventHandler<String>,
    on_value_complete: EventHandler<String>,
) -> Element {
    let field_id = use_id();
    let focused_id = field_id.clone();
    let has_error = error.is_some();
    let focus_field = move |_: MountedEvent| {
        if auto_focus {
            focus_first_slot(&focused_id);
        }
    };
    rsx! {
        div { id: "{field_id}", onmounted: focus_field,
            Field { invalid: has_error, class: "gap-0",
                FieldLabel { class: "mb-1.5", "{label}" }
                OtpField {
                    length: CODE_LENGTH,
                    value,
                    autocomplete: "one-time-code",
                    read_only,
                    on_value_change: move |text: String| on_value_change.call(text),
                    on_value_complete: move |text: String| on_value_complete.call(text),
                    class: "justify-between gap-1.5 sm:gap-2",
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
                ErrorPresence { error }
            }
        }
    }
}
