use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::switch::{Switch as SwitchPrimitive, SwitchThumb};

const SWITCH: &str = "group/switch peer bg-foreground/15 inline-flex h-5 w-8 shrink-0 cursor-pointer items-center rounded-full p-0.5 transition-colors duration-200 outline-none";

const SWITCH_STATES: &str = "focus-visible:ring-ring/25 data-checked:bg-primary dark:bg-foreground/20 dark:data-checked:bg-primary focus-visible:ring-[3px] data-disabled:cursor-not-allowed data-disabled:opacity-50";

const THUMB: &str = "pointer-events-none block h-4 w-4 rounded-full bg-white shadow-[0_1px_2px_rgb(0_0_0/0.2),0_0_0_var(--hairline)_rgb(0_0_0/0.04)] transition-[translate,width] duration-200 ease-(--ease-out-strong) group-active/switch:w-5 data-checked:translate-x-3 group-active/switch:data-checked:translate-x-2 rtl:data-checked:-translate-x-3 rtl:group-active/switch:data-checked:-translate-x-2";

/// A pill the user turns on or off, filled with the primary colour while
/// on. Its white thumb slides across, and stretches while it is pressed. Its
/// other attributes reach the `<span>` through `attr:`.
#[component]
pub fn Switch(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] checked: MaybeProp<bool>,
    #[prop(optional)] default_checked: bool,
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
        cn(&[SWITCH, SWITCH_STATES, &caller_classes])
    });

    view! {
        <SwitchPrimitive
            class=classes
            id=id
            checked=checked
            default_checked=default_checked
            disabled=disabled
            read_only=read_only
            required=required
            name=name
            value=value
            nostrip:on_checked_change=on_checked_change
            attr:data-slot="switch"
        >
            <SwitchThumb class=THUMB attr:data-slot="switch-thumb" />
        </SwitchPrimitive>
    }
}
