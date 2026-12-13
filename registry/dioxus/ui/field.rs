use dioxus::prelude::*;
use ndekoui_dioxus::cn;
pub use ndekoui_dioxus::field::{DescriptionElement, ErrorMatch, ValidationMode};
use ndekoui_dioxus::field::{
    Field as FieldPrimitive, FieldDescription as FieldDescriptionPrimitive,
    FieldError as FieldErrorPrimitive, FieldLabel as FieldLabelPrimitive,
};

use crate::components::ui::label::LABEL_RECIPE;

const FIELD: &str = "group flex flex-col gap-1.5";

const DESCRIPTION: &str = "text-muted-foreground text-xs";

const ERROR: &str = "text-destructive-ink text-xs";

const ERROR_MOTION: &str = "transition-[opacity,translate] duration-200 ease-(--ease-out-strong) data-ending-style:opacity-0 data-ending-style:duration-150 data-starting-style:-translate-y-0.5 data-starting-style:opacity-0";

/// A field: a label, a control such as an `Input`, and the messages that
/// describe it, stacked, which the field ties together and validates. A
/// disabled field fades its label. Its other attributes reach the `<div>`
/// through `attributes`.
#[component]
pub fn Field(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] invalid: bool,
    #[props(default)] validation_mode: ValidationMode,
    #[props(default)] validation_debounce_time: u32,
    validate: Option<Callback<String, Vec<String>>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[FIELD, &caller_classes]);

    rsx! {
        FieldPrimitive {
            class: classes,
            disabled,
            invalid,
            validation_mode,
            validation_debounce_time,
            validate,
            attributes,
            "data-slot": "field",
            {children}
        }
    }
}

/// The field's label, on the label's recipe, pointing at its control. Its
/// other attributes reach the `<label>` through `attributes`.
#[component]
pub fn FieldLabel(
    #[props(into)] class: Option<String>,
    #[props(into)] id: Option<String>,
    #[props(extends = GlobalAttributes, extends = label)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[LABEL_RECIPE, &caller_classes]);

    rsx! {
        FieldLabelPrimitive {
            class: classes,
            id,
            attributes,
            "data-slot": "field-label",
            {children}
        }
    }
}

/// A hint under the field's control, in small muted text, which describes
/// the control: a `<p>`, or a `<div>` with `DescriptionElement::Div` for a
/// hint made of blocks such as a list. Its other attributes reach the
/// element through `attributes`.
#[component]
pub fn FieldDescription(
    #[props(into)] class: Option<String>,
    #[props(into)] id: Option<String>,
    #[props(default)] element: DescriptionElement,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[DESCRIPTION, &caller_classes]);

    rsx! {
        FieldDescriptionPrimitive {
            class: classes,
            id,
            element,
            attributes,
            "data-slot": "field-description",
            {children}
        }
    }
}

/// The field's error, in small red text, drawn while the field's
/// validation failed, or as `matching` says: `ErrorMatch::Always` for a
/// field the caller marks invalid. It fades in from just above and fades
/// out. Without children, it shows the validation's message. Its other
/// attributes reach the `<div>` through `attributes`.
#[component]
pub fn FieldError(
    #[props(into)] class: Option<String>,
    #[props(into)] id: Option<String>,
    #[props(default)] matching: ErrorMatch,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ERROR, ERROR_MOTION, &caller_classes]);

    rsx! {
        FieldErrorPrimitive {
            class: classes,
            id,
            matching,
            attributes,
            "data-slot": "field-error",
            children,
        }
    }
}
