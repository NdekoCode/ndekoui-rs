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

const VISIBLE: i32 = 4;

#[component]
pub fn Avatar19() -> Element {
    let hidden = MEMBERS.len() as i32 - VISIBLE;
    rsx! {
        div { class: "flex -space-x-6 [&>*:nth-child(n+5):not(:last-child)]:hidden",
            for member in MEMBERS.iter() {
                Avatar {
                    key: "{member.name}",
                    class: "ring-card size-20 text-xl ring-2",
                    seed: "{member.name}",
                    role: "img",
                    aria_label: "{member.name}",
                }
            }
            if hidden > 0 {
                Avatar {
                    class: "ring-card h-20 w-auto min-w-20 px-1 text-xl ring-2",
                    role: "img",
                    aria_label: "{hidden} more members",
                    "+"
                    "{hidden}"
                }
            }
        }
    }
}
