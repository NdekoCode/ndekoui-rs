use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BookmarkIcon, HomeIcon};

use crate::components::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::button::{Button, ButtonVariant};

use self::parts::date_picker::DatePicker;
use self::parts::filters::Filters;

/// A report header: the trail home, a date range, filters and saved views.
#[component]
pub fn Navbar17() -> Element {
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-2 sm:gap-4",
                Breadcrumb {
                    BreadcrumbList {
                        BreadcrumbItem {
                            BreadcrumbLink { href: "#", aria_label: "Home",
                                HomeIcon { class: "size-4" }
                            }
                        }
                        BreadcrumbSeparator {}
                        BreadcrumbItem {
                            BreadcrumbPage { "Reports" }
                        }
                    }
                }
                div { class: "flex items-center gap-2",
                    DatePicker {}
                    Filters {}
                    Button {
                        variant: ButtonVariant::Outline,
                        class: "max-sm:aspect-square max-sm:px-0",
                        BookmarkIcon { class: "text-muted-foreground" }
                        span { class: "max-sm:sr-only", "Saved" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
