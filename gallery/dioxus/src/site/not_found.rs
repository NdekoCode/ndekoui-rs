//! The page for an address the gallery does not know, as `app/not-found.tsx`
//! words it, in the site's frame. The gallery's catalogue is its home page,
//! so ndekoui's two links, to the components and to the home page, become
//! one.

use dioxus::prelude::*;

use super::site_shell::SiteShell;
use crate::components::ui::button::Button;

#[component]
pub fn NotFound() -> Element {
    rsx! {
        SiteShell {
            section { class: "mx-auto flex max-w-md flex-col items-center gap-4 py-24 text-center",
                span { class: "keycap-3d text-muted-foreground flex h-8 items-center rounded-md px-2.5 font-mono text-xs font-medium",
                    "404"
                }
                h1 { class: "text-2xl font-semibold text-balance", "This page does not exist" }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "The link may be old, or the item moved to another category. The catalogue lists everything that is published."
                }
                div { class: "flex flex-wrap justify-center gap-2",
                    Button { href: "/kit", "Browse the catalogue" }
                }
            }
        }
    }
}
