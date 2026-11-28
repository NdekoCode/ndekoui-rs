//! The OTP field's demo, as `app/kit/_demos/forms-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};

const CODE_LENGTH: usize = 4;
const HALF_CODE_LENGTH: usize = CODE_LENGTH / 2;

/// The name of a slot: the field's label names the first, so it has none.
fn code_slot_label_of(index: usize) -> Option<String> {
    if index == 0 {
        return None;
    }
    let position = index + 1;
    Some(format!("Character {position} of {CODE_LENGTH}"))
}

/// A four-character verification code under its label.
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

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        OtpFieldDemo {}
    }
}
