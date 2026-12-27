use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};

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
pub fn Avatar22() -> Element {
    let hidden = MEMBERS.len() as i32 - VISIBLE;
    rsx! {
        div { class: "bg-card hairline-ring ring-border flex items-center rounded-full p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex -space-x-3 [&>*:nth-child(n+5)]:hidden",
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
            if hidden > 0 {
                Button {
                    variant: ButtonVariant::Ghost,
                    class: "text-muted-foreground hover:text-foreground rounded-full px-3 text-xs hover:bg-transparent",
                    aria_label: "Show {hidden} more members",
                    "+"
                    "{hidden}"
                }
            }
        }
    }
}
