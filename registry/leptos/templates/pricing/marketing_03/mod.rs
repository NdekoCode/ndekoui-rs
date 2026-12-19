pub mod brand_mark;
pub mod data;
pub mod faq;
pub mod feature_table;
pub mod mobile_sheet;
pub mod nav_links;
pub mod pricing;
pub mod section_link;
pub mod site_footer;
pub mod site_header;

use leptos::prelude::*;

use self::faq::Faq;
use self::pricing::Pricing;
use self::site_footer::SiteFooter;
use self::site_header::SiteHeader;

/// A pricing page: the floating header, one per-seat plan with its total
/// beside everything it includes, the plan's questions and the footer.
#[component]
pub fn Marketing03() -> impl IntoView {
    view! {
        <div class="flex min-h-screen flex-col">
            <SiteHeader />
            <main class="flex-1">
                <Pricing />
                <Faq />
            </main>
            <SiteFooter />
        </div>
    }
}
