use leptos::prelude::*;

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

fn code_slot(index: usize) -> impl IntoView {
    let starts_second_half = index == HALF_CODE_LENGTH;
    let separator = starts_second_half.then(|| view! { <OtpFieldSeparator /> });
    let label = code_slot_label_of(index);
    view! {
        {separator}
        <OtpFieldInput aria_label=label />
    }
}

#[component]
pub fn OtpFieldDemo() -> impl IntoView {
    view! {
        <Field class="w-fit">
            <FieldLabel>"Verification code"</FieldLabel>
            <OtpField length=CODE_LENGTH>
                {(0..CODE_LENGTH).map(code_slot).collect_view()}
            </OtpField>
            <FieldDescription>"We sent it to lena@example.com"</FieldDescription>
        </Field>
    }
}

pub fn render() -> AnyView {
    view! { <OtpFieldDemo /> }.into_any()
}
