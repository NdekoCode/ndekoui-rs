use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{MoonIcon, SunIcon};
use ndekoui_leptos::switch::{Switch as SwitchRootPrimitive, SwitchThumb as SwitchThumbPrimitive};

const TRACK: &str = concat!(
    "group/switch relative inline-grid h-8 shrink-0 cursor-pointer grid-cols-2 items-center rounded-full bg-foreground/[0.05] p-0.5 outline-none ",
    "focus-visible:ring-[3px] focus-visible:ring-ring/25 data-disabled:cursor-not-allowed data-disabled:opacity-50",
);

const THUMB: &str = concat!(
    "pointer-events-none absolute inset-y-0.5 start-0.5 w-[calc(50%-2px)] rounded-full bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 ",
    "transition-[translate] duration-300 ease-(--ease-out-quint) data-checked:translate-x-full ",
    "dark:bg-foreground/[0.09] dark:ring-foreground/15",
);

const OPTION: &str = "pointer-events-none relative flex h-full w-9 items-center justify-center text-muted-foreground transition-colors duration-200";

/// A wide track whose raised half slides under the chosen icon.
#[component]
pub fn Switch12() -> impl IntoView {
    let class = cn(&[OPTION, "group-data-unchecked/switch:text-foreground"]);
    let class_2 = cn(&[OPTION, "group-data-checked/switch:text-foreground"]);
    view! {
        <SwitchRootPrimitive default_checked=true attr:aria-label="Dark mode" class=TRACK>
            <SwitchThumbPrimitive class=THUMB />
            <span class=class>
                <SunIcon />
            </span>
            <span class=class_2>
                <MoonIcon />
            </span>
        </SwitchRootPrimitive>
    }
}
