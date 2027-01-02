use gpui::IntoElement;

use crate::components::questionnaire::questionnaire_01::Questionnaire01;
use crate::components::questionnaire::questionnaire_02::Questionnaire02;
use crate::components::questionnaire::questionnaire_03::Questionnaire03;
use crate::components::questionnaire::questionnaire_04::Questionnaire04;
use crate::components::questionnaire::questionnaire_05::Questionnaire05;
use crate::components::questionnaire::questionnaire_06::Questionnaire06;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "questionnaire-01",
        frame: Frame::Compact,
        draw: || Questionnaire01::new().into_any_element(),
    },
    Page {
        name: "questionnaire-02",
        frame: Frame::Wide,
        draw: || Questionnaire02::new().into_any_element(),
    },
    Page {
        name: "questionnaire-03",
        frame: Frame::Wide,
        draw: || Questionnaire03::new().into_any_element(),
    },
    Page {
        name: "questionnaire-04",
        frame: Frame::Compact,
        draw: || Questionnaire04::new().into_any_element(),
    },
    Page {
        name: "questionnaire-05",
        frame: Frame::Wide,
        draw: || Questionnaire05::new().into_any_element(),
    },
    Page {
        name: "questionnaire-06",
        frame: Frame::Compact,
        draw: || Questionnaire06::new().into_any_element(),
    },
];
