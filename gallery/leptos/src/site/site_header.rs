//! The bar at the top of the site's pages, as `app/_site/site-header.tsx`
//! draws it: the mark and the library's name, the switch between Leptos and
//! Dioxus, the site's sections, then the search, the menu that lists the
//! sections on a phone and the theme switch.
//! The bar stays at the top, and once the page scrolls it takes a tint, a
//! blur and a hairline under it.
//!
//! ndekoui's bar ends with a link to star the repository. The repository of
//! ndekoui-rs is not published yet, so the bar has no such link.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::MenuIcon;
use ndekoui_leptos::menu::MenuLinkItem;
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::use_prefers_reduced_motion;

use super::framework_switch::FrameworkSwitch;
use super::logo::NdekoUiLogo;
use super::navigation::{NAVIGATION, SectionLink, aria_current_of};
use super::site_search::SiteSearch;
use super::theme_toggle::ThemeToggle;
use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuTrigger,
};

/// How far the page scrolls before the bar takes its tint.
const SCROLLED_AFTER_PX: f64 = 8.0;

const BAR: &str =
    "sticky top-0 z-40 transition-[background-color,box-shadow,backdrop-filter] duration-200";

const SCROLLED_BAR: &str = "bg-background/80 shadow-[0_1px_0_var(--border)] backdrop-blur-md";

const ROW: &str =
    "mx-auto flex h-16 w-full items-center gap-4 px-4 md:grid md:grid-cols-[1fr_auto_1fr]";

const SECTION: &str = "text-muted-foreground aria-[current=page]:text-foreground hover:text-foreground focus-visible:ring-ring/25 relative rounded-full px-3 py-1.5 text-[13px] font-medium transition-colors outline-none focus-visible:ring-[3px]";

const HIGHLIGHT_TRAVEL: Transition = Transition::spring(0.3, 0.0);

fn has_left_top() -> bool {
    let scroll_y = window().scroll_y().unwrap_or_default();
    scroll_y > SCROLLED_AFTER_PX
}

fn bar_class_of(is_scrolled: bool) -> String {
    if is_scrolled {
        return cn(&[BAR, SCROLLED_BAR]);
    }
    BAR.to_string()
}

fn container_width_of(is_wide: bool) -> &'static str {
    if is_wide {
        return "max-w-7xl md:px-8";
    }
    "max-w-6xl md:px-6"
}

fn travel_transition_of(prefers_reduced_motion: bool) -> Transition {
    if prefers_reduced_motion {
        return Transition::Instant;
    }
    HIGHLIGHT_TRAVEL
}

/// The sections in a menu, on a phone.
#[component]
fn SectionMenu(path: StoredValue<String>) -> impl IntoView {
    let button = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&button, "md:hidden"]);
    let item_of = move |link: &'static SectionLink| {
        let current = path.with_value(|path| aria_current_of(path, link.href));
        view! {
            <MenuLinkItem href=link.href class=MENU_ITEM attr:aria-current=current>
                {link.label}
            </MenuLinkItem>
        }
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label="Open the sections menu">
                <MenuIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="min-w-40">
                {NAVIGATION.iter().map(item_of).collect_view()}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// The pill behind the section under the pointer, which slides from section
/// to section.
#[component]
fn SectionHighlight(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let highlight = use_travel(travel, transition);
    view! {
        <span
            node_ref=highlight.node()
            aria-hidden="true"
            class="bg-foreground/[0.06] absolute inset-0 rounded-full"
        ></span>
    }
}

/// The sections in the bar.
#[component]
fn SectionNavigation(path: StoredValue<String>) -> impl IntoView {
    let hovered = RwSignal::new(None::<&'static str>);
    // The pill slides only while the pointer stays among the sections. Each
    // visit has a part of its own, so its first pill shows in its place.
    let visit = RwSignal::new(0_u32);
    let travel = use_travel_group();
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || travel_transition_of(prefers_reduced_motion.get()));
    let clear_hover = move || {
        hovered.set(None);
        visit.update(|visit| *visit += 1);
    };
    let link_of = move |link: &'static SectionLink| {
        let current = path.with_value(|path| aria_current_of(path, link.href));
        let is_hovered = Memo::new(move |_| hovered.get() == Some(link.href));
        let show_hover = move || hovered.set(Some(link.href));
        let highlight = move || {
            let is_shown = is_hovered.get();
            is_shown.then(|| {
                let visit = visit.get_untracked().to_string();
                let travel = travel.part(&visit);
                view! { <SectionHighlight travel transition /> }
            })
        };
        view! {
            <a
                href=link.href
                aria-current=current
                on:pointerenter=move |_| show_hover()
                on:focus=move |_| show_hover()
                on:blur=move |_| clear_hover()
                class=SECTION
            >
                {highlight}
                <span class="relative">{link.label}</span>
            </a>
        }
    };
    view! {
        <nav
            aria-label="Sections"
            class="hidden items-center md:flex"
            on:pointerleave=move |_| clear_hover()
        >
            {NAVIGATION.iter().map(link_of).collect_view()}
        </nav>
    }
}

#[component]
pub fn SiteHeader(
    /// The home page runs wider than the catalogue, and its header lines up
    /// with it.
    #[prop(optional)]
    is_wide: bool,
) -> impl IntoView {
    let is_scrolled = RwSignal::new(false);

    Effect::new(move |_| {
        is_scrolled.set(has_left_top());
        let read_scroll = move |_| is_scrolled.set(has_left_top());
        let listener = window_event_listener(ev::scroll, read_scroll);
        on_cleanup(move || listener.remove());
    });

    let location = window().location();
    let path = location.pathname().unwrap_or_default();
    let path = StoredValue::new(path);
    let bar_class = move || bar_class_of(is_scrolled.get());
    let scrolled_state = move || is_scrolled.get().to_string();
    let row_class = cn(&[ROW, container_width_of(is_wide)]);
    view! {
        <header data-scrolled=scrolled_state class=bar_class>
            <div class=row_class>
                <div class="flex items-center gap-3 md:gap-2 lg:gap-3">
                    <a
                        href="/"
                        class="focus-visible:ring-ring/25 flex w-fit items-center gap-2.5 rounded-lg text-[15px] font-semibold outline-none focus-visible:ring-[3px]"
                    >
                        <NdekoUiLogo class="size-7" />
                        <span class="md:max-lg:sr-only">"ndekoui"</span>
                    </a>
                    <FrameworkSwitch />
                </div>
                <SectionNavigation path />
                <div class="ml-auto flex items-center gap-1 md:justify-self-end">
                    <SiteSearch />
                    <SectionMenu path />
                    <ThemeToggle />
                </div>
            </div>
        </header>
    }
}
