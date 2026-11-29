use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::switch::{Switch as SwitchRootPrimitive, SwitchThumb as SwitchThumbPrimitive};

const TRACK: &str = concat!(
    "group/switch relative inline-grid h-8 shrink-0 cursor-pointer grid-cols-2 items-center rounded-lg bg-foreground/15 p-0.5 outline-none transition-colors duration-200 ",
    "data-checked:bg-primary focus-visible:ring-[3px] focus-visible:ring-ring/25 data-disabled:cursor-not-allowed data-disabled:opacity-50",
);

const THUMB: &str = concat!(
    "pointer-events-none absolute inset-y-0.5 start-0.5 w-[calc(50%-2px)] rounded-md bg-white shadow-[0_1px_2px_rgb(0_0_0/0.2),0_0_0_var(--hairline)_rgb(0_0_0/0.04)] ",
    "transition-[translate] duration-300 ease-(--ease-out-quint) data-checked:translate-x-full",
);

const STATE_TEXT: &str = "pointer-events-none flex h-full w-9 items-center justify-center text-[11px] font-medium uppercase transition-opacity duration-200";

/// A wide rounded square switch that reads On or Off on the free half.
#[component]
pub fn Switch14() -> impl IntoView {
    let class = cn(&[
        STATE_TEXT,
        "text-primary-foreground opacity-0 group-data-checked/switch:opacity-100",
    ]);
    let class_2 = cn(&[
        STATE_TEXT,
        "text-muted-foreground group-data-checked/switch:opacity-0",
    ]);
    view! {
        <SwitchRootPrimitive default_checked=true attr:aria-label="Auto-renew" class=TRACK>
            <SwitchThumbPrimitive class=THUMB />
            <span aria-hidden="true" class=class>"On"</span>
            <span aria-hidden="true" class=class_2>"Off"</span>
        </SwitchRootPrimitive>
    }
}
