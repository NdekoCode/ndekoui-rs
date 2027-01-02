use gpui::IntoElement;

use crate::components::avatar_generator::avatar_generator_01::AvatarGenerator01;
use crate::components::avatar_generator::avatar_generator_02::AvatarGenerator02;
use crate::components::avatar_generator::avatar_generator_03::AvatarGenerator03;
use crate::components::avatar_generator::avatar_generator_04::AvatarGenerator04;
use crate::components::avatar_generator::avatar_generator_05::AvatarGenerator05;
use crate::components::avatar_generator::avatar_generator_06::AvatarGenerator06;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "avatar-generator-01",
        frame: Frame::Compact,
        draw: || AvatarGenerator01::new().into_any_element(),
    },
    Page {
        name: "avatar-generator-02",
        frame: Frame::Wide,
        draw: || AvatarGenerator02::new().into_any_element(),
    },
    Page {
        name: "avatar-generator-03",
        frame: Frame::Full,
        draw: || AvatarGenerator03::new().into_any_element(),
    },
    Page {
        name: "avatar-generator-04",
        frame: Frame::Wide,
        draw: || AvatarGenerator04::new().into_any_element(),
    },
    Page {
        name: "avatar-generator-05",
        frame: Frame::Compact,
        draw: || AvatarGenerator05::new().into_any_element(),
    },
    Page {
        name: "avatar-generator-06",
        frame: Frame::Compact,
        draw: || AvatarGenerator06::new().into_any_element(),
    },
];
