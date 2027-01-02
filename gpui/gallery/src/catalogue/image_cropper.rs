use gpui::IntoElement;

use crate::components::image_cropper::image_cropper_01::ImageCropper01;
use crate::components::image_cropper::image_cropper_02::ImageCropper02;
use crate::components::image_cropper::image_cropper_03::ImageCropper03;
use crate::components::image_cropper::image_cropper_04::ImageCropper04;
use crate::components::image_cropper::image_cropper_05::ImageCropper05;
use crate::components::image_cropper::image_cropper_06::ImageCropper06;
use crate::components::image_cropper::image_cropper_07::ImageCropper07;
use crate::components::image_cropper::image_cropper_08::ImageCropper08;
use crate::components::image_cropper::image_cropper_09::ImageCropper09;
use crate::components::image_cropper::image_cropper_10::ImageCropper10;
use crate::components::image_cropper::image_cropper_11::ImageCropper11;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "image-cropper-01",
        frame: Frame::Wide,
        draw: || ImageCropper01::new().into_any_element(),
    },
    Page {
        name: "image-cropper-02",
        frame: Frame::Wide,
        draw: || ImageCropper02::new().into_any_element(),
    },
    Page {
        name: "image-cropper-03",
        frame: Frame::Wide,
        draw: || ImageCropper03::new().into_any_element(),
    },
    Page {
        name: "image-cropper-04",
        frame: Frame::Wide,
        draw: || ImageCropper04::new().into_any_element(),
    },
    Page {
        name: "image-cropper-05",
        frame: Frame::Wide,
        draw: || ImageCropper05::new().into_any_element(),
    },
    Page {
        name: "image-cropper-06",
        frame: Frame::Wide,
        draw: || ImageCropper06::new().into_any_element(),
    },
    Page {
        name: "image-cropper-07",
        frame: Frame::Wide,
        draw: || ImageCropper07::new().into_any_element(),
    },
    Page {
        name: "image-cropper-08",
        frame: Frame::Wide,
        draw: || ImageCropper08::new().into_any_element(),
    },
    Page {
        name: "image-cropper-09",
        frame: Frame::Wide,
        draw: || ImageCropper09::new().into_any_element(),
    },
    Page {
        name: "image-cropper-10",
        frame: Frame::Wide,
        draw: || ImageCropper10::new().into_any_element(),
    },
    Page {
        name: "image-cropper-11",
        frame: Frame::Wide,
        draw: || ImageCropper11::new().into_any_element(),
    },
];
