// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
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

/// The `data:` URL of `base64` text, when there is some.
fn data_url_of(base64: Option<&str>, media_type: &str) -> Option<String> {
    let has_base64 = has_text(base64);
    if !has_base64 {
        return None;
    }
    let base64 = base64.unwrap_or_default();
    Some(format!("data:{media_type};base64,{base64}"))
}

/// The bytes the picture draws from, when it has no base64 text.
fn raw_bytes_of(base64: Option<&str>, uint8_array: Option<Vec<u8>>) -> Option<Vec<u8>> {
    let has_base64 = has_text(base64);
    if has_base64 {
        return None;
    }
    uint8_array
}

/// A picture an assistant generated, drawn from its base64 text or from
/// its bytes, as the AI SDK hands them over. Until it has either, a
/// pulsing placeholder stands in, which screen readers read as the
/// picture. Its other attributes land on the picture.
#[component]
pub fn Image(
    /// The picture as base64 text.
    #[props(into)]
    base64: Option<String>,
    /// The picture's bytes, used when there is no base64 text.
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
