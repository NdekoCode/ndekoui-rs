use leptos::prelude::*;

use crate::site::site_header::SiteHeader;

#[component]
pub fn SiteShell(children: Children) -> impl IntoView {
    view! {
        <SiteHeader />
        <main class="mx-auto w-full max-w-6xl px-4 py-8 md:px-6 md:py-10">{children()}</main>
    }
}
