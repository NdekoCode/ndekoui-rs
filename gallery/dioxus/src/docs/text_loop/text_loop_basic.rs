//! `app/docs/text-loop/text-loop-basic.tsx` of ndekoui.

use crate::components::core::text_loop::TextLoop;
use dioxus::prelude::*;

#[component]
pub fn TextLoopBasic() -> Element {
    let items = vec![
        rsx! { span { "Search projects" } },
        rsx! { span { "Find a teammate" } },
        rsx! { span { "Open a recent file" } },
        rsx! { span { "Jump to settings" } },
    ];

    rsx! {
        TextLoop { items, class: "text-muted-foreground text-[13px]" }
    }
}
