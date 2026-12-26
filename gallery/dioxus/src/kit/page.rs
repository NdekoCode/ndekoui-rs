use dioxus::prelude::*;

use super::KIT_GROUPS;
use super::kit_group::KitGroupSection;
use crate::registry::PRIMITIVE_COUNT;
use crate::site::framework_switch::FrameworkSupport;
use crate::site::scroll::use_scroll_to_named_target;

const PAGE_TITLE: &str = "Primitives - ndekoui";

pub fn count_label_of(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    format!("{count} {plural}")
}

#[component]
pub fn KitPage() -> Element {
    use_scroll_to_named_target();
    let count = count_label_of(PRIMITIVE_COUNT, "primitive", "primitives");
    rsx! {
        document::Title { "{PAGE_TITLE}" }
        div { class: "flex flex-col gap-14",
            header { class: "flex flex-wrap items-end justify-between gap-4",
                div { class: "flex flex-col gap-1",
                    div { class: "flex flex-wrap items-center gap-x-4 gap-y-1",
                        p { class: "text-primary-ink text-xs font-medium", "{count}" }
                        FrameworkSupport {}
                    }
                    h1 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                        "Primitives"
                    }
                    p { class: "text-muted-foreground max-w-xl text-[13px] text-balance",
                        "Each one exists for Leptos and for Dioxus, drawn on one design language. Open the code of any of them to copy it or the command that installs it."
                    }
                }
            }
            for group in KIT_GROUPS {
                KitGroupSection { key: "{group.id}", group }
            }
        }
    }
}
