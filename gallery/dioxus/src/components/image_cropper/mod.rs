//! The components of the `image_cropper` category, read from the registry
//! itself, so the gallery shows the very code that `cargo ndekoui add` copies
//! into a project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/image_cropper/image_cropper_01.rs"]
pub mod image_cropper_01;
#[path = "../../../../../registry/dioxus/components/image_cropper/image_cropper_02.rs"]
pub mod image_cropper_02;
#[path = "../../../../../registry/dioxus/components/image_cropper/image_cropper_03.rs"]
pub mod image_cropper_03;
#[path = "../../../../../registry/dioxus/components/image_cropper/image_cropper_04.rs"]
pub mod image_cropper_04;
#[path = "../../../../../registry/dioxus/components/image_cropper/image_cropper_05.rs"]
pub mod image_cropper_05;
#[path = "../../../../../registry/dioxus/components/image_cropper/image_cropper_06.rs"]
pub mod image_cropper_06;
#[path = "../../../../../registry/dioxus/components/image_cropper/image_cropper_07.rs"]
pub mod image_cropper_07;
#[path = "../../../../../registry/dioxus/components/image_cropper/image_cropper_08.rs"]
pub mod image_cropper_08;
#[path = "../../../../../registry/dioxus/components/image_cropper/image_cropper_09.rs"]
pub mod image_cropper_09;
#[path = "../../../../../registry/dioxus/components/image_cropper/image_cropper_10.rs"]
pub mod image_cropper_10;
#[path = "../../../../../registry/dioxus/components/image_cropper/image_cropper_11.rs"]
pub mod image_cropper_11;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/image_cropper/parts"]
pub mod parts {
    #[path = "cropped_image.rs"]
    pub mod cropped_image;
    #[path = "placeholder_image.rs"]
    pub mod placeholder_image;
    #[path = "zoom_spring.rs"]
    pub mod zoom_spring;
}
