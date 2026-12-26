use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;

const CHIP: &str = "bg-foreground/[0.03] flex items-center gap-3 rounded-lg py-2 pr-2 pl-3";

#[component]
pub fn AccountChip(
    #[props(into)] name: String,
    #[props(into)] email: String,
    children: Element,
) -> Element {
    rsx! {
        div { class: CHIP,
            Avatar { seed: email.clone() }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-[13px] font-medium", "{name}" }
                span { class: "text-muted-foreground truncate text-xs", "{email}" }
            }
            {children}
        }
    }
}
