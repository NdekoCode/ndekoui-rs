use gpui::IntoElement;

use crate::components::file_upload::file_upload_01::FileUpload01;
use crate::components::file_upload::file_upload_02::FileUpload02;
use crate::components::file_upload::file_upload_03::FileUpload03;
use crate::components::file_upload::file_upload_04::FileUpload04;
use crate::components::file_upload::file_upload_05::FileUpload05;
use crate::components::file_upload::file_upload_06::FileUpload06;
use crate::components::file_upload::file_upload_07::FileUpload07;
use crate::components::file_upload::file_upload_08::FileUpload08;
use crate::components::file_upload::file_upload_09::FileUpload09;
use crate::components::file_upload::file_upload_10::FileUpload10;
use crate::components::file_upload::file_upload_11::FileUpload11;
use crate::components::file_upload::file_upload_12::FileUpload12;
use crate::components::file_upload::file_upload_13::FileUpload13;
use crate::components::file_upload::file_upload_14::FileUpload14;
use crate::components::file_upload::file_upload_15::FileUpload15;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "file-upload-01",
        frame: Frame::Wide,
        draw: || FileUpload01::new().into_any_element(),
    },
    Page {
        name: "file-upload-02",
        frame: Frame::Wide,
        draw: || FileUpload02::new().into_any_element(),
    },
    Page {
        name: "file-upload-03",
        frame: Frame::Wide,
        draw: || FileUpload03::new().into_any_element(),
    },
    Page {
        name: "file-upload-04",
        frame: Frame::Wide,
        draw: || FileUpload04::new().into_any_element(),
    },
    Page {
        name: "file-upload-05",
        frame: Frame::Wide,
        draw: || FileUpload05::new().into_any_element(),
    },
    Page {
        name: "file-upload-06",
        frame: Frame::Wide,
        draw: || FileUpload06::new().into_any_element(),
    },
    Page {
        name: "file-upload-07",
        frame: Frame::Wide,
        draw: || FileUpload07::new().into_any_element(),
    },
    Page {
        name: "file-upload-08",
        frame: Frame::Wide,
        draw: || FileUpload08::new().into_any_element(),
    },
    Page {
        name: "file-upload-09",
        frame: Frame::Wide,
        draw: || FileUpload09::new().into_any_element(),
    },
    Page {
        name: "file-upload-10",
        frame: Frame::Wide,
        draw: || FileUpload10::new().into_any_element(),
    },
    Page {
        name: "file-upload-11",
        frame: Frame::Full,
        draw: || FileUpload11::new().into_any_element(),
    },
    Page {
        name: "file-upload-12",
        frame: Frame::Wide,
        draw: || FileUpload12::new().into_any_element(),
    },
    Page {
        name: "file-upload-13",
        frame: Frame::Wide,
        draw: || FileUpload13::new().into_any_element(),
    },
    Page {
        name: "file-upload-14",
        frame: Frame::Wide,
        draw: || FileUpload14::new().into_any_element(),
    },
    Page {
        name: "file-upload-15",
        frame: Frame::Wide,
        draw: || FileUpload15::new().into_any_element(),
    },
];
