use dioxus::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

/// A segmented switch between the sitemap and the wireframe views.
#[component]
pub fn AppToggle() -> Element {
    rsx! {
        Tabs { default_value: "wireframe",
            TabsList { variant: TabsListVariant::Segmented, aria_label: "View",
                TabsTab { value: "sitemap", "Sitemap" }
                TabsTab { value: "wireframe", "Wireframe" }
            }
        }
    }
}
