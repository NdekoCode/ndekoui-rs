use leptos::prelude::*;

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

fn member_of(member: &Member) -> impl IntoView + use<> {
    let seed = member.name;
    let aria_label = member.name;
    view! {
        <Avatar
            class="ring-card size-10 ring-2"
            seed=seed
            attr:role="img"
            attr:aria-label=aria_label
        />
    }
}

/// Overlapping avatars and a more button on a card pill.
#[component]
pub fn Avatar22() -> impl IntoView {
    let members = MEMBERS.iter().map(member_of);
    let members = members.collect_view();
    view! {
        <div
            class="bg-card hairline-ring ring-border flex items-center rounded-full p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div class="flex -space-x-3">{members}</div>
            <Button
                variant=ButtonVariant::Ghost
                class="text-muted-foreground hover:text-foreground rounded-full px-3 text-xs hover:bg-transparent"
                attr:aria-label="Show 3 more members"
            >
                "+3"
            </Button>
        </div>
    }
}
