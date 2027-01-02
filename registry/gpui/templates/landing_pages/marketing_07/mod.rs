use gpui::Role;
use ndekoui_gpui::prelude::*;

use self::countdown::Countdown;
use self::feed::Feed;
use self::goal_figure::GoalFigure;
use self::hero::Hero;
use self::perks::Perks;
use self::share::Share;
use self::site_footer::SiteFooter;
use self::site_header::SiteHeader;

pub struct Marketing07 {
    key: Key,
}

component!(Marketing07);
ndekoui_gpui::default_new!(Marketing07);

#[allow(dead_code)]
impl Marketing07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Marketing07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().container().flex().min_h(vh(100.0)).flex_col())
            .child(SiteHeader::new())
            .child(
                div()
                    .look(Look::new().flex_1())
                    .role(Role::Main)
                    .child(Hero::new())
                    .child(GoalFigure::new())
                    .child(Feed::new())
                    .child(Perks::new())
                    .child(Countdown::new())
                    .child(Share::new()),
            )
            .child(SiteFooter::new())
    }
}
pub mod brand_mark;
pub mod countdown;
pub mod cover_card;
pub mod cover_math;
pub mod coverflow;
pub mod data;
pub mod feed;
pub mod feed_session;
pub mod flap_digit;
pub mod goal_figure;
pub mod hero;
pub mod mobile_sheet;
pub mod money;
pub mod nav_links;
pub mod perks;
pub mod perks_path;
pub mod pop_shape;
pub mod reveal;
pub mod section_link;
pub mod share;
pub mod share_session;
pub mod site_footer;
pub mod site_header;
