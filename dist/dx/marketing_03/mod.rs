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

use dioxus::prelude::*;

use self::faq::Faq;
use self::pricing::Pricing;
use self::site_footer::SiteFooter;
use self::site_header::SiteHeader;

#[component]
pub fn Marketing03() -> Element {
    rsx! {
        div { class: "flex min-h-screen flex-col",
            SiteHeader {}
            main { class: "flex-1",
                Pricing {}
                Faq {}
            }
            SiteFooter {}
        }
    }
}
