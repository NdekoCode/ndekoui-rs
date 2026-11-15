//! The avatar demo, as `app/kit/_demos/data-display-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;

/// The team of the demo, its lead first.
const TEAM: [&str; 4] = ["Lena Fischer", "Omar Haddad", "Priya Nair", "Tomás Ortega"];

const LEAD: &str = TEAM[0];

/// Three sizes of avatar, then the team overlapping in a stack.
#[component]
pub fn AvatarDemo() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-5",
            div { class: "flex items-center gap-3",
                Avatar {
                    class: "size-10",
                    seed: LEAD,
                    role: "img",
                    "aria-label": LEAD,
                }
                Avatar { seed: "Maya Chen" }
                Avatar { class: "size-6", seed: "Jonas Weber" }
            }
            div { class: "flex -space-x-2",
                for person in TEAM {
                    Avatar {
                        key: "{person}",
                        class: "ring-card ring-2",
                        seed: person,
                        role: "img",
                        "aria-label": person,
                    }
                }
            }
        }
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> Element {
    rsx! {
        AvatarDemo {}
    }
}
