use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon, PlusIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;

use super::data::{APP_NAME, OWNER_NAME};
use super::model::{Ledger, PAGES};

const TAB: &str = "relative h-9 shrink-0 cursor-pointer rounded-md px-3 text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn tab_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.07] text-foreground";
    }
    "text-muted-foreground hover:text-foreground"
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

#[component]
pub fn TopBar(ledger: Signal<Ledger>) -> Element {
    let mut ledger = ledger;
    let current = ledger.read().page;
    rsx! {
        header { class: "bg-card hairline-b border-border sticky top-0 z-20",
            div { class: "mx-auto flex w-full max-w-6xl flex-wrap items-center gap-x-4 px-4 @3xl:h-14 @3xl:flex-nowrap",
                div { class: "flex h-14 min-w-0 flex-1 items-center gap-2",
                    CompanyMark { seed: APP_NAME, class: "size-6 rounded-md" }
                    span { class: "truncate text-sm font-semibold", "{APP_NAME}" }
                }
                nav {
                    "aria-label": "Pages",
                    class: "order-last -mx-4 flex w-[calc(100%+2rem)] gap-0.5 overflow-x-auto px-4 pb-2 @3xl:order-none @3xl:mx-0 @3xl:w-auto @3xl:p-0",
                    for page in PAGES {
                        button {
                            key: "{page.label()}",
                            r#type: "button",
                            "aria-current": current_of(page == current),
                            onclick: move |_| ledger.write().go_to(page),
                            class: cn(&[TAB, tab_look_of(page == current)]),
                            "{page.label()}"
                        }
                    }
                }
                div { class: "flex flex-1 items-center justify-end gap-3",
                    Button {
                        aria_label: "Add a transaction",
                        onclick: move |_| ledger.write().start_adding(),
                        PlusIcon {}
                        span { class: "hidden @lg:inline", "Add" }
                    }
                    Avatar { seed: OWNER_NAME, class: "size-8" }
                }
            }
        }
    }
}

#[component]
pub fn MonthSwitcher(ledger: Signal<Ledger>) -> Element {
    let mut ledger = ledger;
    let name = ledger.read().month().name;
    let has_earlier = ledger.read().has_earlier();
    let has_later = ledger.read().has_later();
    rsx! {
        div { role: "group", "aria-label": "Month", class: "flex items-center gap-1",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Earlier month",
                disabled: !has_earlier,
                onclick: move |_| ledger.write().show_earlier(),
                ChevronLeftIcon {}
            }
            span {
                "aria-live": "polite",
                class: "min-w-32 text-center text-[13px] font-medium tabular-nums",
                "{name}"
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Later month",
                disabled: !has_later,
                onclick: move |_| ledger.write().show_later(),
                ChevronRightIcon {}
            }
        }
    }
}
