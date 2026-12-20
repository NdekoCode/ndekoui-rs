use dioxus::prelude::*;
use ndekoui_dioxus::icons::{IconProps, MenuIcon};

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::NavItem;
use super::notification_menu::NotificationMenu;
use super::search_palette::SearchTrigger;
use super::session::NotificationEntry;

const PAGE_ICON: &str = "text-muted-foreground size-4 shrink-0";

fn page_icon_of(page: &NavItem) -> Element {
    let props = IconProps {
        class: Some(PAGE_ICON.to_string()),
        ..IconProps::default()
    };
    (page.icon)(props)
}

/// The bar above every page: the way to the sidebar on narrow screens,
/// where the page sits, search and the notifications.
#[component]
pub fn TopBar(
    workspace_name: &'static str,
    page: &'static NavItem,
    notifications: Vec<NotificationEntry>,
    on_open_navigation: EventHandler<()>,
    on_open_search: EventHandler<()>,
    on_read_notifications: EventHandler<()>,
) -> Element {
    rsx! {
        header { class: "hairline-b border-border flex h-11 shrink-0 items-center gap-2 px-3 @2xl/app:px-4",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Open navigation",
                "data-nav-open": "true",
                onclick: move |_| on_open_navigation.call(()),
                class: "text-muted-foreground @3xl/app:hidden",
                MenuIcon {}
            }
            Breadcrumb { class: "min-w-0",
                BreadcrumbList { class: "flex-nowrap",
                    li { "aria-hidden": "true", class: "flex", {page_icon_of(page)} }
                    BreadcrumbItem { class: "hidden @xl/app:inline-flex", "{workspace_name}" }
                    BreadcrumbSeparator { class: "hidden @xl/app:block" }
                    BreadcrumbItem { class: "min-w-0",
                        BreadcrumbPage { class: "truncate", "{page.label}" }
                    }
                }
            }
            div { class: "ms-auto flex items-center gap-1.5",
                SearchTrigger { on_open: on_open_search }
                NotificationMenu { notifications, on_read_all: on_read_notifications }
            }
        }
    }
}
