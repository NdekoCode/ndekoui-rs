use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::MenuIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::sheet::{
    Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle,
    SheetTrigger,
};

use super::brand_mark::TallypotMark;
use super::data::{BRAND, HEADER, NavLink};
use super::section_link::{scroll_to_section, section_hash_of};

const LINK: &str = "text-foreground hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-11 items-center rounded-md px-3 text-base font-medium transition-colors outline-none focus-visible:ring-[3px]";

/// The sheet's exit (`data-ending-style:duration-200`). The sheet has no
/// `on_open_change_complete`, so a followed section link waits this long
/// before the page scrolls, once the sheet has gone and the page is free.
const SHEET_EXIT_MS: u64 = 200;

/// The menu on phones: a sheet from the right with the same links and the
/// reservation at its foot. Following a link closes it; a link to a
/// section of this page scrolls there once the sheet has gone.
#[component]
pub fn MobileSheet(links: &'static [NavLink]) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let open = Signal::derive(move || is_open.get());
    let trigger_variant = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    let trigger_class = cn(&[&trigger_variant, "@3xl:hidden"]);
    let follow_link = move |href: &'static str, event: ev::MouseEvent| {
        is_open.set(false);
        let Some(hash) = section_hash_of(href) else {
            return;
        };
        event.prevent_default();
        start_timeout(move || scroll_to_section(hash), SHEET_EXIT_MS);
    };
    let link_of = move |link: &'static NavLink| {
        let href = link.href;
        view! {
            <li>
                <a href=href on:click=move |event| follow_link(href, event) class=LINK>
                    {link.label}
                </a>
            </li>
        }
    };
    // Built inside the sheet, so the rows see its context.
    let items = move || {
        let rows = links.iter().map(link_of);
        rows.collect_view()
    };
    let follow_action = move |event: ev::MouseEvent| follow_link(HEADER.action_href, event);
    view! {
        <Sheet open=open on_open_change=move |value: bool| is_open.set(value)>
            <SheetTrigger class=trigger_class attr:aria-label="Open menu">
                <MenuIcon />
            </SheetTrigger>
            <SheetContent side=SheetSide::Right>
                <SheetHeader>
                    <SheetTitle class="flex items-center gap-2">
                        <TallypotMark />
                        {BRAND.name}
                    </SheetTitle>
                    <SheetDescription>{BRAND.tagline}</SheetDescription>
                </SheetHeader>
                <nav aria-label="Main">
                    <ul class="flex flex-col gap-0.5">{items}</ul>
                </nav>
                <SheetFooter>
                    <Button size=ButtonSize::Lg href=HEADER.action_href on_click=follow_action>
                        {HEADER.action}
                    </Button>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
