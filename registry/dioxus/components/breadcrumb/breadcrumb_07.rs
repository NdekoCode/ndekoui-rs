use dioxus::prelude::*;
use ndekoui_dioxus::icons::HomeIcon;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

/// The trail on a small card with a hairline ring.
#[component]
pub fn Breadcrumb07() -> Element {
    rsx! {
        Breadcrumb {
            BreadcrumbList { class: "bg-card hairline-ring ring-border rounded-lg px-3 py-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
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
