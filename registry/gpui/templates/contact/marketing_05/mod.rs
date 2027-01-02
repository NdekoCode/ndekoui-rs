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

use gpui::Role;
use ndekoui_gpui::prelude::*;

use self::contact::Contact;
use self::faq::Faq;
use self::site_footer::SiteFooter;
use self::site_header::SiteHeader;

pub struct Marketing05 {
    key: Key,
}

component!(Marketing05);
ndekoui_gpui::default_new!(Marketing05);

#[allow(dead_code)]
impl Marketing05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Marketing05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().min_h(vh(100.0)).flex_col())
            .child(SiteHeader::new())
            .child(
                div()
                    .look(Look::new().flex_1())
                    .role(Role::Main)
                    .child(Contact::new())
                    .child(Faq::new()),
            )
            .child(SiteFooter::new())
    }
}
