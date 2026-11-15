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
            class="ring-card size-7 ring-2"
            seed=seed
            attr:role="img"
            attr:aria-label=aria_label
        />
    }
}

/// Four overlapping avatars at 28px.
#[component]
pub fn Avatar13() -> impl IntoView {
    let members = MEMBERS.iter().map(member_of);
    let members = members.collect_view();
    view! { <div class="flex -space-x-[0.525rem]">{members}</div> }
}
