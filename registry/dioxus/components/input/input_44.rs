use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput};

const CODE_LENGTH: i32 = 4;

const SLOTS: [usize; 4] = [0, 1, 2, 3];

const JOINED_SLOT: &str = "rounded-none first:rounded-s-md last:rounded-e-md focus-visible:z-10";

fn slot_label_of(index: i32) -> Option<String> {
    if index == 0 {
        return None;
    }
    let position = index + 1;
    Some(format!("Character {position} of {}", CODE_LENGTH))
}

/// Four code slots joined into one control.
#[component]
pub fn Input44() -> Element {
    let number_value = usize::try_from(CODE_LENGTH).unwrap_or_default();
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Verification code" }
            OtpField { length: number_value, class: "gap-0",
                for index in SLOTS.into_iter() {
                    OtpFieldInput {
                        key: "{index}",
                        class: JOINED_SLOT,
                        aria_label: slot_label_of(index as i32),
                    }
                }
            }
        }
    }
}
