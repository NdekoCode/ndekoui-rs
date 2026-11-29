use leptos::prelude::*;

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

fn index_of(index: usize) -> impl IntoView + use<> {
    let aria_label = slot_label_of(index as i32);
    view! { <OtpFieldInput class=JOINED_SLOT aria_label=aria_label /> }
}

/// Four code slots joined into one control.
#[component]
pub fn Input44() -> impl IntoView {
    let slots = move || {
        let slots = SLOTS.into_iter().map(index_of);
        slots.collect_view()
    };
    let number_value = usize::try_from(CODE_LENGTH).unwrap_or_default();
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Verification code"</FieldLabel>
            <OtpField length=number_value class="gap-0">{slots}</OtpField>
        </Field>
    }
}
