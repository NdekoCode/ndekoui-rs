//! The breadcrumb's demo, as `app/kit/_demos/navigation-demos.tsx` draws it
//! in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};

/// A short trail, then a long one whose middle levels fold into an ellipsis.
#[component]
pub fn BreadcrumbDemo() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-5",
            Breadcrumb {
                BreadcrumbList {
                    BreadcrumbItem {
                        BreadcrumbLink { href: "#crumb-atlas", "Atlas" }
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbLink { href: "#crumb-projects", "Projects" }
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbPage { "Website redesign" }
                    }
                }
            }
            Breadcrumb { aria_label: "Breadcrumb with hidden levels",
                BreadcrumbList {
                    BreadcrumbItem {
                        BreadcrumbLink { href: "#crumb-atlas-docs", "Atlas" }
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem { BreadcrumbEllipsis {} }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbLink { href: "#crumb-design", "Design" }
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbPage { "Hero section" }
                    }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        BreadcrumbDemo {}
    }
}
