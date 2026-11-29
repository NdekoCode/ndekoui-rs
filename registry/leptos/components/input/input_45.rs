use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};

const CODE_LENGTH: i32 = 6;

const FIRST_GROUP: [usize; 3] = [0, 1, 2];

const SECOND_GROUP: [usize; 3] = [3, 4, 5];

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

#[component]
fn SlotGroup(slots: &'static [usize]) -> impl IntoView {
    let slots = slots.iter().copied().map(index_of);
    let slots = slots.collect_view();
    view! { <div class="flex">{slots}</div> }
}

/// Six code slots in two joined groups of three.
#[component]
pub fn Input45() -> impl IntoView {
    let number_value = usize::try_from(CODE_LENGTH).unwrap_or_default();
    let slots = &FIRST_GROUP;
    let slots_2 = &SECOND_GROUP;
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Verification code"</FieldLabel>
            <OtpField length=number_value class="gap-3">
                <SlotGroup slots=slots />
                <OtpFieldSeparator />
                <SlotGroup slots=slots_2 />
            </OtpField>
        </Field>
    }
}
