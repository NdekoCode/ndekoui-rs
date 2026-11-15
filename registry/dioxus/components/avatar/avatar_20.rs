use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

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

/// Four overlapping avatars and a button for the three others.
#[component]
pub fn Avatar20() -> Element {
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
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::IconLg,
                class: "bg-muted text-muted-foreground hover:bg-muted hover:text-foreground ring-card size-10 text-xs ring-2",
                aria_label: "Show 3 more members",
                "+3"
            }
        }
    }
}
