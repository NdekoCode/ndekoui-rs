use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChartBarIcon, SunIcon, TargetIcon};

use super::model::{Journal, VIEWS, View};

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
fn ViewTab(view: View, journal: Signal<Journal>) -> Element {
    let mut journal = journal;
    let is_active = journal.read().view == view;
    rsx! {
        button {
            r#type: "button",
            "aria-current": current_of(is_active),
            onclick: move |_| journal.write().view = view,
            class: cn(&[TAB, tab_look_of(is_active)]),
            match view {
                View::Today => rsx! {
                    SunIcon {}
                },
                View::Trends => rsx! {
                    ChartBarIcon {}
                },
                View::Goals => rsx! {
                    TargetIcon {}
                },
            }
            "{view.label()}"
        }
    }
}

#[component]
pub fn ViewBar(journal: Signal<Journal>) -> Element {
    rsx! {
        nav { "aria-label": "Views", class: "bg-card hairline-t border-border flex shrink-0 gap-1 px-2 pt-1 pb-2 @3xl:hidden",
            for view in VIEWS {
                ViewTab { key: "{view.label()}", view, journal }
            }
        }
    }
}
