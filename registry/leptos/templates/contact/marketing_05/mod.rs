pub mod brand_mark;
pub mod contact;
pub mod contact_form;
pub mod data;
pub mod faq;
pub mod mobile_sheet;
pub mod nav_links;
pub mod section_link;
pub mod site_footer;
pub mod site_header;
pub mod validation;

use leptos::prelude::*;

use self::contact::Contact;
use self::faq::Faq;
use self::site_footer::SiteFooter;
use self::site_header::SiteHeader;

#[component]
pub fn Marketing05() -> impl IntoView {
    view! {
        <div class="flex min-h-screen flex-col">
            <SiteHeader />
            <main class="flex-1">
                <Contact />
                <Faq />
            </main>
            <SiteFooter />
        </div>
    }
}
