use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;

const TEAM: [&str; 4] = ["Lena Fischer", "Omar Haddad", "Priya Nair", "Tomás Ortega"];

const LEAD: &str = TEAM[0];

fn member_of(name: &&'static str) -> impl IntoView {
    let name = *name;
    view! { <Avatar class="ring-card ring-2" seed=name attr:role="img" attr:aria-label=name /> }
}

#[component]
pub fn AvatarDemo() -> impl IntoView {
    let members = TEAM.iter().map(member_of);
    let members = members.collect_view();

    view! {
        <div class="flex flex-col items-center gap-5">
            <div class="flex items-center gap-3">
                <Avatar class="size-10" seed=LEAD attr:role="img" attr:aria-label=LEAD />
                <Avatar seed="Maya Chen" />
                <Avatar class="size-6" seed="Jonas Weber" />
            </div>
            <div class="flex -space-x-2">{members}</div>
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <AvatarDemo /> }.into_any()
}
