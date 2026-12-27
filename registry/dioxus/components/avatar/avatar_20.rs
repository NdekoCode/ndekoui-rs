use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

struct Member {
    name: &'static str,
}

const MEMBERS: [Member; 7] = [
    Member {
        name: "Jordan Hayes",
    },
    Member { name: "Anna Novak" },
    Member {
        name: "Lina Haddad",
    },
    Member { name: "Ama Mensah" },
    Member {
        name: "Tomás Rivera",
    },
    Member { name: "Mei Lin" },
    Member {
        name: "Kofi Boateng",
    },
];

const VISIBLE: i32 = 4;

#[component]
pub fn Avatar20() -> Element {
    let hidden = MEMBERS.len() as i32 - VISIBLE;
    rsx! {
        div { class: "flex -space-x-3 [&>*:nth-child(n+5):not(:last-child)]:hidden",
            for member in MEMBERS.iter() {
                Avatar {
                    key: "{member.name}",
                    class: "ring-card size-10 ring-2",
                    seed: "{member.name}",
                    role: "img",
                    aria_label: "{member.name}",
                }
            }
            if hidden > 0 {
                Button {
                    variant: ButtonVariant::Secondary,
                    size: ButtonSize::IconLg,
                    class: "bg-muted text-muted-foreground hover:bg-muted hover:text-foreground ring-card size-10 text-xs ring-2",
                    aria_label: "Show {hidden} more members",
                    "+"
                    "{hidden}"
                }
            }
        }
    }
}
