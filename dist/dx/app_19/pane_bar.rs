use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FilesIcon, ListChecksIcon, WorkflowIcon};

use super::model::{Desk, PANES, Pane};

const TAB: &str = "focus-visible:ring-ring/25 flex min-w-0 flex-1 cursor-pointer flex-col items-center gap-1 rounded-md py-1.5 text-xs font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-5";

fn tab_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-primary-ink";
    }
    "text-muted-foreground"
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

#[component]
fn PaneTab(pane: Pane, desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let is_active = desk.read().pane == pane;
    rsx! {
        button {
            r#type: "button",
            "aria-current": current_of(is_active),
            onclick: move |_| desk.write().pane = pane,
            class: cn(&[TAB, tab_look_of(is_active)]),
            match pane {
                Pane::Tasks => rsx! {
                    ListChecksIcon {}
                },
                Pane::Run => rsx! {
                    WorkflowIcon {}
                },
                Pane::Files => rsx! {
                    FilesIcon {}
                },
            }
            "{pane.label()}"
        }
    }
}

#[component]
pub fn PaneBar(desk: Signal<Desk>) -> Element {
    rsx! {
        nav { "aria-label": "Views", class: "bg-card hairline-t border-border flex shrink-0 gap-1 px-2 pt-1 pb-2 @3xl:hidden",
            for pane in PANES {
                PaneTab { key: "{pane.label()}", pane, desk }
            }
        }
    }
}
