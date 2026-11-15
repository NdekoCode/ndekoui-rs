use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;

struct Member {
    name: &'static str,
}

const MEMBERS: [Member; 4] = [
    Member {
        name: "Jordan Hayes",
    },
    Member { name: "Anna Novak" },
    Member {
        name: "Lina Haddad",
    },
    Member { name: "Ama Mensah" },
];

/// Four overlapping avatars at 48px.
#[component]
pub fn Avatar17() -> Element {
    rsx! {
        div { class: "flex -space-x-[0.9rem]",
            for member in MEMBERS.iter() {
                Avatar {
                    key: "{member.name}",
                    class: "ring-card size-12 ring-2",
                    seed: "{member.name}",
                    role: "img",
                    aria_label: "{member.name}",
                }
            }
        }
    }
}
