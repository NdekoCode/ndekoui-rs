use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;

const TEAM: [&str; 4] = ["Lena Fischer", "Omar Haddad", "Priya Nair", "Tomás Ortega"];

const LEAD: &str = TEAM[0];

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

pub fn render() -> Element {
    rsx! {
        AvatarDemo {}
    }
}
