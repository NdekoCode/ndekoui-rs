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

/// Four overlapping avatars at 40px.
#[component]
pub fn Avatar16() -> Element {
    rsx! {
        div { class: "flex -space-x-3",
            for member in MEMBERS.iter() {
                Avatar {
                    key: "{member.name}",
                    class: "ring-card size-10 ring-2",
                    seed: "{member.name}",
                    role: "img",
                    aria_label: "{member.name}",
                }
            }
        }
    }
}
