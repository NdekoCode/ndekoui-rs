use dioxus::prelude::*;
use ndekoui_dioxus::icons::HandIcon;

use crate::components::ui::button::{Button, ButtonVariant};

use super::model::{Approval, Desk};

#[component]
pub fn ApprovalCard(approval: Approval, desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    rsx! {
        section { "aria-label": "Your answer is needed", class: "bg-warning/10 flex flex-col gap-3 rounded-xl p-4 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-2 starting:opacity-0 motion-reduce:transition-none",
            div { class: "flex items-center gap-2",
                HandIcon { class: "text-warning-foreground size-4 shrink-0" }
                h3 { class: "text-sm font-medium", "{approval.title}" }
            }
            ul { class: "flex flex-col gap-1",
                for detail in approval.details.iter() {
                    li { key: "{detail}", class: "truncate text-[13px]", "{detail}" }
                }
            }
            div { class: "flex flex-wrap gap-2",
                Button {
                    "aria-keyshortcuts": "A",
                    onclick: move |_| desk.write().allow(),
                    "{approval.yes}"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    "aria-keyshortcuts": "S",
                    onclick: move |_| desk.write().refuse(),
                    "Skip this step"
                }
            }
        }
    }
}
