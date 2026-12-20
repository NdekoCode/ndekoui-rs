pub mod brand_mark;
pub mod changelog;
pub mod data;
pub mod desktop_nav;
pub mod mobile_menu;
pub mod newsletter_form;
pub mod release_entry;
pub mod site_footer;
pub mod site_header;

use leptos::prelude::*;

use self::changelog::Changelog;
use self::site_footer::SiteFooter;
use self::site_header::SiteHeader;

/// A changelog page: the site navbar, the releases newest first with a
/// "Load more" button, and the site footer with a newsletter form.
#[component]
pub fn Marketing04() -> impl IntoView {
    view! {
        <div class="flex min-h-screen flex-col">
            <SiteHeader />
            <main class="flex-1">
                <Changelog />
            </main>
            <SiteFooter />
        </div>
    }
}
