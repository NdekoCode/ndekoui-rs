use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};

const CODE_LENGTH: usize = 4;
const HALF_CODE_LENGTH: usize = CODE_LENGTH / 2;

fn code_slot_label_of(index: usize) -> Option<String> {
    if index == 0 {
        return None;
    }
    let position = index + 1;
    Some(format!("Character {position} of {CODE_LENGTH}"))
}

#[component]
pub fn OtpFieldDemo() -> Element {
    rsx! {
        Field { class: "w-fit",
            FieldLabel { "Verification code" }
            OtpField { length: CODE_LENGTH,
                for index in 0..CODE_LENGTH {
                    if index == HALF_CODE_LENGTH {
                        OtpFieldSeparator {}
                    }
                    OtpFieldInput { aria_label: code_slot_label_of(index) }
                }
            }
            FieldDescription { "We sent it to lena@example.com" }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        OtpFieldDemo {}
    }
}
