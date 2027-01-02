use gpui::IntoElement;

use crate::components::diff_viewer::diff_viewer_01::DiffViewer01;
use crate::components::diff_viewer::diff_viewer_02::DiffViewer02;
use crate::components::diff_viewer::diff_viewer_03::DiffViewer03;
use crate::components::diff_viewer::diff_viewer_04::DiffViewer04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "diff-viewer-01",
        frame: Frame::Full,
        draw: || DiffViewer01::new().into_any_element(),
    },
    Page {
        name: "diff-viewer-02",
        frame: Frame::Wide,
        draw: || DiffViewer02::new().into_any_element(),
    },
    Page {
        name: "diff-viewer-03",
        frame: Frame::Wide,
        draw: || DiffViewer03::new().into_any_element(),
    },
    Page {
        name: "diff-viewer-04",
        frame: Frame::Full,
        draw: || DiffViewer04::new().into_any_element(),
    },
];
