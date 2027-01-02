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

use gpui::Role;
use ndekoui_gpui::prelude::*;

use self::faq::Faq;
use self::pricing::Pricing;
use self::site_footer::SiteFooter;
use self::site_header::SiteHeader;

pub struct Marketing03 {
    key: Key,
}

component!(Marketing03);
ndekoui_gpui::default_new!(Marketing03);

#[allow(dead_code)]
impl Marketing03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Marketing03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().min_h(vh(100.0)).flex_col())
            .child(SiteHeader::new())
            .child(
                div()
                    .look(Look::new().flex_1())
                    .role(Role::Main)
                    .child(Pricing::new())
                    .child(Faq::new()),
            )
            .child(SiteFooter::new())
    }
}
