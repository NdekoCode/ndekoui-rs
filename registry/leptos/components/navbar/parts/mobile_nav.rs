use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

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
fn MenuToggleIcon() -> impl IntoView {
    let top = cn(&[
        BAR,
        "-translate-y-[7px] group-aria-expanded/button:translate-y-0 group-aria-expanded/button:rotate-[315deg]",
    ]);
    let middle = cn(&[BAR, "group-aria-expanded/button:rotate-45"]);
    let bottom = cn(&[
        BAR,
        "translate-y-[7px] group-aria-expanded/button:translate-y-0 group-aria-expanded/button:rotate-[135deg]",
    ]);
    view! {
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            class="pointer-events-none size-4"
        >
            <path d="M4 12H20" class=top></path>
            <path d="M4 12H20" class=middle></path>
            <path d="M4 12H20" class=bottom></path>
        </svg>
    }
}

/// The navbar's menu on small screens: a toggle that opens the links in a
/// popover, which closes once a link is followed.
#[component]
pub fn MobileNav(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let change_open = move |(open, _reason): (bool, OpenChangeReason)| is_open.set(open);
    let close_menu = Callback::new(move |()| is_open.set(false));
    provide_context(CloseMenu(close_menu));
    let menu_label = move || menu_label_of(is_open.get());
    let trigger_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
        "md:hidden",
    ]);
    let content_class = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["w-44 p-1 md:hidden", &caller_classes])
    });
    view! {
        <Popover open=is_open on_open_change=change_open>
            <PopoverTrigger class=trigger_class attr:aria-label=menu_label>
                <MenuToggleIcon />
            </PopoverTrigger>
            <PopoverContent align=Align::Start class=content_class>
                <nav aria-label="Main">{children()}</nav>
            </PopoverContent>
        </Popover>
    }
}

/// A link of the mobile menu, which closes the menu once followed.
#[component]
pub fn MobileNavLink(
    href: &'static str,
    #[prop(into, optional)] is_active: Signal<bool>,
    #[prop(into, optional)] on_click: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let close_menu = use_context::<CloseMenu>();
    let follow = move |event: ev::MouseEvent| {
        if is_placeholder_href(href) {
            event.prevent_default();
        }
        if let Some(on_click) = on_click {
            on_click.run(());
        }
        if let Some(CloseMenu(close)) = close_menu {
            close.run(());
        }
    };
    let aria_current = move || aria_current_of(is_active.get());
    let data_active = move || data_active_of(is_active.get());
    let class = cn(&[MENU_ITEM, LINK_ROW]);
    view! {
        <a href=href aria-current=aria_current data-active=data_active on:click=follow class=class>
            {children()}
        </a>
    }
}

/// The links of the mobile menu, the active one marked.
#[component]
pub fn MobileNavLinks(
    links: &'static [NavLinkItem],
    #[prop(into)] active_label: Signal<String>,
    #[prop(into)] on_navigate: Callback<String>,
    #[prop(optional)] shows_icons: bool,
) -> impl IntoView {
    let items = links.iter().map(|link| {
        let is_active = Signal::derive(move || active_label.with(|label| label == link.label));
        let navigate = Callback::new(move |()| on_navigate.run(link.label.to_string()));
        let icon = shows_icons.then(|| view! { <NavLinkIcon icon=link.icon /> });
        view! {
            <li>
                <MobileNavLink href=link.href is_active=is_active on_click=navigate>
                    {icon}
                    {link.label}
                </MobileNavLink>
            </li>
        }
    });
    let items = items.collect_view();
    view! { <ul class="flex flex-col">{items}</ul> }
}

/// A title over a group of the mobile menu.
#[component]
pub fn MobileNavHeading(children: Children) -> impl IntoView {
    view! { <div class=MENU_LABEL>{children()}</div> }
}

/// A line between groups of the mobile menu.
#[component]
pub fn MobileNavSeparator() -> impl IntoView {
    view! { <div role="separator" aria-orientation="horizontal" class=MENU_SEPARATOR></div> }
}
