use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::object_url::use_object_url;

use crate::components::ui::skeleton::Skeleton;

const DEFAULT_MEDIA_TYPE: &str = "image/png";

const PICTURE: &str = "h-auto max-w-full overflow-hidden rounded-lg transition-opacity duration-200 starting:opacity-0";

const PLACEHOLDER: &str = "aspect-square w-full max-w-sm rounded-lg";

fn has_text(text: Option<&str>) -> bool {
    text.is_some_and(|text| !text.is_empty())
}

fn data_url_of(base64: Option<&str>, media_type: &str) -> Option<String> {
    let has_base64 = has_text(base64);
    if !has_base64 {
        return None;
    }
    let base64 = base64.unwrap_or_default();
    Some(format!("data:{media_type};base64,{base64}"))
}

fn raw_bytes_of(base64: Option<&str>, uint8_array: Option<Vec<u8>>) -> Option<Vec<u8>> {
    let has_base64 = has_text(base64);
    if has_base64 {
        return None;
    }
    uint8_array
}

#[component]
pub fn Image(
    #[props(into)] base64: Option<String>,
    uint8_array: Option<Vec<u8>>,
    #[props(into, default = String::from(DEFAULT_MEDIA_TYPE))] media_type: String,
    #[props(into)] alt: String,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes, extends = img)] attributes: Vec<Attribute>,
) -> Element {
    let data_url = data_url_of(base64.as_deref(), &media_type);
    let raw_bytes = raw_bytes_of(base64.as_deref(), uint8_array);
    let has_data_url = data_url.is_some();
    let has_raw_bytes = raw_bytes.is_some();
    let has_picture = has_data_url || has_raw_bytes;
    let object_url = use_object_url(raw_bytes, media_type);
    let caller_classes = class.unwrap_or_default();

    if !has_picture {
        let placeholder_classes = cn(&[PLACEHOLDER, &caller_classes]);
        return rsx! {
            Skeleton {
                role: "img",
                aria_label: alt,
                aria_hidden: false,
                class: placeholder_classes,
            }
        };
    }
    let source = data_url.or(object_url);
    let picture_classes = cn(&[PICTURE, &caller_classes]);

    rsx! {
        img {
            "data-slot": "image",
            src: source,
            alt,
            class: picture_classes,
            ..attributes,
        }
    }
}
