use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::data::TileCopy;

impl PartialEq for TileCopy {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

#[component]
pub fn Tile(
    copy: &'static TileCopy,
    stage_class_name: Option<&'static str>,
    children: Element,
) -> Element {
    let class = cn(&[
        "bg-foreground/[0.04] relative isolate flex min-h-52 flex-1 flex-col justify-center rounded-[calc(var(--radius-2xl)-0.5rem)] p-4",
        stage_class_name.unwrap_or_default(),
    ]);
    rsx! {
        article { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-w-0 flex-1 flex-col gap-4 rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class, {children} }
            div { class: "flex flex-col gap-1 px-2 pb-2",
                h3 { class: "text-sm font-medium", "{copy.title}" }
                p { class: "text-muted-foreground text-[13px] text-pretty", "{copy.text}" }
            }
        }
    }
}
