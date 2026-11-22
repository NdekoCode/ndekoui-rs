use dioxus::prelude::*;
use ndekoui_dioxus::icons::HomeIcon;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

/// A trail separated by slashes, as in a file path.
#[component]
pub fn Breadcrumb05() -> Element {
    rsx! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem {
                    BreadcrumbLink { href: "#", aria_label: "Home",
                        HomeIcon { class: "size-4" }
                    }
                }
                BreadcrumbSeparator { "/" }
                BreadcrumbItem {
                    BreadcrumbLink { href: "#", "Components" }
                }
                BreadcrumbSeparator { "/" }
                BreadcrumbItem {
                    BreadcrumbPage { "Breadcrumb" }
                }
            }
        }
    }
}
