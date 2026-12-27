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
pub fn Avatar12() -> Element {
    let hidden = MEMBERS.len() as i32 - VISIBLE;
    rsx! {
        div { class: "flex -space-x-[0.45rem] [&>*:nth-child(n+5):not(:last-child)]:hidden",
            for member in MEMBERS.iter() {
                Avatar {
                    key: "{member.name}",
                    class: "ring-card size-6 ring-1",
                    seed: "{member.name}",
                    role: "img",
                    aria_label: "{member.name}",
                }
            }
            if hidden > 0 {
                Avatar {
                    class: "ring-card h-6 w-auto min-w-6 px-1 text-[10px] ring-1",
                    role: "img",
                    aria_label: "{hidden} more members",
                    "+"
                    "{hidden}"
                }
            }
        }
    }
}
