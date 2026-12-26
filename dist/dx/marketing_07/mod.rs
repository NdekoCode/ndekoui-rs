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

use dioxus::prelude::*;

use self::countdown::Countdown;
use self::feed::Feed;
use self::goal_figure::GoalFigure;
use self::hero::Hero;
use self::perks::Perks;
use self::share::Share;
use self::site_footer::SiteFooter;
use self::site_header::SiteHeader;

#[component]
pub fn Marketing07() -> Element {
    rsx! {
        div { class: "@container flex min-h-screen flex-col",
            SiteHeader {}
            main { class: "flex-1",
                Hero {}
                GoalFigure {}
                Feed {}
                Perks {}
                Countdown {}
                Share {}
            }
            SiteFooter {}
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
