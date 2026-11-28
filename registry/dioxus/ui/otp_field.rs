use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::otp_field::{
    OtpField as OtpFieldPrimitive, OtpFieldInput as OtpFieldInputPrimitive,
};
use ndekoui_dioxus::separator::Separator as SeparatorPrimitive;

pub use ndekoui_dioxus::otp_field::OtpValidation;

use crate::components::lib::recipes::CONTROL_RECIPE;

const OTP_FIELD: &str = "flex items-center gap-2";

const OTP_FIELD_INPUT: &str =
    "size-10 p-0 text-center text-base font-medium tabular-nums md:text-base";

const OTP_FIELD_SEPARATOR: &str = "bg-foreground/20 h-0.5 w-2 rounded-full";

/// A one-time code in a row of one-character slots. Typing moves on to the
/// next slot, and Backspace back. Its other attributes reach the `<div>`
/// around the slots through `attributes`.
#[component]
pub fn OtpField(
    length: usize,
    #[props(into)] class: Option<String>,
    #[props(into)] id: Option<String>,
    #[props(into)] value: Option<String>,
    #[props(into)] default_value: Option<String>,
    #[props(default)] validation_type: OtpValidation,
    normalize_value: Option<Callback<String, String>>,
    #[props(into)] input_mode: Option<String>,
    #[props(into)] autocomplete: Option<String>,
    #[props(default)] mask: bool,
    #[props(default)] disabled: bool,
    #[props(default)] read_only: bool,
    #[props(default)] required: bool,
    #[props(into)] name: Option<String>,
    #[props(into)] form: Option<String>,
    #[props(default)] auto_submit: bool,
    on_value_change: Option<EventHandler<String>>,
    on_value_complete: Option<EventHandler<String>>,
    on_value_invalid: Option<EventHandler<String>>,
    #[props(into)] aria_labelledby: Option<String>,
    #[props(into)] aria_describedby: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[OTP_FIELD, &caller_classes]);

    rsx! {
        OtpFieldPrimitive {
            length,
            class: classes,
            id,
            value,
            default_value,
            validation_type,
            normalize_value,
            input_mode,
            autocomplete,
            mask,
            disabled,
            read_only,
            required,
            name,
            form,
            auto_submit,
            on_value_change,
            on_value_complete,
            on_value_invalid,
            aria_labelledby,
            aria_describedby,
            attributes,
            "data-slot": "otp-field",
            {children}
        }
    }
}

/// One slot of an OTP field, on the shared control recipe. Name every slot
/// but the first, which the field's label names, with `aria_label`. Its
/// other attributes reach the `<input>` through `attributes`.
#[component]
pub fn OtpFieldInput(
    #[props(into)] class: Option<String>,
    #[props(into)] aria_label: Option<String>,
    #[props(into)] aria_labelledby: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CONTROL_RECIPE, OTP_FIELD_INPUT, &caller_classes]);

    rsx! {
        OtpFieldInputPrimitive {
            class: classes,
            aria_label,
            aria_labelledby,
            attributes,
            "data-slot": "otp-field-input",
        }
    }
}

/// The short dash between two groups of slots. Its other attributes reach
/// the `<div>` through `attributes`.
#[component]
pub fn OtpFieldSeparator(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[OTP_FIELD_SEPARATOR, &caller_classes]);

    rsx! {
        SeparatorPrimitive {
            class: classes,
            attributes,
            "data-slot": "otp-field-separator",
        }
    }
}
