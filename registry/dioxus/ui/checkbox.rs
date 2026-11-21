use dioxus::prelude::*;
use ndekoui_dioxus::checkbox::{Checkbox as CheckboxPrimitive, CheckboxIndicator};
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, MinusIcon};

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
/// through `attributes`.
#[component]
pub fn Checkbox(
    #[props(into)] class: Option<String>,
    #[props(into)] id: Option<String>,
    checked: Option<bool>,
    #[props(default)] default_checked: bool,
    #[props(default)] indeterminate: bool,
    #[props(default)] disabled: bool,
    #[props(default)] read_only: bool,
    #[props(default)] required: bool,
    #[props(into)] name: Option<String>,
    #[props(into)] value: Option<String>,
    on_checked_change: Option<EventHandler<bool>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CHECKBOX, CHECKBOX_STATES, CHECKED_FILL, &caller_classes]);

    rsx! {
        CheckboxPrimitive {
            class: classes,
            id,
            checked,
            default_checked,
            indeterminate,
            disabled,
            read_only,
            required,
            name,
            value,
            on_checked_change,
            attributes,
            "data-slot": "checkbox",
            CheckboxIndicator { class: MARK, "data-slot": "checkbox-indicator",
                CheckIcon { stroke_width: GLYPH_STROKE, class: CHECK_GLYPH }
                MinusIcon { stroke_width: GLYPH_STROKE, class: MINUS_GLYPH }
            }
        }
    }
}
