use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::recipes::{MENU_ITEM, MENU_LABEL, MENU_SEPARATOR};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};

use super::nav_links::{NavLinkIcon, NavLinkItem, is_placeholder_href};

/// Closes the mobile menu around a link, shared with the links it holds.
#[derive(Clone, Copy)]
struct CloseMenu(Callback<()>);

const BAR: &str =
    "origin-center transition-[translate,rotate] duration-300 ease-(--ease-out-strong)";

const LINK_ROW: &str = "text-muted-foreground cursor-pointer transition-colors duration-150 hover:bg-foreground/5 hover:text-foreground focus-visible:bg-foreground/5 focus-visible:text-foreground data-active:bg-foreground/[0.06] data-active:text-foreground dark:data-active:bg-foreground/10";

fn menu_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close menu";
    }
    "Open menu"
}

fn aria_current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

fn data_active_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("");
    }
    None
}

/// Three bars that fold into a cross while the menu is open.
#[component]
fn MenuToggleIcon() -> Element {
    let top = cn(&[
        BAR,
        "-translate-y-[7px] group-aria-expanded/button:translate-y-0 group-aria-expanded/button:rotate-[315deg]",
    ]);
    let middle = cn(&[BAR, "group-aria-expanded/button:rotate-45"]);
    let bottom = cn(&[
        BAR,
        "translate-y-[7px] group-aria-expanded/button:translate-y-0 group-aria-expanded/button:rotate-[135deg]",
    ]);
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            "stroke-width": "1.75",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            class: "pointer-events-none size-4",
            path { "d": "M4 12H20", class: top }
            path { "d": "M4 12H20", class: middle }
            path { "d": "M4 12H20", class: bottom }
        }
    }
}

/// The navbar's menu on small screens: a toggle that opens the links in a
/// popover, which closes once a link is followed.
#[component]
pub fn MobileNav(#[props(into)] class: Option<String>, children: Element) -> Element {
    let mut is_open = use_signal(|| false);
    let change_open = move |(open, _reason): (bool, OpenChangeReason)| is_open.set(open);
    let close_menu = use_callback(move |()| is_open.set(false));
    use_context_provider(|| CloseMenu(close_menu));
    let menu_label = menu_label_of(is_open());
    let trigger_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
        "md:hidden",
    ]);
    let caller_classes = class.unwrap_or_default();
    let content_class = cn(&["w-44 p-1 md:hidden", &caller_classes]);
    rsx! {
        Popover { open: is_open(), on_open_change: change_open,
            PopoverTrigger { class: trigger_class, aria_label: menu_label, MenuToggleIcon {} }
            PopoverContent { align: Align::Start, class: content_class,
                nav { aria_label: "Main", {children} }
            }
        }
    }
}

/// A link of the mobile menu, which closes the menu once followed.
#[component]
pub fn MobileNavLink(
    href: &'static str,
    #[props(default)] is_active: bool,
    on_click: Option<Callback<()>>,
    children: Element,
) -> Element {
    let close_menu = try_use_context::<CloseMenu>();
    let follow = move |event: MouseEvent| {
        if is_placeholder_href(href) {
            event.prevent_default();
        }
        if let Some(on_click) = on_click {
            on_click.call(());
        }
        if let Some(CloseMenu(close)) = close_menu {
            close.call(());
        }
    };
    let class = cn(&[MENU_ITEM, LINK_ROW]);
    rsx! {
        a {
            href,
            "aria-current": aria_current_of(is_active),
            "data-active": data_active_of(is_active),
            onclick: follow,
            class,
            {children}
        }
    }
}

/// The links of the mobile menu, the active one marked.
#[component]
pub fn MobileNavLinks(
    links: &'static [NavLinkItem],
    active_label: String,
    on_navigate: EventHandler<String>,
    #[props(default)] shows_icons: bool,
) -> Element {
    rsx! {
        ul { class: "flex flex-col",
            for link in links.iter() {
                li { key: "{link.label}",
                    MobileNavLink {
                        href: link.href,
                        is_active: link.label == active_label,
                        on_click: move |()| on_navigate.call(link.label.to_string()),
                        if shows_icons {
                            NavLinkIcon { link }
                        }
                        "{link.label}"
                    }
                }
            }
        }
    }
}

/// A title over a group of the mobile menu.
#[component]
pub fn MobileNavHeading(children: Element) -> Element {
    rsx! {
        div { class: MENU_LABEL, {children} }
    }
}

/// A line between groups of the mobile menu.
#[component]
pub fn MobileNavSeparator() -> Element {
    rsx! {
        div {
            role: "separator",
            "aria-orientation": "horizontal",
            class: MENU_SEPARATOR,
        }
    }
}
