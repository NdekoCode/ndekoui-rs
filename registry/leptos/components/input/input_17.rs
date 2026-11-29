use leptos::prelude::*;
use ndekoui_leptos::input::Input as InputPrimitive;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select_native::SelectNative;

const PROTOCOLS: [&str; 6] = [
    "https://", "http://", "ftp://", "sftp://", "ws://", "wss://",
];

const GROUP: &str = "w-full min-w-0 rounded-md border border-transparent bg-card text-base text-foreground shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 outline-none transition-[color,box-shadow,border-color] duration-150 selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground/75 md:text-[13px] dark:bg-foreground/[0.04] dark:ring-foreground/15 focus-visible:border-foreground/30 focus-visible:ring-[3px] focus-visible:ring-ring/25 dark:focus-visible:border-foreground/25 dark:focus-visible:ring-ring/25 aria-invalid:border-destructive/60 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 data-invalid:border-destructive/60 data-invalid:ring-destructive/20 dark:data-invalid:ring-destructive/40 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 flex h-8 items-stretch overflow-hidden focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:border-foreground/25 focus-within:ring-[3px]";

const BARE_INPUT: &str =
    "placeholder:text-muted-foreground/75 h-full min-w-0 flex-1 bg-transparent px-2.5 outline-none";

const BARE_SELECT: &str = "text-muted-foreground hover:text-foreground h-full w-fit rounded-none border-0 bg-transparent shadow-none ring-0 focus-visible:ring-0 dark:bg-transparent";

const SEPARATOR: &str = "bg-foreground/12 dark:bg-foreground/15 w-(--hairline) shrink-0";

fn protocol_of(protocol: &'static str) -> impl IntoView + use<> {
    view! { <option value=protocol>{protocol}</option> }
}

/// A protocol picked from a native select before the address.
#[component]
pub fn Input17() -> impl IntoView {
    let protocols = move || {
        let protocols = PROTOCOLS.into_iter().map(protocol_of);
        protocols.collect_view()
    };
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Server address"</FieldLabel>
            <div class=GROUP>
                <SelectNative class=BARE_SELECT attr:aria-label="Protocol">
                    {protocols}
                </SelectNative>
                <span class=SEPARATOR aria-hidden="true" />
                <InputPrimitive class=BARE_INPUT attr:placeholder="192.168.1.1" />
            </div>
        </Field>
    }
}
