use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};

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

/// Overlapping avatars and a more button on a muted pill.
#[component]
pub fn Avatar21() -> Element {
    rsx! {
        div { class: "bg-muted flex items-center rounded-full p-0.5",
            div { class: "flex -space-x-3",
                for member in MEMBERS.iter() {
                    Avatar {
                        key: "{member.name}",
                        class: "ring-muted size-10 ring-2",
                        seed: "{member.name}",
                        role: "img",
                        aria_label: "{member.name}",
                    }
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                class: "text-muted-foreground hover:text-foreground rounded-full px-3 text-xs hover:bg-transparent",
                aria_label: "Show 3 more members",
                "+3"
            }
        }
    }
}
