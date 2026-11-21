use leptos::prelude::*;
use ndekoui_leptos::checkbox::{Checkbox as CheckboxPrimitive, CheckboxIndicator};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, MinusIcon};

const CHECKBOX: &str = "peer bg-card hairline-ring ring-foreground/20 inline-flex size-4 shrink-0 cursor-pointer items-center justify-center rounded-[4px] shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[background-color,box-shadow] duration-150 outline-none";

const CHECKBOX_STATES: &str = "focus-visible:ring-ring/25 data-invalid:ring-destructive/50 dark:bg-foreground/[0.04] dark:ring-foreground/25 focus-visible:ring-[3px] data-disabled:cursor-not-allowed data-disabled:opacity-50";

const CHECKED_FILL: &str = "data-checked:bg-primary data-checked:text-primary-foreground data-indeterminate:bg-primary data-indeterminate:text-primary-foreground data-checked:ring-(--ring-color) data-indeterminate:ring-(--ring-color) dark:data-checked:bg-primary dark:data-indeterminate:bg-primary dark:data-checked:ring-(--ring-color) dark:data-indeterminate:ring-(--ring-color) dark:focus-visible:ring-ring/25 [--ring-color:color-mix(in_oklab,black_15%,var(--primary))] dark:[--ring-color:color-mix(in_oklab,white_15%,var(--primary))]";

const MARK: &str = "relative flex items-center justify-center transition-[scale,opacity] duration-150 ease-(--ease-out-strong) data-starting-style:scale-60 data-starting-style:opacity-0 data-ending-style:scale-60 data-ending-style:opacity-0 data-ending-style:duration-100";

const CHECK_GLYPH: &str = "size-3 transition-[scale,opacity] duration-150 ease-(--ease-out-strong) in-data-indeterminate:scale-60 in-data-indeterminate:opacity-0";

const MINUS_GLYPH: &str = "absolute size-3 scale-60 opacity-0 transition-[scale,opacity] duration-150 ease-(--ease-out-strong) in-data-indeterminate:scale-100 in-data-indeterminate:opacity-100";

const GLYPH_STROKE: f64 = 2.5;

/// A box the user ticks or clears, filled with the primary colour while
/// ticked or indeterminate. Its check pops in and out, and a dash takes its
/// place while indeterminate. Its other attributes reach the `<span>`
/// through `attr:`.
#[component]
pub fn Checkbox(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] checked: MaybeProp<bool>,
    #[prop(optional)] default_checked: bool,
    #[prop(into, optional)] indeterminate: Signal<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] read_only: Signal<bool>,
    #[prop(into, optional)] required: Signal<bool>,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] on_checked_change: Option<Callback<bool>>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CHECKBOX, CHECKBOX_STATES, CHECKED_FILL, &caller_classes])
    });

    view! {
        <CheckboxPrimitive
            class=classes
            id=id
            checked=checked
            default_checked=default_checked
            indeterminate=indeterminate
            disabled=disabled
            read_only=read_only
            required=required
            name=name
            value=value
            nostrip:on_checked_change=on_checked_change
            attr:data-slot="checkbox"
        >
            <CheckboxIndicator class=MARK attr:data-slot="checkbox-indicator">
                <CheckIcon stroke_width=GLYPH_STROKE class=CHECK_GLYPH />
                <MinusIcon stroke_width=GLYPH_STROKE class=MINUS_GLYPH />
            </CheckboxIndicator>
        </CheckboxPrimitive>
    }
}
