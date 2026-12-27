use leptos::prelude::*;

use super::mega_model::{MegaMenuEntry, NavLink, pages_of};

const LINK: &str = "text-muted-foreground hover:text-accent-foreground focus-visible:outline-ring -mx-2 flex min-h-11 items-center rounded-lg px-2 text-base duration-150 focus-visible:outline-2 focus-visible:outline-offset-2";

#[component]
fn DrawerLinks(links: Vec<NavLink>, on_follow: Callback<()>) -> impl IntoView {
    let rows = links.into_iter().map(|link| {
        view! {
            <li>
                <a href=link.href on:click=move |_| on_follow.run(()) class=LINK>
                    {link.label}
                </a>
            </li>
        }
    });
    let rows = rows.collect_view();
    view! { <ul>{rows}</ul> }
}

#[component]
pub fn MegaDrawer(
    menus: &'static [MegaMenuEntry],
    links: &'static [NavLink],
    on_follow: Callback<()>,
) -> impl IntoView {
    let groups = menus.iter().map(|menu| {
        let pages = pages_of(menu);
        view! {
            <div class="mb-5">
                <p class="text-muted-foreground mb-1 text-xs font-medium">{menu.label}</p>
                <DrawerLinks links=pages on_follow=on_follow />
            </div>
        }
    });
    let groups = groups.collect_view();
    view! {
        <div class="w-full lg:hidden">
            {groups}
            <DrawerLinks links=links.to_vec() on_follow=on_follow />
        </div>
    }
}
