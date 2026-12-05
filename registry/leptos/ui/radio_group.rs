use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::radio_group::{
    Radio as RadioPrimitive, RadioGroup as RadioGroupPrimitive, RadioIndicator,
};

const RADIO_GROUP: &str = "grid gap-3";

const CHECKED_FILL: &str = "data-checked:bg-primary data-checked:ring-(--ring-color) dark:data-checked:bg-primary dark:data-checked:ring-(--ring-color) dark:focus-visible:ring-ring/25 [--ring-color:color-mix(in_oklab,black_15%,var(--primary))] dark:[--ring-color:color-mix(in_oklab,white_15%,var(--primary))]";

const ITEM: &str = "peer bg-card hairline-ring ring-foreground/20 inline-flex size-4 shrink-0 cursor-pointer items-center justify-center rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[background-color,box-shadow] duration-150 outline-none";

const ITEM_STATES: &str = "focus-visible:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/25 focus-visible:ring-[3px] data-disabled:cursor-not-allowed data-disabled:opacity-50";

const INDICATOR: &str = "size-1.5 rounded-full bg-white transition-[scale,opacity] duration-150 ease-(--ease-out-strong) data-ending-style:scale-60 data-ending-style:opacity-0 data-ending-style:duration-100 data-starting-style:scale-60 data-starting-style:opacity-0";

/// A column of radios that share one value. The arrow keys move between
/// them and pick the one they reach. Its other attributes reach the
/// `<div>` through `attr:`.
#[component]
pub fn RadioGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] default_value: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] read_only: Signal<bool>,
    #[prop(into, optional)] required: Signal<bool>,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    /// Runs when the pointer leaves the group.
    #[prop(into, optional)]
    on_mouse_leave: Option<Callback<ev::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[RADIO_GROUP, &caller_classes])
    });
    let leave = move |event: ev::MouseEvent| {
        let Some(on_mouse_leave) = on_mouse_leave else {
            return;
        };
        on_mouse_leave.run(event);
    };

    view! {
        <RadioGroupPrimitive
            class=classes
            value=value
            default_value=default_value
            disabled=disabled
            read_only=read_only
            required=required
            name=name
            nostrip:on_value_change=on_value_change
            attr:data-slot="radio-group"
            on:mouseleave=leave
        >
            {children()}
        </RadioGroupPrimitive>
    }
}

/// One radio of a `RadioGroup`: a small ring that fills with the primary
/// colour, around a white dot that scales in, once picked. Its other
/// attributes reach the `<span>` through `attr:`.
#[component]
pub fn RadioGroupItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] read_only: Signal<bool>,
    #[prop(into, optional)] required: Signal<bool>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ITEM, ITEM_STATES, CHECKED_FILL, &caller_classes])
    });

    view! {
        <RadioPrimitive
            class=classes
            value=value
            id=id
            disabled=disabled
            read_only=read_only
            required=required
            attr:data-slot="radio-group-item"
        >
            <RadioIndicator class=INDICATOR attr:data-slot="radio-group-indicator" />
        </RadioPrimitive>
    }
}
