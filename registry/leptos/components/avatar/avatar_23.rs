use leptos::prelude::*;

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

fn member_of(member: &Member) -> impl IntoView + use<> {
    let seed = member.name;
    let aria_label = member.name;
    view! {
        <Avatar
            class="ring-card size-5 ring-1"
            seed=seed
            attr:role="img"
            attr:aria-label=aria_label
        />
    }
}

/// Small overlapping avatars with a line that says who joined.
#[component]
pub fn Avatar23() -> impl IntoView {
    let members = MEMBERS.iter().map(member_of);
    let members = members.collect_view();
    view! {
        <div
            class="bg-card hairline-ring ring-border flex items-center rounded-full p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div class="flex -space-x-1.5">{members}</div>
            <p class="text-muted-foreground px-2 text-xs">
                <span class="text-foreground font-medium">"Jordan, Anna"</span>
                " and 2 others joined this week"
            </p>
        </div>
    }
}
