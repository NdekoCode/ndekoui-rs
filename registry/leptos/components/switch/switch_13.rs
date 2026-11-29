use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{MoonIcon, SunIcon};
use ndekoui_leptos::switch::{Switch as SwitchRootPrimitive, SwitchThumb as SwitchThumbPrimitive};

const TRACK: &str = concat!(
    "group/switch relative inline-grid h-8 shrink-0 cursor-pointer grid-cols-2 items-center rounded-full bg-foreground/15 p-0.5 outline-none transition-colors duration-200 ",
    "data-checked:bg-primary focus-visible:ring-[3px] focus-visible:ring-ring/25 data-disabled:cursor-not-allowed data-disabled:opacity-50",
);

const THUMB: &str = concat!(
    "pointer-events-none absolute inset-y-0.5 start-0.5 w-[calc(50%-2px)] rounded-full bg-white shadow-[0_1px_2px_rgb(0_0_0/0.2),0_0_0_var(--hairline)_rgb(0_0_0/0.04)] ",
    "transition-[translate] duration-300 ease-(--ease-out-quint) data-checked:translate-x-full",
);

const STATE_ICON: &str = "pointer-events-none flex h-full w-9 items-center justify-center transition-opacity duration-200";

/// A wide switch that shows the current mode on the free half.
#[component]
pub fn Switch13() -> impl IntoView {
    let class = cn(&[
        STATE_ICON,
        "text-primary-foreground opacity-0 group-data-checked/switch:opacity-100",
    ]);
    let class_2 = cn(&[
        STATE_ICON,
        "text-muted-foreground group-data-checked/switch:opacity-0",
    ]);
    view! {
        <SwitchRootPrimitive default_checked=true attr:aria-label="Dark mode" class=TRACK>
            <SwitchThumbPrimitive class=THUMB />
            <span class=class>
                <MoonIcon />
            </span>
            <span class=class_2>
                <SunIcon />
            </span>
        </SwitchRootPrimitive>
    }
}
