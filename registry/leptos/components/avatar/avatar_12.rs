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
            class="ring-card size-6 ring-1"
            seed=seed
            attr:role="img"
            attr:aria-label=aria_label
        />
    }
}

#[component]
pub fn Avatar12() -> impl IntoView {
    let hidden = MEMBERS.len() as i32 - VISIBLE;
    let members = MEMBERS.iter().map(member_of);
    let members = members.collect_view();
    let shows_avatar = hidden > 0;
    let avatar = shows_avatar.then(|| {
        let aria_label = format!("{hidden} more members");
        view! {
            <Avatar
                class="ring-card h-6 w-auto min-w-6 px-1 text-[10px] ring-1"
                attr:role="img"
                attr:aria-label=aria_label
            >
                "+"
                {hidden}
            </Avatar>
        }
    });
    view! {
        <div class="flex -space-x-[0.45rem] [&>*:nth-child(n+5):not(:last-child)]:hidden">
            {members}
            {avatar}
        </div>
    }
}
