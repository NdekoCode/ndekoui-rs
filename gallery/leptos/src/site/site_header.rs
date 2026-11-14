//! The bar at the top of the site's pages, as `app/_site/site-header.tsx`
//! draws it: the mark and the library's name at one end, the theme switch at
//! the other. The bar stays at the top, and once the page scrolls it takes a
//! tint, a blur and a hairline under it.
//!
//! ndekoui's bar also holds the site's sections, its search, the menu that
//! lists the sections on a phone and a link to star the repository. The
//! gallery has no other section to lead to, the search and the menu are built
//! on primitives still to port, and the gallery's repository is not published
//! yet, so the bar keeps its two ends. With no sections to centre between
//! them, it lays them out in a row instead of ndekoui's three columns, which
//! leaves both where they were.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::site::logo::NdekoUiLogo;
use crate::site::theme_toggle::ThemeToggle;

/// How far the page scrolls before the bar takes its tint.
const SCROLLED_AFTER_PX: f64 = 8.0;

const BAR: &str =
    "sticky top-0 z-40 transition-[background-color,box-shadow,backdrop-filter] duration-200";

const SCROLLED_BAR: &str = "bg-background/80 shadow-[0_1px_0_var(--border)] backdrop-blur-md";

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

#[component]
pub fn SiteHeader() -> impl IntoView {
    let is_scrolled = RwSignal::new(false);

    Effect::new(move |_| {
        is_scrolled.set(has_left_top());
        let read_scroll = move |_| is_scrolled.set(has_left_top());
        let listener = window_event_listener(ev::scroll, read_scroll);
        on_cleanup(move || listener.remove());
    });

    let bar_class = move || bar_class_of(is_scrolled.get());
    let scrolled_state = move || is_scrolled.get().to_string();
    view! {
        <header data-scrolled=scrolled_state class=bar_class>
            <div class="mx-auto flex h-16 w-full max-w-6xl items-center gap-4 px-4 md:px-6">
                <a
                    href="/"
                    class="focus-visible:ring-ring/25 flex w-fit items-center gap-2.5 rounded-lg text-[15px] font-semibold outline-none focus-visible:ring-[3px]"
                >
                    <NdekoUiLogo class="size-7" />
                    "ndekoui"
                </a>
                <div class="ml-auto flex items-center gap-1">
                    <ThemeToggle />
                </div>
            </div>
        </header>
    }
}
