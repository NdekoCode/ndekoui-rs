//! The bar at the top of the site's pages, as `app/_site/site-header.tsx`
//! draws it: the mark and the library's name, the switch between Leptos and
//! Dioxus, the site's sections, then the search, the menu that lists the
//! sections on a phone and the theme switch.
//! The bar stays at the top, and once the page scrolls it takes a tint, a
//! blur and a hairline under it. A short script follows the scroll
//! (`site/page_events.rs`).
//!
//! ndekoui's bar ends with a link to star the repository. The repository of
//! ndekoui-rs is not published yet, so the bar has no such link.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::MenuIcon;
use ndekoui_dioxus::menu::MenuLinkItem;
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::framework_switch::FrameworkSwitch;
use super::logo::NdekoUiLogo;
use super::navigation::{NAVIGATION, aria_current_of};
use super::page_events::use_page_events;
use super::site_search::SiteSearch;
use super::theme_toggle::ThemeToggle;
use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuTrigger,
};
use crate::path_of;

const BAR: &str =
    "sticky top-0 z-40 transition-[background-color,box-shadow,backdrop-filter] duration-200";

const SCROLLED_BAR: &str = "bg-background/80 shadow-[0_1px_0_var(--border)] backdrop-blur-md";

const ROW: &str =
    "mx-auto flex h-16 w-full items-center gap-4 px-4 md:grid md:grid-cols-[1fr_auto_1fr]";

const SECTION: &str = "text-muted-foreground aria-[current=page]:text-foreground hover:text-foreground focus-visible:ring-ring/25 relative rounded-full px-3 py-1.5 text-[13px] font-medium transition-colors outline-none focus-visible:ring-[3px]";

const HIGHLIGHT_TRAVEL: Transition = Transition::spring(0.3, 0.0);

/// Sends whether the page has scrolled more than 8px, at first and then each
/// time that changes, until it receives `null`.
const SCROLL_WATCH: &str = r#"
const scrolledAfterPx = 8;
const hasLeftTop = () => window.scrollY > scrolledAfterPx;
let isScrolled = hasLeftTop();
dioxus.send(isScrolled);
const readScroll = () => {
  const hasScrolled = hasLeftTop();
  if (hasScrolled === isScrolled) {
    return;
  }
  isScrolled = hasScrolled;
  dioxus.send(isScrolled);
};
window.addEventListener("scroll", readScroll, { passive: true });
await dioxus.recv();
window.removeEventListener("scroll", readScroll);
"#;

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
fn SectionMenu(path: String) -> Element {
    let button = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&button, "md:hidden"]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, aria_label: "Open the sections menu", MenuIcon {} }
            DropdownMenuContent { align: Align::End, class: "min-w-40",
                for link in NAVIGATION {
                    MenuLinkItem {
                        key: "{link.href}",
                        href: link.href,
                        class: MENU_ITEM,
                        aria_current: aria_current_of(&path, link.href),
                        {link.label}
                    }
                }
            }
        }
    }
}

/// The pill behind the section under the pointer, which slides from section
/// to section.
#[component]
fn SectionHighlight(travel: TravelGroup, transition: Transition) -> Element {
    let highlight = use_travel(travel, transition);
    rsx! {
        span {
            "data-ndekoui-travel": highlight.mark(),
            onmounted: move |event| highlight.on_mounted(event),
            "aria-hidden": "true",
            class: "bg-foreground/[0.06] absolute inset-0 rounded-full",
        }
    }
}

/// The sections in the bar.
#[component]
fn SectionNavigation(path: String) -> Element {
    let mut hovered = use_signal(|| None::<&'static str>);
    // The pill slides only while the pointer stays among the sections. Each
    // visit has a part of its own, so its first pill shows in its place.
    let mut visit = use_signal(|| 0_u32);
    let travel = use_travel_group();
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let transition = travel_transition_of(prefers_reduced_motion());
    let mut clear_hover = move || {
        hovered.set(None);
        visit += 1;
    };
    let visit_part = visit().to_string();
    rsx! {
        nav {
            "aria-label": "Sections",
            class: "hidden items-center md:flex",
            onpointerleave: move |_| clear_hover(),
            for link in NAVIGATION {
                a {
                    key: "{link.href}",
                    href: link.href,
                    "aria-current": aria_current_of(&path, link.href),
                    onpointerenter: move |_| hovered.set(Some(link.href)),
                    onfocus: move |_| hovered.set(Some(link.href)),
                    onblur: move |_| clear_hover(),
                    class: SECTION,
                    if hovered() == Some(link.href) {
                        SectionHighlight { travel: travel.part(&visit_part), transition }
                    }
                    span { class: "relative", {link.label} }
                }
            }
        }
    }
}

#[component]
pub fn SiteHeader(
    /// The home page runs wider than the catalogue, and its header lines up
    /// with it.
    #[props(default)]
    is_wide: bool,
) -> Element {
    let mut is_scrolled = use_signal(|| false);
    let follow_scroll = move |has_scrolled: bool| is_scrolled.set(has_scrolled);
    use_page_events(SCROLL_WATCH, follow_scroll);
    let bar_class = bar_class_of(is_scrolled());
    let row_class = cn(&[ROW, container_width_of(is_wide)]);
    let route = history().current_route();
    let path = path_of(&route);
    rsx! {
        header { "data-scrolled": "{is_scrolled}", class: "{bar_class}",
            div { class: "{row_class}",
                div { class: "flex items-center gap-3 md:gap-2 lg:gap-3",
                    a {
                        href: "/",
                        class: "focus-visible:ring-ring/25 flex w-fit items-center gap-2.5 rounded-lg text-[15px] font-semibold outline-none focus-visible:ring-[3px]",
                        NdekoUiLogo { class: "size-7" }
                        span { class: "md:max-lg:sr-only", "ndekoui" }
                    }
                    FrameworkSwitch {}
                }
                SectionNavigation { path }
                div { class: "ml-auto flex items-center gap-1 md:justify-self-end",
                    SiteSearch {}
                    SectionMenu { path }
                    ThemeToggle {}
                }
            }
        }
    }
}
