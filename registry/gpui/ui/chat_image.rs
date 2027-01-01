use std::sync::Arc;

use gpui::{Image as Picture, ImageFormat, Role};
use ndekoui_gpui::prelude::*;

use crate::components::ui::skeleton::Skeleton;

const DEFAULT_MEDIA_TYPE: &str = "image/png";

const BITS_PER_SYMBOL: u32 = 6;

const BITS_PER_BYTE: u32 = 8;

fn picture_look() -> Look {
    Look::new()
        .max_w_full()
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn placeholder_look() -> Look {
    let mut look = Look::new()
        .w_full()
        .max_w(rems(24.0))
        .rounded(theme().radius_lg);
    look.style().aspect_ratio = Some(1.0);
    look
}

fn symbol_value_of(symbol: u8) -> Option<u32> {
    let value = match symbol {
        b'A'..=b'Z' => symbol - b'A',
        b'a'..=b'z' => symbol - b'a' + 26,
        b'0'..=b'9' => symbol - b'0' + 52,
        b'+' | b'-' => 62,
        b'/' | b'_' => 63,
        _ => return None,
    };
    Some(u32::from(value))
}

fn decoded(base64: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(base64.len());
    let mut held = 0_u32;
    let mut held_bits = 0_u32;
    for value in base64.bytes().filter_map(symbol_value_of) {
        held = (held << BITS_PER_SYMBOL) | value;
        held_bits += BITS_PER_SYMBOL;
        let has_byte = held_bits >= BITS_PER_BYTE;
        if !has_byte {
            continue;
        }
        held_bits -= BITS_PER_BYTE;
        bytes.push((held >> held_bits) as u8);
        held &= (1 << held_bits) - 1;
    }
    bytes
}

/// What the picture is made from.
#[derive(Clone, PartialEq)]
struct Origin {
    base64: Option<SharedString>,
    uint8_array: Option<Vec<u8>>,
    media_type: SharedString,
}

fn picture_of(origin: Origin) -> Option<Arc<Picture>> {
    let format = ImageFormat::from_mime_type(&origin.media_type)?;
    let base64 = origin.base64.filter(|base64| !base64.is_empty());
    let bytes = match base64 {
        Some(base64) => decoded(&base64),
        None => origin.uint8_array?,
    };
    let picture = Picture::from_bytes(format, bytes);
    Some(Arc::new(picture))
}

#[derive(Clone)]
struct Kept {
    origin: Origin,
    picture: Option<Arc<Picture>>,
}

#[track_caller]
fn use_picture(window: &mut Window, cx: &mut App, origin: Origin) -> Option<Arc<Picture>> {
    let kept = use_hook(window, cx, || CopyValue::new(None::<Kept>));
    let is_same = kept.with(|kept| kept.as_ref().is_some_and(|kept| kept.origin == origin));
    if !is_same {
        let picture = picture_of(origin.clone());
        kept.set(Some(Kept { origin, picture }));
    }
    kept.with(|kept| kept.as_ref().and_then(|kept| kept.picture.clone()))
}

pub struct Image {
    key: Key,
    base64: Option<SharedString>,
    uint8_array: Option<Vec<u8>>,
    media_type: SharedString,
    alt: SharedString,
    look: Look,
}

component!(Image);
ndekoui_gpui::default_new!(Image);

impl Image {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            base64: None,
            uint8_array: None,
            media_type: SharedString::from(DEFAULT_MEDIA_TYPE),
            alt: SharedString::default(),
            look: Look::new(),
        }
    }

    pub fn base64(mut self, base64: impl Into<SharedString>) -> Self {
        self.base64 = Some(base64.into());
        self
    }

    pub fn uint8_array(mut self, uint8_array: impl Into<Option<Vec<u8>>>) -> Self {
        self.uint8_array = uint8_array.into();
        self
    }

    pub fn media_type(mut self, media_type: impl Into<SharedString>) -> Self {
        self.media_type = media_type.into();
        self
    }

    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = alt.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Image {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let origin = Origin {
            base64: self.base64,
            uint8_array: self.uint8_array,
            media_type: self.media_type,
        };
        let picture = use_picture(window, cx, origin);
        let Some(picture) = picture else {
            return Skeleton::new()
                .role(Role::Image)
                .aria_label(self.alt)
                .aria_hidden(false)
                .look(cn([placeholder_look(), self.look]))
                .into_any_element();
        };
        let drawn = img(picture).max_w_full().rounded(theme().radius_lg);
        div()
            .id("image")
            .role(Role::Image)
            .aria_label(self.alt)
            .look(cn([picture_look(), self.look]))
            .child(drawn)
            .into_any_element()
    }
}
