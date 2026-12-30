use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::MenuIcon;
use ndekoui_leptos::menu::MenuLinkItem;
use ndekoui_leptos::position::Align;

use super::library_card::{LIBRARY_CARD, LibraryCardBody};
use super::navigation::{
    GUIDE_SECTIONS, LIBRARY_SECTIONS, LibrarySection, SectionLink, aria_current_of,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuTrigger,
};

// NOTE: the theme button sits between the menu button and the page edge. The panel runs past it, so its two margins match.
const PAGE_EDGE_OFFSET: f64 = -32.0;

const PANEL_GAP: f64 = 14.0;

const GUIDE_LINK: &str = "aria-[current=page]:text-primary-ink data-highlighted:bg-foreground/[0.06] flex h-11 items-center justify-center rounded-lg text-[13px] font-medium outline-none transition-colors";

#[component]
pub fn SectionMenu(path: StoredValue<String>) -> impl IntoView {
    let button = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&button, "md:hidden"]);
    let current_of = move |href: &str| path.with_value(|path| aria_current_of(path, href));
    let card_of = move |section: &'static LibrarySection| {
        let current = current_of(section.href);
        let is_current = current.is_some();
        view! {
            <MenuLinkItem href=section.href class=LIBRARY_CARD attr:aria-current=current>
                <LibraryCardBody section is_current />
            </MenuLinkItem>
        }
    };
    let guide_of = move |link: &'static SectionLink| {
        let current = current_of(link.href);
        view! {
            <MenuLinkItem href=link.href class=GUIDE_LINK attr:aria-current=current>
                {link.label}
            </MenuLinkItem>
        }
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label="Open the sections menu">
                <MenuIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent
                align=Align::End
                align_offset=PAGE_EDGE_OFFSET
                side_offset=PANEL_GAP
                class="w-[calc(100vw-2rem)] max-w-md rounded-xl p-1.5"
            >
                <div class="grid grid-cols-2 gap-1.5">
                    {LIBRARY_SECTIONS.iter().map(card_of).collect_view()}
                </div>
                <div class="mt-1.5 grid grid-cols-3 gap-1.5">
                    {GUIDE_SECTIONS.iter().map(guide_of).collect_view()}
                </div>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
