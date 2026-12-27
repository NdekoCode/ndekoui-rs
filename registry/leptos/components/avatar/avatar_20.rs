use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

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

#[component]
pub fn Avatar20() -> impl IntoView {
    let hidden = MEMBERS.len() as i32 - VISIBLE;
    let members = MEMBERS.iter().map(member_of);
    let members = members.collect_view();
    let shows_button = hidden > 0;
    let button = shows_button.then(|| {
        let aria_label = format!("Show {hidden} more members");
        view! {
            <Button
                variant=ButtonVariant::Secondary
                size=ButtonSize::IconLg
                class="bg-muted text-muted-foreground hover:bg-muted hover:text-foreground ring-card size-10 text-xs ring-2"
                attr:aria-label=aria_label
            >
                "+"
                {hidden}
            </Button>
        }
    });
    view! {
        <div class="flex -space-x-3 [&>*:nth-child(n+5):not(:last-child)]:hidden">
            {members}
            {button}
        </div>
    }
}
