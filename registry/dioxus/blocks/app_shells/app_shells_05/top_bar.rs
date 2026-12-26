use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon, PinIcon, PinOffIcon, SearchIcon};

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::sidebar::SidebarTrigger;

use super::model::{Shell, pin_label_of, trail_of};

const CRUMB: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 cursor-pointer rounded-sm outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const SEARCH: &str = "bg-foreground/[0.04] text-muted-foreground hover:bg-foreground/[0.06] focus-visible:ring-ring/25 flex h-8 cursor-pointer items-center gap-2 rounded-full px-2.5 text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] md:w-52 [&_svg]:size-4";

#[component]
fn Trail(shell: Signal<Shell>) -> Element {
    let mut shell = shell;
    let page = shell.read().page();
    let mut parents = trail_of(page);
    parents.pop();
    rsx! {
        Breadcrumb { class: "min-w-0 flex-1",
            BreadcrumbList { class: "flex-nowrap",
                for parent in parents {
                    BreadcrumbItem { key: "{parent.id}", class: "hidden shrink-0 md:inline-flex",
                        button {
                            r#type: "button",
                            class: CRUMB,
                            onclick: move |_| shell.write().open(parent.id),
                            "{parent.label}"
                        }
                    }
                    BreadcrumbSeparator { class: "hidden md:list-item" }
                }
                BreadcrumbItem { class: "min-w-0",
                    BreadcrumbPage { class: "truncate", "{page.label}" }
                }
            }
        }
    }
}

#[component]
pub fn TopBar(shell: Signal<Shell>) -> Element {
    let mut shell = shell;
    let page = shell.read().page();
    let is_pinned = shell.read().is_pinned();
    let can_go_back = shell.read().can_go_back();
    let can_go_forward = shell.read().can_go_forward();
    rsx! {
        header { class: "flex h-13 shrink-0 items-center gap-1 px-2.5",
            SidebarTrigger { label: "Toggle the pages" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                disabled: !can_go_back,
                aria_label: "Go back",
                onclick: move |_| shell.write().go_back(),
                ChevronLeftIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                disabled: !can_go_forward,
                class: "mr-1",
                aria_label: "Go forward",
                onclick: move |_| shell.write().go_forward(),
                ChevronRightIcon {}
            }
            Trail { shell }
            button {
                r#type: "button",
                class: SEARCH,
                aria_label: "Search the kitchen",
                "aria-keyshortcuts": "Meta+K Control+K",
                onclick: move |_| shell.write().toggle_search(),
                SearchIcon {}
                span { class: "hidden flex-1 text-left md:inline", "Search" }
                Kbd { class: "hidden md:inline-flex", "K" }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: pin_label_of(is_pinned),
                onclick: move |_| shell.write().toggle_pin(page.id),
                if is_pinned {
                    PinOffIcon {}
                } else {
                    PinIcon {}
                }
            }
        }
    }
}
