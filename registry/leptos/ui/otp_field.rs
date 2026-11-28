use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::otp_field::{
    OtpField as OtpFieldPrimitive, OtpFieldInput as OtpFieldInputPrimitive,
};
use ndekoui_leptos::separator::Separator as SeparatorPrimitive;

pub use ndekoui_leptos::otp_field::OtpValidation;

use crate::components::lib::recipes::CONTROL_RECIPE;

const OTP_FIELD: &str = "flex items-center gap-2";

const OTP_FIELD_INPUT: &str =
    "size-10 p-0 text-center text-base font-medium tabular-nums md:text-base";

const OTP_FIELD_SEPARATOR: &str = "bg-foreground/20 h-0.5 w-2 rounded-full";

/// A one-time code in a row of one-character slots. Typing moves on to the
/// next slot, and a paste fills the slots from the one it lands in. Its
/// other attributes reach the `<div>` around the slots through `attr:`.
#[component]
pub fn OtpField(
    length: usize,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] default_value: Option<String>,
    #[prop(into, optional)] validation_type: Signal<OtpValidation>,
    #[prop(into, optional)] normalize_value: Option<Callback<String, String>>,
    #[prop(into, optional)] input_mode: MaybeProp<String>,
    #[prop(into, optional)] autocomplete: MaybeProp<String>,
    #[prop(into, optional)] mask: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] read_only: Signal<bool>,
    #[prop(into, optional)] required: Signal<bool>,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] form: MaybeProp<String>,
    #[prop(optional)] auto_submit: bool,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] on_value_complete: Option<Callback<String>>,
    #[prop(into, optional)] on_value_invalid: Option<Callback<String>>,
    #[prop(into, optional)] aria_labelledby: MaybeProp<String>,
    #[prop(into, optional)] aria_describedby: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[OTP_FIELD, &caller_classes])
    });

    view! {
        <OtpFieldPrimitive
            length=length
            class=classes
            id=id
            value=value
            nostrip:default_value=default_value
            validation_type=validation_type
            nostrip:normalize_value=normalize_value
            input_mode=input_mode
            autocomplete=autocomplete
            mask=mask
            disabled=disabled
            read_only=read_only
            required=required
            name=name
            form=form
            auto_submit=auto_submit
            nostrip:on_value_change=on_value_change
            nostrip:on_value_complete=on_value_complete
            nostrip:on_value_invalid=on_value_invalid
            aria_labelledby=aria_labelledby
            aria_describedby=aria_describedby
            attr:data-slot="otp-field"
        >
            {children()}
        </OtpFieldPrimitive>
    }
}

/// One slot of an OTP field, on the shared control recipe. Name every slot
/// but the first, which the field's label names, with `aria_label`. Its
/// other attributes reach the `<input>` through `attr:`.
#[component]
pub fn OtpFieldInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] aria_labelledby: MaybeProp<String>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CONTROL_RECIPE, OTP_FIELD_INPUT, &caller_classes])
    });

    view! {
        <OtpFieldInputPrimitive
            class=classes
            aria_label=aria_label
            aria_labelledby=aria_labelledby
            attr:data-slot="otp-field-input"
        />
    }
}

/// The short dash between two groups of slots. Its other attributes reach
/// the `<div>` through `attr:`.
#[component]
pub fn OtpFieldSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[OTP_FIELD_SEPARATOR, &caller_classes])
    });

    view! { <SeparatorPrimitive class=classes attr:data-slot="otp-field-separator" /> }
}
