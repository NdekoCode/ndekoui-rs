//! The bar at the top of the site's pages, as `app/_site/site-header.tsx`
//! draws it: the mark and the library's name at one end, the theme switch at
//! the other. The bar stays at the top, and once the page scrolls it takes a
//! tint, a blur and a hairline under it. A short script follows the scroll
//! (`site/page_events.rs`).
//!
//! ndekoui's bar also holds the site's sections, its search, the menu that
//! lists the sections on a phone and a link to star the repository. The
//! gallery has no other section to lead to, the search and the menu are built
//! on primitives still to port, and the gallery's repository is not published
//! yet, so the bar keeps only what sits at its ends. With no sections to
//! centre between them, it lays its ends out in a row instead of ndekoui's
//! three columns, which leaves each where it was.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::logo::NdekoUiLogo;
use super::page_events::use_page_events;
use super::theme_toggle::ThemeToggle;

const BAR: &str =
    "sticky top-0 z-40 transition-[background-color,box-shadow,backdrop-filter] duration-200";

const SCROLLED_BAR: &str = "bg-background/80 shadow-[0_1px_0_var(--border)] backdrop-blur-md";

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

#[component]
pub fn SiteHeader() -> Element {
    let mut is_scrolled = use_signal(|| false);
    let follow_scroll = move |has_scrolled: bool| is_scrolled.set(has_scrolled);
    use_page_events(SCROLL_WATCH, follow_scroll);
    let bar_class = bar_class_of(is_scrolled());
    rsx! {
        header { "data-scrolled": "{is_scrolled}", class: "{bar_class}",
            div { class: "mx-auto flex h-16 w-full max-w-6xl items-center gap-4 px-4 md:px-6",
                a {
                    href: "/",
                    class: "focus-visible:ring-ring/25 flex w-fit items-center gap-2.5 rounded-lg text-[15px] font-semibold outline-none focus-visible:ring-[3px]",
                    NdekoUiLogo { class: "size-7" }
                    "ndekoui"
                }
                div { class: "ml-auto flex items-center gap-1", ThemeToggle {} }
            }
        }
    }
}
