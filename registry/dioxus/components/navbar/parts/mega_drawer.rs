use dioxus::prelude::*;

use super::mega_model::{MegaMenuEntry, NavLink, pages_of};

const LINK: &str = "text-muted-foreground hover:text-accent-foreground focus-visible:outline-ring -mx-2 flex min-h-11 items-center rounded-lg px-2 text-base duration-150 focus-visible:outline-2 focus-visible:outline-offset-2";

#[component]
fn DrawerLinks(links: Vec<NavLink>, on_follow: EventHandler<()>) -> Element {
    rsx! {
        ul {
            for link in links {
                li { key: "{link.label}",
                    a {
                        href: link.href,
                        onclick: move |_| on_follow.call(()),
                        class: LINK,
                        "{link.label}"
                    }
                }
            }
        }
    }
}

#[component]
pub fn MegaDrawer(
    menus: &'static [MegaMenuEntry],
    links: &'static [NavLink],
    on_follow: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "w-full lg:hidden",
            for menu in menus.iter() {
                div { key: "{menu.label}", class: "mb-5",
                    p { class: "text-muted-foreground mb-1 text-xs font-medium", "{menu.label}" }
                    DrawerLinks { links: pages_of(menu), on_follow }
                }
            }
            DrawerLinks { links: links.to_vec(), on_follow }
        }
    }
}
