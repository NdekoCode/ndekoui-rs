//! The frame of the site's pages, as `SiteShell` in `app/_site/site-shell.tsx`
//! draws it: the site's bar above a centred column. The font, the colours and
//! the full height come from the frame every page of the gallery shares
//! (`BARE_SHELL` in `main.rs`), as ndekoui's two shells share them. ndekoui's
//! shells also hold the providers of the tooltips and the toasts, which come
//! with those primitives.

use leptos::prelude::*;

use crate::site::site_header::SiteHeader;

#[component]
pub fn SiteShell(children: Children) -> impl IntoView {
    view! {
        <SiteHeader />
        <main class="mx-auto w-full max-w-6xl px-4 py-8 md:px-6 md:py-10">{children()}</main>
    }
}
