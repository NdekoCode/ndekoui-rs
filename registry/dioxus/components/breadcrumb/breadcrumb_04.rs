use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ComponentIcon, HomeIcon};

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

/// Each parent page carries an icon before its name.
#[component]
pub fn Breadcrumb04() -> Element {
    rsx! {
        Breadcrumb {
            BreadcrumbList {
                BreadcrumbItem {
                    BreadcrumbLink { href: "#", class: "inline-flex items-center gap-1.5",
                        HomeIcon { class: "size-4" }
                        "Home"
                    }
                }
                BreadcrumbSeparator {
                }
                BreadcrumbItem {
                    BreadcrumbLink { href: "#", class: "inline-flex items-center gap-1.5",
                        ComponentIcon { class: "size-4" }
                        "Components"
                    }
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
