//! The demo of the scroll area, as `ScrollAreaDemo` in
//! `app/kit/_demos/layout-demos.tsx` draws it in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::scroll_area::ScrollArea;

/// A member of the demo's team: a name, then a role.
const MEMBERS: [(&str, &str); 12] = [
    ("Lena Fischer", "Admin"),
    ("Omar Haddad", "Member"),
    ("Priya Nair", "Member"),
    ("Tomás Ortega", "Member"),
    ("Mei Chen", "Admin"),
    ("Jonas Weber", "Guest"),
    ("Amara Okafor", "Member"),
    ("Lucas Moreau", "Member"),
    ("Sofia Rossi", "Guest"),
    ("Daniel Kim", "Member"),
    ("Hana Sato", "Member"),
    ("Yusuf Demir", "Guest"),
];

#[component]
pub fn ScrollAreaDemo() -> Element {
    rsx! {
        ScrollArea { class: "hairline-ring ring-border h-48 w-full max-w-xs rounded-lg",
            ul { class: "flex flex-col p-2 text-[13px]",
                for (name, role) in MEMBERS {
                    li {
                        key: "{name}",
                        class: "flex items-center justify-between gap-3 px-1 py-1.5",
                        "{name}"
                        span { class: "text-muted-foreground text-xs", "{role}" }
                    }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        ScrollAreaDemo {}
    }
}
