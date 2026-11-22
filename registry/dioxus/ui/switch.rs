use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::switch::{Switch as SwitchPrimitive, SwitchThumb};

const SWITCH: &str = "group/switch peer bg-foreground/15 inline-flex h-5 w-8 shrink-0 cursor-pointer items-center rounded-full p-0.5 transition-colors duration-200 outline-none";

const SWITCH_STATES: &str = "focus-visible:ring-ring/25 data-checked:bg-primary dark:bg-foreground/20 dark:data-checked:bg-primary focus-visible:ring-[3px] data-disabled:cursor-not-allowed data-disabled:opacity-50";

const THUMB: &str = "pointer-events-none block h-4 w-4 rounded-full bg-white shadow-[0_1px_2px_rgb(0_0_0/0.2),0_0_0_var(--hairline)_rgb(0_0_0/0.04)] transition-[translate,width] duration-200 ease-(--ease-out-strong) group-active/switch:w-5 data-checked:translate-x-3 group-active/switch:data-checked:translate-x-2 rtl:data-checked:-translate-x-3 rtl:group-active/switch:data-checked:-translate-x-2";

/// A pill the user turns on or off, filled with the primary colour while
/// on. Its white thumb slides across, and stretches while it is pressed. Its
/// other attributes reach the `<span>` through `attributes`.
#[component]
pub fn Switch(
    #[props(into)] class: Option<String>,
    #[props(into)] id: Option<String>,
    checked: Option<bool>,
    #[props(default)] default_checked: bool,
    #[props(default)] disabled: bool,
    #[props(default)] read_only: bool,
    #[props(default)] required: bool,
    #[props(into)] name: Option<String>,
    #[props(into)] value: Option<String>,
    on_checked_change: Option<EventHandler<bool>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SWITCH, SWITCH_STATES, &caller_classes]);

    rsx! {
        SwitchPrimitive {
            class: classes,
            id,
            checked,
            default_checked,
            disabled,
            read_only,
            required,
            name,
            value,
            on_checked_change,
            attributes,
            "data-slot": "switch",
            SwitchThumb { class: THUMB, "data-slot": "switch-thumb" }
        }
    }
}
