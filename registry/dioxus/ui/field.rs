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
