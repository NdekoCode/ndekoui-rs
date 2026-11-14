//! The bar at the top of the site's pages, as `app/_site/site-header.tsx`
//! draws it: the mark and the library's name at one end. The bar stays at
//! the top.
//!
//! ndekoui's bar also holds the site's sections, its search, the menu that
//! lists the sections on a phone and a link to star the repository. The
//! gallery has no other section to lead to, the search and the menu are built
//! on primitives still to port, and the gallery's repository is not published
//! yet, so the bar keeps only what sits at its ends. With no sections to
//! centre between them, it lays its ends out in a row instead of ndekoui's
//! three columns, which leaves each where it was.

use dioxus::prelude::*;

use super::logo::NdekoUiLogo;

const BAR: &str =
    "sticky top-0 z-40 transition-[background-color,box-shadow,backdrop-filter] duration-200";

#[component]
pub fn SiteHeader() -> Element {
    rsx! {
        header { class: BAR,
            div { class: "mx-auto flex h-16 w-full max-w-6xl items-center gap-4 px-4 md:px-6",
                a {
                    href: "/",
                    class: "focus-visible:ring-ring/25 flex w-fit items-center gap-2.5 rounded-lg text-[15px] font-semibold outline-none focus-visible:ring-[3px]",
                    NdekoUiLogo { class: "size-7" }
                    "ndekoui"
                }
            }
        }
    }
}
