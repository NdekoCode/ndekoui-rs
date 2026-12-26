use dioxus::prelude::*;

use super::site_header::SiteHeader;

#[component]
pub fn SiteShell(children: Element) -> Element {
    rsx! {
        SiteHeader {}
        main { class: "mx-auto w-full max-w-6xl px-4 py-8 md:px-6 md:py-10", {children} }
    }
}
