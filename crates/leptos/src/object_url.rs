//! A `blob:` URL for bytes, as `URL.createObjectURL(new Blob([bytes],
//! { type }))` makes one in React, revoked once the bytes change or the part
//! that asked for it goes.
//!
//! ```ignore
//! let url = use_object_url(bytes, media_type);
//! view! { <img src=move || url.get() alt="" /> }
//! ```

use js_sys::{Array, Uint8Array};
use leptos::prelude::*;
use web_sys::{Blob, BlobPropertyBag, Url};

/// A `blob:` URL for `bytes` of `media_type`, made in the browser once the
/// part has mounted, so the server render has none. It is revoked when the
/// bytes or the type change, and when the part goes. No bytes give no URL.
pub fn use_object_url(
    bytes: impl Into<Signal<Option<Vec<u8>>>>,
    media_type: impl Into<Signal<String>>,
) -> Signal<Option<String>> {
    let bytes = bytes.into();
    let media_type = media_type.into();
    let url = RwSignal::new(None);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let made = bytes.with(|bytes| {
            let bytes = bytes.as_ref()?;
            media_type.with(|media_type| object_url_of(bytes, media_type))
        });
        url.set(made.clone());
        on_cleanup(move || revoke(made));
    });
    url.into()
}

/// `URL.createObjectURL(new Blob([bytes], { type: media_type }))`.
fn object_url_of(bytes: &[u8], media_type: &str) -> Option<String> {
    let array = Uint8Array::from(bytes);
    let parts = Array::of1(&array);
    let options = BlobPropertyBag::new();
    options.set_type(media_type);
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options).ok()?;
    Url::create_object_url_with_blob(&blob).ok()
}

fn revoke(url: Option<String>) {
    let Some(url) = url else {
        return;
    };
    let _ = Url::revoke_object_url(&url);
}
