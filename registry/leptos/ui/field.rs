use leptos::prelude::*;
use ndekoui_leptos::cn;
pub use ndekoui_leptos::field::{DescriptionElement, ErrorMatch, ValidationMode};
use ndekoui_leptos::field::{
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
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] validation_mode: Signal<ValidationMode>,
    #[prop(into, optional)] validation_debounce_time: Signal<u32>,
    #[prop(into, optional)] validate: Option<Callback<String, Vec<String>>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[FIELD, &caller_classes])
    });

    view! {
        <FieldPrimitive
            class=classes
            disabled=disabled
            invalid=invalid
            validation_mode=validation_mode
            validation_debounce_time=validation_debounce_time
            nostrip:validate=validate
            attr:data-slot="field"
        >
            {children.map(|children| children())}
        </FieldPrimitive>
    }
}

#[component]
pub fn FieldLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: Option<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[LABEL_RECIPE, &caller_classes])
    });

    view! {
        <FieldLabelPrimitive class=classes nostrip:id=id attr:data-slot="field-label">
            {children.map(|children| children())}
        </FieldLabelPrimitive>
    }
}

#[component]
pub fn FieldDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: Option<String>,
    #[prop(optional)] element: DescriptionElement,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[DESCRIPTION, &caller_classes])
    });

    view! {
        <FieldDescriptionPrimitive
            class=classes
            nostrip:id=id
            element=element
            attr:data-slot="field-description"
        >
            {children.map(|children| children())}
        </FieldDescriptionPrimitive>
    }
}

#[component]
pub fn FieldError(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: Option<String>,
    #[prop(optional)] matching: ErrorMatch,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ERROR, ERROR_MOTION, &caller_classes])
    });

    let Some(children) = children else {
        return view! {
            <FieldErrorPrimitive
                class=classes
                nostrip:id=id
                matching=matching
                attr:data-slot="field-error"
            />
        }
        .into_any();
    };

    view! {
        <FieldErrorPrimitive
            class=classes
            nostrip:id=id
            matching=matching
            attr:data-slot="field-error"
        >
            {children()}
        </FieldErrorPrimitive>
    }
    .into_any()
}
