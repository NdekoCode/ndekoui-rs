use dioxus::prelude::*;
use ndekoui_dioxus::icons::HomeIcon;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

/// A trail that starts with a home icon instead of a word.
#[component]
pub fn Breadcrumb03() -> Element {
    rsx! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem {
                    BreadcrumbLink { href: "#", aria_label: "Home",
                        HomeIcon { class: "size-4" }
                    }
                }
                BreadcrumbSeparator {
                }
                BreadcrumbItem {
                    BreadcrumbLink { href: "#", "Components" }
                }
                BreadcrumbSeparator {
                }
                BreadcrumbItem {
                    BreadcrumbPage { "Breadcrumb" }
                }
            }
        }
    }
}
