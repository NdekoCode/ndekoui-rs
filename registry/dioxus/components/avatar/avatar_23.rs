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

const NAMED: i32 = 2;

#[component]
pub fn Avatar23() -> Element {
    let others = MEMBERS.len() as i32 - NAMED;
    rsx! {
        div { class: "bg-card hairline-ring ring-border flex items-center rounded-full p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex -space-x-1.5 [&>*:nth-child(n+5)]:hidden",
                for member in MEMBERS.iter() {
                    Avatar {
                        key: "{member.name}",
                        class: "ring-card size-5 ring-1",
                        seed: "{member.name}",
                        role: "img",
                        aria_label: "{member.name}",
                    }
                }
            }
            p { class: "text-muted-foreground px-2 text-xs",
                span { class: "text-foreground font-medium", "Jordan, Anna" }
                " and"
                {" "}
                "{others}"
                " others joined this week"
            }
        }
    }
}
