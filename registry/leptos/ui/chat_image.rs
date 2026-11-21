// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::object_url::use_object_url;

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
fn raw_bytes_of(base64: Option<String>, uint8_array: Option<Vec<u8>>) -> Option<Vec<u8>> {
    let has_base64 = has_text(base64.as_deref());
    if has_base64 {
        return None;
    }
    uint8_array
}

/// A picture an assistant generated, drawn from its base64 text or from
/// its bytes, as the AI SDK hands them over. Until it has either, a
/// pulsing placeholder stands in, which screen readers read as the
/// picture. Attributes added with `attr:` land on the picture, and on the
/// placeholder while there is no picture.
#[component]
pub fn Image(
    /// The picture as base64 text.
    #[prop(into, optional)]
    base64: MaybeProp<String>,
    /// The picture's bytes, used when there is no base64 text.
    #[prop(into, optional)]
    uint8_array: MaybeProp<Vec<u8>>,
    #[prop(into, default = String::from(DEFAULT_MEDIA_TYPE).into())] media_type: Signal<String>,
    #[prop(into)] alt: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let data_url = Signal::derive(move || {
        let shown_base64 = base64.get();
        let shown_media_type = media_type.get();
        data_url_of(shown_base64.as_deref(), &shown_media_type)
    });
    let raw_bytes = Signal::derive(move || {
        let shown_base64 = base64.get();
        let shown_bytes = uint8_array.get();
        raw_bytes_of(shown_base64, shown_bytes)
    });
    let object_url = use_object_url(raw_bytes, media_type);
    let has_picture = move || {
        let has_data_url = data_url.with(Option::is_some);
        let has_raw_bytes = raw_bytes.with(Option::is_some);
        has_data_url || has_raw_bytes
    };
    let source = move || {
        let shown_data_url = data_url.get();
        shown_data_url.or_else(|| object_url.get())
    };
    let picture_classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[PICTURE, &caller_classes])
    };
    let placeholder_classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[PLACEHOLDER, &caller_classes])
    });
    let placeholder = move || {
        view! {
            <Skeleton
                attr:role="img"
                attr:aria-label=alt
                aria_hidden=false
                class=placeholder_classes
            />
        }
    };

    view! {
        <Show when=has_picture fallback=placeholder>
            <img data-slot="image" src=source alt=alt class=picture_classes />
        </Show>
    }
}
