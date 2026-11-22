use dioxus::prelude::*;
use ndekoui_dioxus::icons::HomeIcon;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

/// A trail separated by middle dots.
#[component]
pub fn Breadcrumb06() -> Element {
    rsx! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem {
                    BreadcrumbLink { href: "#", aria_label: "Home",
                        HomeIcon { class: "size-4" }
                    }
                }
                BreadcrumbSeparator { "·" }
                BreadcrumbItem {
                    BreadcrumbLink { href: "#", "Components" }
                }
                BreadcrumbSeparator { "·" }
                BreadcrumbItem {
                    BreadcrumbPage { "Breadcrumb" }
                }
            }
        }
    }
}
