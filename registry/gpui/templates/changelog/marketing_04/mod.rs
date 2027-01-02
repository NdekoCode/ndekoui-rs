pub mod brand_mark;
pub mod changelog;
pub mod data;
pub mod desktop_nav;
pub mod mobile_menu;
pub mod newsletter_form;
pub mod release_entry;
pub mod site_footer;
pub mod site_header;

use gpui::Role;
use ndekoui_gpui::prelude::*;

use self::changelog::Changelog;
use self::site_footer::SiteFooter;
use self::site_header::SiteHeader;

pub struct Marketing04 {
    key: Key,
}

component!(Marketing04);
ndekoui_gpui::default_new!(Marketing04);

#[allow(dead_code)]
impl Marketing04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Marketing04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().min_h(vh(100.0)).flex_col())
            .child(SiteHeader::new())
            .child(
                div()
                    .look(Look::new().flex_1())
                    .role(Role::Main)
                    .child(Changelog::new()),
            )
            .child(SiteFooter::new())
    }
}
