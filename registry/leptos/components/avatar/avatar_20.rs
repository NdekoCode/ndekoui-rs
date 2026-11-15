use leptos::prelude::*;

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

/// Four overlapping avatars and a button for the three others.
#[component]
pub fn Avatar20() -> impl IntoView {
    let members = MEMBERS.iter().map(member_of);
    let members = members.collect_view();
    view! {
        <div class="flex -space-x-3">
            {members}
            <Button
                variant=ButtonVariant::Secondary
                size=ButtonSize::IconLg
                class="bg-muted text-muted-foreground hover:bg-muted hover:text-foreground ring-card size-10 text-xs ring-2"
                attr:aria-label="Show 3 more members"
            >
                "+3"
            </Button>
        </div>
    }
}
