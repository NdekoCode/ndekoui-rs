use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::textarea::Textarea;

const FLOATING_LABEL: &str = concat!(
    "pointer-events-none absolute start-1.5 top-0 z-10 origin-left px-1 text-[13px] leading-5 text-muted-foreground ",
    "translate-y-2 transition-[translate,scale,color] duration-150 ease-(--ease-standard) ",
    "group-focus-within:-translate-y-1/2 group-focus-within:scale-[0.85] group-focus-within:bg-card group-focus-within:text-foreground ",
    "has-[+textarea:not(:placeholder-shown)]:-translate-y-1/2 has-[+textarea:not(:placeholder-shown)]:scale-[0.85] ",
    "has-[+textarea:not(:placeholder-shown)]:bg-card has-[+textarea:not(:placeholder-shown)]:text-foreground",
);

/// A label that rises to the top edge on focus or once filled.
#[component]
pub fn Textarea14() -> Element {
    let id = use_id();
    rsx! {
        div { class: "group relative w-full max-w-xs",
            label { r#for: "{id}", class: FLOATING_LABEL, "Describe the issue" }
            Textarea { id: "{id}", placeholder: " " }
        }
    }
}
