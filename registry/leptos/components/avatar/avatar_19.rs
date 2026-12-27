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

const VISIBLE: i32 = 4;

fn member_of(member: &Member) -> impl IntoView + use<> {
    let seed = member.name;
    let aria_label = member.name;
    view! {
        <Avatar
            class="ring-card size-20 text-xl ring-2"
            seed=seed
            attr:role="img"
            attr:aria-label=aria_label
        />
    }
}

#[component]
pub fn Avatar19() -> impl IntoView {
    let hidden = MEMBERS.len() as i32 - VISIBLE;
    let members = MEMBERS.iter().map(member_of);
    let members = members.collect_view();
    let shows_avatar = hidden > 0;
    let avatar = shows_avatar.then(|| {
        let aria_label = format!("{hidden} more members");
        view! {
            <Avatar
                class="ring-card h-20 w-auto min-w-20 px-1 text-xl ring-2"
                attr:role="img"
                attr:aria-label=aria_label
            >
                "+"
                {hidden}
            </Avatar>
        }
    });
    view! {
        <div class="flex -space-x-6 [&>*:nth-child(n+5):not(:last-child)]:hidden">
            {members}
            {avatar}
        </div>
    }
}
