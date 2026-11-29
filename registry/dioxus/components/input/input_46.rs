use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput};

const CODE_LENGTH: i32 = 4;

const SLOTS: [usize; 4] = [0, 1, 2, 3];

fn slot_label_of(index: i32) -> Option<String> {
    if index == 0 {
        return None;
    }
    let position = index + 1;
    Some(format!("Character {position} of {}", CODE_LENGTH))
}

/// Four separate code slots.
#[component]
pub fn Input46() -> Element {
    let number_value = usize::try_from(CODE_LENGTH).unwrap_or_default();
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Verification code" }
            OtpField { length: number_value,
                for index in SLOTS.into_iter() {
                    OtpFieldInput {
                        key: "{index}",
                        aria_label: slot_label_of(index as i32),
                    }
                }
            }
        }
    }
}
